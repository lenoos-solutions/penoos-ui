//! Conditional and keyed blocks: [`show`], [`switch`], and [`for_each`].
//!
//! Each block inserts its nodes before an empty marker text node that stays in the parent, so
//! the block keeps its position among its siblings. Every branch or item is built inside its own
//! [`Scope`]. Removing the branch disposes the scope and every effect it created.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use penoos_ui_reactive::{Scope, effect, untrack};

use crate::mount::BuildGuard;
use crate::{Renderer, Shared, append_child, create_text, insert_before, remove_child};

/// A function that builds one branch of a [`switch`].
pub type Branch<R> = Box<dyn FnMut(&Shared<R>) -> <R as Renderer>::Node>;

/// The branch currently shown by a [`switch`].
struct Current<R: Renderer> {
    index: Option<usize>,
    node: Option<R::Node>,
    scope: Option<Scope>,
}

/// Shows the branch at the index returned by `choose`, or nothing for `None`.
///
/// Only the chosen branch is built. Switching to a different index removes the old branch
/// and disposes its scope before building the new one. Choosing the index already shown does
/// nothing. `choose` is tracked, but branch construction is not.
pub fn switch<R, C>(r: &Shared<R>, parent: &R::Node, choose: C, mut branches: Vec<Branch<R>>)
where
    R: Renderer,
    C: Fn() -> Option<usize> + 'static,
{
    let marker = create_text(r, "");
    append_child(r, parent, &marker);
    let r = Shared::clone(r);
    let parent = parent.clone();
    let mut current = Current::<R> {
        index: None,
        node: None,
        scope: None,
    };
    effect(move || {
        let _build = BuildGuard::enter(true);
        let next = choose();
        if next == current.index {
            return;
        }
        if let Some(node) = current.node.take() {
            remove_child(&r, &parent, &node);
        }
        if let Some(scope) = current.scope.take() {
            scope.dispose();
        }
        current.index = next;
        if let Some(i) = next {
            let scope = Scope::new();
            let node = scope.run(|| untrack(|| (branches[i])(&r)));
            insert_before(&r, &parent, &node, Some(&marker));
            current.node = Some(node);
            current.scope = Some(scope);
        }
    });
}

/// Shows `build` while `when` returns true and nothing otherwise.
pub fn show<R, W, B>(r: &Shared<R>, parent: &R::Node, when: W, mut build: B)
where
    R: Renderer,
    W: Fn() -> bool + 'static,
    B: FnMut(&Shared<R>) -> R::Node + 'static,
{
    switch(
        r,
        parent,
        move || when().then_some(0),
        vec![Box::new(move |r: &Shared<R>| build(r))],
    );
}

/// One rendered item of a [`for_each`] list.
struct Entry<R: Renderer, K, T> {
    key: K,
    item: T,
    node: R::Node,
    scope: Scope,
}

/// Renders a list of items with stable identity, keyed by `key`.
///
/// When the list changes, an item whose key is unchanged keeps its node and its effects.
/// If its value also changed (compared with `PartialEq`), it is rebuilt. Items whose key is
/// gone are removed and disposed. The retained nodes are then reordered to match `items`.
///
/// Reordering inserts every retained node again, which costs O(n) moves per update. Keys must
/// be unique within one list. Duplicate keys panic, since the list could not track them.
pub fn for_each<R, T, K, I, KF, B>(r: &Shared<R>, parent: &R::Node, items: I, key: KF, mut build: B)
where
    R: Renderer,
    T: Clone + PartialEq + 'static,
    K: Eq + Hash + Clone + 'static,
    I: Fn() -> Vec<T> + 'static,
    KF: Fn(&T) -> K + 'static,
    B: FnMut(&Shared<R>, &T) -> R::Node + 'static,
{
    let marker = create_text(r, "");
    append_child(r, parent, &marker);
    let r = Shared::clone(r);
    let parent = parent.clone();
    let mut entries: Vec<Entry<R, K, T>> = Vec::new();
    effect(move || {
        let _build = BuildGuard::enter(true);
        let next_items = items();
        let mut previous: HashMap<K, Entry<R, K, T>> =
            entries.drain(..).map(|e| (e.key.clone(), e)).collect();
        let mut seen = HashSet::new();
        let mut next: Vec<Entry<R, K, T>> = Vec::with_capacity(next_items.len());

        for item in next_items {
            let k = key(&item);
            assert!(seen.insert(k.clone()), "for_each: duplicate key in list");
            match previous.remove(&k) {
                Some(entry) if entry.item == item => next.push(entry),
                stale => {
                    if let Some(entry) = stale {
                        remove_child(&r, &parent, &entry.node);
                        entry.scope.dispose();
                    }
                    let scope = Scope::new();
                    let node = scope.run(|| untrack(|| build(&r, &item)));
                    next.push(Entry {
                        key: k,
                        item,
                        node,
                        scope,
                    });
                }
            }
        }

        for entry in previous.into_values() {
            remove_child(&r, &parent, &entry.node);
            entry.scope.dispose();
        }

        // Insert from the end so each node lands directly before the one that follows it.
        let mut anchor = marker.clone();
        for entry in next.iter().rev() {
            insert_before(&r, &parent, &entry.node, Some(&anchor));
            anchor = entry.node.clone();
        }
        entries = next;
    });
}
