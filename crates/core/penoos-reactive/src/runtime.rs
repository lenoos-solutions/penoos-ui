//! Thread-local reactive runtime: the node arena, the dependency graph, and propagation.
//!
//! User closures never run while the arena is borrowed. Every function that calls user code
//! first releases the borrow, so a closure can read and write signals freely.

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use crate::error::ReactiveError;

/// Upper bound on effect runs in one flush. Exceeding it means a write loop.
const MAX_FLUSH_STEPS: usize = 100_000;

/// Handle to a node in the arena. A stale handle is detected by its generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct NodeId {
    index: u32,
    generation: u32,
}

/// Handle to a scope in the arena.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ScopeId {
    index: u32,
    generation: u32,
}

/// Freshness of a derived node. `Check` means a source may have changed, `Dirty` means one did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum State {
    Clean,
    Check,
    Dirty,
}

pub(crate) type Compute = Box<dyn FnMut() -> Box<dyn Any>>;
pub(crate) type EqFn = fn(&dyn Any, &dyn Any) -> bool;
type Value = Option<Box<dyn Any>>;

pub(crate) enum Kind {
    Signal(Value),
    Memo {
        value: Value,
        compute: Option<Compute>,
        eq: EqFn,
    },
    Effect(Option<Box<dyn FnMut()>>),
}

pub(crate) struct Node {
    pub(crate) kind: Kind,
    state: State,
    sources: Vec<NodeId>,
    subscribers: Vec<NodeId>,
    /// Sync effects run as soon as a write marks them, instead of waiting for the flush.
    sync: bool,
}

struct Slot<T> {
    generation: u32,
    item: Option<T>,
}

#[derive(Default)]
struct ScopeNode {
    parent: Option<ScopeId>,
    children: Vec<ScopeId>,
    nodes: Vec<NodeId>,
    context: Vec<(TypeId, Rc<dyn Any>)>,
    cleanups: Vec<Box<dyn FnOnce()>>,
}

fn scope_ref(rt: &Inner, id: ScopeId) -> Option<&ScopeNode> {
    rt.scopes
        .get(id.index as usize)
        .filter(|slot| slot.generation == id.generation)
        .and_then(|slot| slot.item.as_ref())
}

#[derive(Default)]
struct Inner {
    nodes: Vec<Slot<Node>>,
    free_nodes: Vec<u32>,
    scopes: Vec<Slot<ScopeNode>>,
    free_scopes: Vec<u32>,
    observer: Option<NodeId>,
    owner: Option<ScopeId>,
    queue: VecDeque<NodeId>,
    sync_queue: VecDeque<NodeId>,
    batch_depth: u32,
    flushing: bool,
}

thread_local! {
    static RUNTIME: RefCell<Inner> = RefCell::new(Inner::default());
}

fn with_inner<R>(f: impl FnOnce(&mut Inner) -> R) -> R {
    RUNTIME.with(|rt| f(&mut rt.borrow_mut()))
}

fn alloc_slot<T>(slots: &mut Vec<Slot<T>>, free: &mut Vec<u32>, item: T) -> (u32, u32) {
    if let Some(index) = free.pop() {
        let slot = &mut slots[index as usize];
        slot.item = Some(item);
        (index, slot.generation)
    } else {
        slots.push(Slot {
            generation: 0,
            item: Some(item),
        });
        ((slots.len() - 1) as u32, 0)
    }
}

fn slot_get_mut<T>(slots: &mut [Slot<T>], index: u32, generation: u32) -> Option<&mut T> {
    slots
        .get_mut(index as usize)
        .filter(|slot| slot.generation == generation)
        .and_then(|slot| slot.item.as_mut())
}

fn slot_remove<T>(
    slots: &mut [Slot<T>],
    free: &mut Vec<u32>,
    index: u32,
    generation: u32,
) -> Option<T> {
    let slot = slots
        .get_mut(index as usize)
        .filter(|slot| slot.generation == generation)?;
    let item = slot.item.take()?;
    slot.generation = slot.generation.wrapping_add(1);
    free.push(index);
    Some(item)
}

impl Inner {
    fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes
            .get(id.index as usize)
            .filter(|slot| slot.generation == id.generation)
            .and_then(|slot| slot.item.as_ref())
    }

    fn node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        slot_get_mut(&mut self.nodes, id.index, id.generation)
    }
}

fn node_state(id: NodeId) -> Option<State> {
    with_inner(|rt| rt.node(id).map(|node| node.state))
}

fn is_memo(id: NodeId) -> bool {
    with_inner(|rt| matches!(rt.node(id).map(|node| &node.kind), Some(Kind::Memo { .. })))
}

/// Allocates a node under the current owner scope and returns its handle.
pub(crate) fn create_node(kind: Kind, state: State) -> NodeId {
    with_inner(|rt| {
        let (index, generation) = alloc_slot(
            &mut rt.nodes,
            &mut rt.free_nodes,
            Node {
                kind,
                state,
                sources: Vec::new(),
                subscribers: Vec::new(),
                sync: false,
            },
        );
        let id = NodeId { index, generation };
        if let Some(owner) = rt.owner {
            if let Some(scope) = slot_get_mut(&mut rt.scopes, owner.index, owner.generation) {
                scope.nodes.push(id);
            }
        }
        id
    })
}

/// Records that the current observer reads `source`.
pub(crate) fn track(source: NodeId) {
    with_inner(|rt| {
        let Some(observer) = rt.observer else {
            return;
        };
        if observer == source || rt.node(observer).is_none() {
            return;
        }
        if let Some(src) = rt.node_mut(source) {
            if !src.subscribers.contains(&observer) {
                src.subscribers.push(observer);
            }
        }
        if let Some(obs) = rt.node_mut(observer) {
            if !obs.sources.contains(&source) {
                obs.sources.push(source);
            }
        }
    });
}

/// Raises the state of `id` to at least `to`. Effects are queued; derived nodes propagate `Check`.
fn mark(rt: &mut Inner, id: NodeId, to: State) {
    let Some(node) = rt.node_mut(id) else {
        return;
    };
    if node.state >= to {
        return;
    }
    let was_clean = node.state == State::Clean;
    node.state = to;
    if !was_clean {
        return;
    }
    if matches!(node.kind, Kind::Effect(_)) {
        if node.sync {
            rt.sync_queue.push_back(id);
        } else {
            rt.queue.push_back(id);
        }
        return;
    }
    let subscribers = node.subscribers.clone();
    for sub in subscribers {
        mark(rt, sub, State::Check);
    }
}

/// Marks the subscribers of a signal dirty, runs sync effects now, then flushes the rest unless
/// a batch is open.
pub(crate) fn notify(id: NodeId) {
    with_inner(|rt| {
        if let Some(node) = rt.node(id) {
            let subscribers = node.subscribers.clone();
            for sub in subscribers {
                mark(rt, sub, State::Dirty);
            }
        }
    });
    flush_sync();
    flush();
}

/// Runs queued sync effects. Unlike [`flush`], this also runs inside a batch.
fn flush_sync() {
    while let Some(id) = with_inner(|rt| rt.sync_queue.pop_front()) {
        update(id);
    }
}

fn unlink_sources(rt: &mut Inner, id: NodeId) {
    let sources = match rt.node_mut(id) {
        Some(node) => std::mem::take(&mut node.sources),
        None => return,
    };
    for source in sources {
        if let Some(src) = rt.node_mut(source) {
            src.subscribers.retain(|sub| *sub != id);
        }
    }
}

fn value_slot(rt: &mut Inner, id: NodeId) -> Option<&mut Value> {
    match &mut rt.node_mut(id)?.kind {
        Kind::Signal(value) | Kind::Memo { value, .. } => Some(value),
        Kind::Effect(_) => None,
    }
}

struct ValueGuard {
    id: NodeId,
    value: Option<Box<dyn Any>>,
}

impl Drop for ValueGuard {
    fn drop(&mut self) {
        let id = self.id;
        let value = self.value.take();
        with_inner(|rt| {
            if let Some(slot) = value_slot(rt, id) {
                *slot = value;
            }
        });
    }
}

/// Runs `f` on a node's value. The value is moved out of the arena for the duration of `f`,
/// so `f` must not read or write the same node.
pub(crate) fn with_value<T: 'static, R>(id: NodeId, f: impl FnOnce(&mut T) -> R) -> R {
    let taken = with_inner(|rt| {
        let slot = value_slot(rt, id)
            .unwrap_or_else(|| panic!("reactive value used after its scope was disposed"));
        slot.take().unwrap_or_else(|| {
            panic!("reactive value read while it is already being read or updated")
        })
    });
    let mut guard = ValueGuard {
        id,
        value: Some(taken),
    };
    let value = guard
        .value
        .as_mut()
        .and_then(|boxed| boxed.downcast_mut::<T>())
        .expect("reactive value has an unexpected type");
    f(value)
}

/// Reads a memo: brings it up to date, rejects cycles, tracks it, and runs `f` on its value.
pub(crate) fn read_memo<T: 'static, R>(id: NodeId, f: impl FnOnce(&mut T) -> R) -> R {
    update(id);
    let computing = with_inner(|rt| {
        matches!(
            rt.node(id).map(|node| &node.kind),
            Some(Kind::Memo { compute: None, .. })
        )
    });
    if computing {
        panic!("memo cycle detected: a memo reads itself while it is computing");
    }
    track(id);
    with_value(id, f)
}

/// Brings a node up to date by pulling from memo sources (push-dirty, pull-value).
fn update(id: NodeId) {
    if node_state(id) == Some(State::Check) {
        let sources = with_inner(|rt| {
            rt.node(id)
                .map(|node| node.sources.clone())
                .unwrap_or_default()
        });
        for source in sources {
            if !is_memo(source) {
                continue;
            }
            update(source);
            if node_state(id) == Some(State::Dirty) {
                break;
            }
        }
        with_inner(|rt| {
            if let Some(node) = rt.node_mut(id) {
                if node.state == State::Check {
                    node.state = State::Clean;
                }
            }
        });
    }
    if node_state(id) != Some(State::Dirty) {
        return;
    }
    if is_memo(id) {
        recompute_memo(id);
    } else {
        run_effect(id);
    }
}

struct ObserverGuard(Option<NodeId>);

impl Drop for ObserverGuard {
    fn drop(&mut self) {
        let prev = self.0;
        with_inner(|rt| rt.observer = prev);
    }
}

fn with_observer<R>(observer: Option<NodeId>, f: impl FnOnce() -> R) -> R {
    let prev = with_inner(|rt| std::mem::replace(&mut rt.observer, observer));
    let _guard = ObserverGuard(prev);
    f()
}

/// Runs `f` without tracking any reads.
pub(crate) fn untracked<R>(f: impl FnOnce() -> R) -> R {
    with_observer(None, f)
}

/// Recomputes a memo. Subscribers are marked dirty only when the new value differs.
fn recompute_memo(id: NodeId) {
    let compute = with_inner(|rt| {
        unlink_sources(rt, id);
        let node = rt.node_mut(id)?;
        node.state = State::Clean;
        match &mut node.kind {
            Kind::Memo { compute, .. } => compute.take(),
            _ => None,
        }
    });
    let Some(mut compute) = compute else {
        return;
    };

    let value = with_observer(Some(id), &mut compute);

    let subscribers = with_inner(|rt| {
        let node = rt.node_mut(id)?;
        let Kind::Memo {
            value: slot,
            compute: stored,
            eq,
        } = &mut node.kind
        else {
            return None;
        };
        *stored = Some(compute);
        let changed = match slot.as_deref() {
            Some(old) => !eq(old, value.as_ref()),
            None => true,
        };
        *slot = Some(value);
        changed.then(|| node.subscribers.clone())
    });

    if let Some(subscribers) = subscribers {
        with_inner(|rt| {
            for sub in subscribers {
                if let Some(node) = rt.node_mut(sub) {
                    if node.state == State::Check {
                        node.state = State::Dirty;
                    }
                }
            }
        });
    }
}

/// Runs an effect: clears its old dependencies, then tracks the reads made by the new run.
///
/// An effect that is already running and is marked again (it wrote a signal it reads) is queued
/// to run once more, so a self-triggering write ends in the flush loop limit.
fn run_effect(id: NodeId) {
    let status = with_inner(|rt| match rt.node(id).map(|node| &node.kind) {
        Some(Kind::Effect(None)) => Some(true),
        Some(Kind::Effect(Some(_))) => Some(false),
        _ => None,
    });
    match status {
        None => return,
        Some(true) => {
            with_inner(|rt| {
                if let Some(node) = rt.node_mut(id) {
                    node.state = State::Dirty;
                    rt.queue.push_back(id);
                }
            });
            return;
        }
        Some(false) => {}
    }

    let run = with_inner(|rt| {
        unlink_sources(rt, id);
        let node = rt.node_mut(id)?;
        node.state = State::Clean;
        match &mut node.kind {
            Kind::Effect(run) => run.take(),
            _ => None,
        }
    });
    let Some(mut run) = run else {
        return;
    };

    with_observer(Some(id), &mut run);

    with_inner(|rt| {
        if let Some(node) = rt.node_mut(id) {
            if let Kind::Effect(slot) = &mut node.kind {
                *slot = Some(run);
            }
        }
    });
}

/// Creates an effect node and runs it once to collect its dependencies. A `sync` effect runs
/// as soon as one of its sources is written, even inside a batch.
pub(crate) fn create_effect(run: Box<dyn FnMut()>, sync: bool) {
    let id = create_node(Kind::Effect(Some(run)), State::Dirty);
    if sync {
        with_inner(|rt| {
            if let Some(node) = rt.node_mut(id) {
                node.sync = true;
            }
        });
    }
    run_effect(id);
}

struct FlushGuard;

impl Drop for FlushGuard {
    fn drop(&mut self) {
        with_inner(|rt| rt.flushing = false);
    }
}

/// Runs every queued effect that is out of date. Does nothing inside a batch or while flushing.
pub(crate) fn flush() {
    let start = with_inner(|rt| {
        if rt.flushing || rt.batch_depth > 0 {
            false
        } else {
            rt.flushing = true;
            true
        }
    });
    if !start {
        return;
    }
    let _guard = FlushGuard;
    let mut steps = 0usize;
    while let Some(id) = with_inner(|rt| rt.queue.pop_front()) {
        steps += 1;
        if steps > MAX_FLUSH_STEPS {
            with_inner(|rt| rt.queue.clear());
            panic!("reactive update loop: more than {MAX_FLUSH_STEPS} effect runs in one flush");
        }
        update(id);
    }
}

struct BatchGuard;

impl Drop for BatchGuard {
    fn drop(&mut self) {
        with_inner(|rt| rt.batch_depth -= 1);
    }
}

/// Groups writes so that effects run once, after `f` returns.
pub(crate) fn batch<R>(f: impl FnOnce() -> R) -> R {
    with_inner(|rt| rt.batch_depth += 1);
    let result = {
        let _guard = BatchGuard;
        f()
    };
    flush();
    result
}

struct OwnerGuard(Option<ScopeId>);

impl Drop for OwnerGuard {
    fn drop(&mut self) {
        let prev = self.0;
        with_inner(|rt| rt.owner = prev);
    }
}

/// Runs `f` with `owner` as the scope that receives newly created nodes and scopes.
pub(crate) fn with_owner<R>(owner: ScopeId, f: impl FnOnce() -> R) -> R {
    let prev = with_inner(|rt| rt.owner.replace(owner));
    let _guard = OwnerGuard(prev);
    f()
}

/// Returns the scope that currently receives new nodes, if any.
pub(crate) fn current_owner() -> Option<ScopeId> {
    with_inner(|rt| rt.owner)
}

/// Creates a scope under the current owner, if any.
pub(crate) fn create_scope() -> ScopeId {
    with_inner(|rt| {
        let parent = rt.owner;
        let node = ScopeNode {
            parent,
            ..ScopeNode::default()
        };
        let (index, generation) = alloc_slot(&mut rt.scopes, &mut rt.free_scopes, node);
        let id = ScopeId { index, generation };
        if let Some(parent) = parent {
            if let Some(scope) = slot_get_mut(&mut rt.scopes, parent.index, parent.generation) {
                scope.children.push(id);
            }
        }
        id
    })
}

/// Stores `value` in the current owner. A later provider of the same type replaces it.
pub(crate) fn provide_context(type_id: TypeId, value: Rc<dyn Any>) -> Result<(), ReactiveError> {
    with_inner(|rt| {
        let owner = rt.owner.ok_or(ReactiveError::NoOwner)?;
        let scope = slot_get_mut(&mut rt.scopes, owner.index, owner.generation)
            .ok_or(ReactiveError::Disposed)?;
        scope.context.retain(|(existing, _)| *existing != type_id);
        scope.context.push((type_id, value));
        Ok(())
    })
}

/// Registers `cleanup` on the current owner. It runs when that owner is disposed.
pub(crate) fn add_cleanup(cleanup: Box<dyn FnOnce()>) -> Result<(), ReactiveError> {
    let mut pending = Some(cleanup);
    let result = with_inner(|rt| {
        let owner = rt.owner.ok_or(ReactiveError::NoOwner)?;
        let scope = slot_get_mut(&mut rt.scopes, owner.index, owner.generation)
            .ok_or(ReactiveError::Disposed)?;
        scope.cleanups.extend(pending.take());
        Ok(())
    });
    // A rejected cleanup is still in `pending` and is dropped here, outside the arena borrow.
    drop(pending);
    result
}

/// Finds the nearest provider of `type_id`, starting at the current owner and walking up.
/// Returns a cloned `Rc`, so no user code runs while the arena is borrowed.
pub(crate) fn find_context(
    type_id: TypeId,
    type_name: &'static str,
) -> Result<Rc<dyn Any>, ReactiveError> {
    with_inner(|rt| {
        let mut cursor = rt.owner.ok_or(ReactiveError::NoOwner)?;
        if scope_ref(rt, cursor).is_none() {
            return Err(ReactiveError::Disposed);
        }
        while let Some(scope) = scope_ref(rt, cursor) {
            if let Some((_, value)) = scope.context.iter().find(|(id, _)| *id == type_id) {
                return Ok(Rc::clone(value));
            }
            match scope.parent {
                Some(parent) => cursor = parent,
                None => break,
            }
        }
        Err(ReactiveError::ContextNotFound(type_name))
    })
}

/// Disposes a scope, its child scopes, and every node it owns. Stale handles are ignored.
///
/// Order: child scopes first (last created, first disposed), then this scope's cleanups
/// (last registered, first run), then its nodes.
pub(crate) fn dispose_scope(id: ScopeId) {
    let removed =
        with_inner(|rt| slot_remove(&mut rt.scopes, &mut rt.free_scopes, id.index, id.generation));
    let Some(scope) = removed else {
        return;
    };
    for child in scope.children.into_iter().rev() {
        dispose_scope(child);
    }
    for cleanup in scope.cleanups.into_iter().rev() {
        cleanup();
    }
    for node in scope.nodes {
        dispose_node(node);
    }
}

fn dispose_node(id: NodeId) {
    // The removed node is dropped after the borrow ends, because dropping user state may
    // dispose other nodes.
    let removed = with_inner(|rt| {
        let node = slot_remove(&mut rt.nodes, &mut rt.free_nodes, id.index, id.generation)?;
        for source in &node.sources {
            if let Some(src) = rt.node_mut(*source) {
                src.subscribers.retain(|sub| *sub != id);
            }
        }
        for sub in &node.subscribers {
            if let Some(subscriber) = rt.node_mut(*sub) {
                subscriber.sources.retain(|source| *source != id);
            }
        }
        Some(node)
    });
    drop(removed);
}

/// Returns true when the scope has been disposed.
pub(crate) fn scope_is_disposed(id: ScopeId) -> bool {
    with_inner(|rt| {
        rt.scopes
            .get(id.index as usize)
            .is_none_or(|slot| slot.generation != id.generation || slot.item.is_none())
    })
}
