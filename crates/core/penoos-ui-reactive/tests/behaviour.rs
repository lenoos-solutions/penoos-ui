//! Behaviour tests for the reactive core: propagation, batching, ownership, and error paths.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use penoos_ui_reactive::{
    Memo, Scope, Signal, WatchFlush, WatchOptions, batch, effect, untrack, watch,
};

#[test]
fn effect_reruns_when_signal_changes() {
    let count = Signal::new(1);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    effect(move || sink.borrow_mut().push(count.get()));
    count.set(2);
    count.update(|v| *v += 1);
    assert_eq!(*seen.borrow(), vec![1, 2, 3]);
}

#[test]
fn memo_is_lazy_and_cached() {
    let source = Signal::new(3);
    let runs = Rc::new(Cell::new(0));
    let counter = runs.clone();
    let square = Memo::new(move || {
        counter.set(counter.get() + 1);
        source.get() * source.get()
    });
    assert_eq!(runs.get(), 0, "memo must not compute before it is read");
    assert_eq!(square.get(), 9);
    assert_eq!(square.get(), 9);
    assert_eq!(runs.get(), 1, "repeated reads reuse the cached value");
    source.set(4);
    assert_eq!(runs.get(), 1, "a write alone does not recompute a memo");
    assert_eq!(square.get(), 16);
    assert_eq!(runs.get(), 2);
}

#[test]
fn equal_memo_value_stops_effect_propagation() {
    let value = Signal::new(2);
    let parity = Memo::new(move || value.get() % 2);
    let runs = Rc::new(Cell::new(0));
    let counter = runs.clone();
    effect(move || {
        parity.get();
        counter.set(counter.get() + 1);
    });
    assert_eq!(runs.get(), 1);
    value.set(4);
    assert_eq!(runs.get(), 1, "same parity must not rerun the effect");
    value.set(5);
    assert_eq!(runs.get(), 2);
}

#[test]
fn diamond_dependency_is_glitch_free() {
    let a = Signal::new(1);
    let b = Memo::new(move || a.get() * 2);
    let c = Memo::new(move || a.get() + 1);
    let d = Memo::new(move || b.get() + c.get());
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    effect(move || sink.borrow_mut().push(d.get()));
    a.set(2);
    // d = 2a + (a + 1) = 3a + 1. An inconsistent intermediate would appear as 6 or 8.
    assert_eq!(*seen.borrow(), vec![4, 7]);
}

#[test]
fn batch_runs_dependent_effects_once() {
    let x = Signal::new(0);
    let y = Signal::new(0);
    let runs = Rc::new(Cell::new(0));
    let counter = runs.clone();
    effect(move || {
        let _ = (x.get(), y.get());
        counter.set(counter.get() + 1);
    });
    batch(|| {
        x.set(1);
        y.set(1);
        x.set(2);
    });
    assert_eq!(
        runs.get(),
        2,
        "one initial run and one run for the whole batch"
    );
}

#[test]
fn untrack_does_not_subscribe() {
    let tracked = Signal::new(0);
    let quiet = Signal::new(0);
    let runs = Rc::new(Cell::new(0));
    let counter = runs.clone();
    effect(move || {
        tracked.get();
        untrack(|| quiet.get());
        counter.set(counter.get() + 1);
    });
    quiet.set(1);
    assert_eq!(runs.get(), 1);
    tracked.set(1);
    assert_eq!(runs.get(), 2);
}

#[test]
fn dependencies_are_rebuilt_on_each_run() {
    let use_a = Signal::new(true);
    let a = Signal::new(1);
    let b = Signal::new(10);
    let runs = Rc::new(Cell::new(0));
    let counter = runs.clone();
    effect(move || {
        if use_a.get() {
            a.get();
        } else {
            b.get();
        }
        counter.set(counter.get() + 1);
    });
    b.set(11);
    assert_eq!(runs.get(), 1, "b is not a dependency while use_a is true");
    use_a.set(false);
    assert_eq!(runs.get(), 2);
    a.set(2);
    assert_eq!(runs.get(), 2, "a is no longer a dependency");
    b.set(12);
    assert_eq!(runs.get(), 3);
}

#[test]
fn disposed_scope_stops_its_effects() {
    let source = Signal::new(0);
    let runs = Rc::new(Cell::new(0));
    let counter = runs.clone();
    let scope = Scope::new();
    scope.run(|| {
        effect(move || {
            source.get();
            counter.set(counter.get() + 1);
        });
    });
    assert_eq!(runs.get(), 1);
    scope.dispose();
    source.set(1);
    assert_eq!(runs.get(), 1, "a disposed effect must not run");
}

#[test]
fn disposing_parent_disposes_children() {
    let parent = Scope::new();
    let child = parent.run(Scope::new);
    parent.dispose();
    assert!(child.is_disposed());
}

#[test]
#[should_panic(expected = "used after its scope was disposed")]
fn reading_a_signal_after_its_scope_is_disposed_panics() {
    let scope = Scope::new();
    let signal = scope.run(|| Signal::new(7));
    scope.dispose();
    signal.get();
}

#[test]
#[should_panic(expected = "memo cycle detected")]
fn memo_that_reads_itself_panics() {
    let slot: Rc<Cell<Option<Memo<i32>>>> = Rc::new(Cell::new(None));
    let reader = slot.clone();
    let memo = Memo::new(move || reader.get().expect("memo handle is set").get() + 1);
    slot.set(Some(memo));
    memo.get();
}

#[test]
#[should_panic(expected = "reactive update loop")]
fn effect_that_writes_its_own_dependency_panics() {
    let counter = Signal::new(0);
    effect(move || {
        let next = counter.get() + 1;
        counter.set(next);
    });
}

#[test]
fn watch_reports_new_and_old_values_only_on_change() {
    let source = Signal::new(1);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let sink = changes.clone();
    watch(
        move || source.get(),
        move |new, old| sink.borrow_mut().push((*new, old.copied())),
        WatchOptions::default(),
    );
    assert!(
        changes.borrow().is_empty(),
        "the first run only records the value"
    );
    source.set(1);
    assert!(changes.borrow().is_empty());
    source.set(2);
    source.set(3);
    assert_eq!(*changes.borrow(), vec![(2, Some(1)), (3, Some(2))]);
}

#[test]
fn watch_immediate_calls_once_with_no_old_value() {
    let source = Signal::new(7);
    let calls = Rc::new(RefCell::new(Vec::new()));
    let sink = calls.clone();
    watch(
        move || source.get(),
        move |new, old| sink.borrow_mut().push((*new, old.copied())),
        WatchOptions {
            immediate: true,
            ..WatchOptions::default()
        },
    );
    assert_eq!(*calls.borrow(), vec![(7, None)]);
    source.set(8);
    assert_eq!(*calls.borrow(), vec![(7, None), (8, Some(7))]);
}

#[test]
fn sync_watch_runs_inside_a_batch_and_post_watch_waits_for_it() {
    let source = Signal::new(0);
    let sync_seen = Rc::new(RefCell::new(Vec::new()));
    let pre_seen = Rc::new(RefCell::new(Vec::new()));
    let sync_sink = sync_seen.clone();
    let pre_sink = pre_seen.clone();
    watch(
        move || source.get(),
        move |new, _| sync_sink.borrow_mut().push(*new),
        WatchOptions {
            flush: WatchFlush::Sync,
            ..WatchOptions::default()
        },
    );
    watch(
        move || source.get(),
        move |new, _| pre_sink.borrow_mut().push(*new),
        WatchOptions::default(),
    );
    batch(|| {
        source.set(1);
        assert_eq!(
            *sync_seen.borrow(),
            vec![1],
            "sync watcher runs on the write"
        );
        assert!(
            pre_seen.borrow().is_empty(),
            "pre watcher waits for the batch"
        );
    });
    assert_eq!(*pre_seen.borrow(), vec![1]);
}

#[test]
fn sync_watch_sees_every_intermediate_write_in_a_batch() {
    let source = Signal::new(0);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    watch(
        move || source.get(),
        move |new, _| sink.borrow_mut().push(*new),
        WatchOptions {
            flush: WatchFlush::Sync,
            ..WatchOptions::default()
        },
    );
    batch(|| {
        source.set(1);
        source.set(2);
    });
    assert_eq!(*seen.borrow(), vec![1, 2]);
}

/// Deterministic linear congruential generator, so the randomized test needs no dependencies.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[derive(Clone, Copy)]
enum Source {
    Signal(Signal<i64>),
    Memo(Memo<i64>),
}

impl Source {
    fn get(self) -> i64 {
        match self {
            Source::Signal(signal) => signal.get(),
            Source::Memo(memo) => memo.get(),
        }
    }
}

#[test]
fn random_graphs_match_a_reference_model() {
    const SIGNALS: usize = 6;
    const MEMOS: usize = 14;
    const STEPS: usize = 300;

    let mut rng = Lcg(0x5eed_1234);
    let mut model: Vec<i64> = (0..SIGNALS).map(|_| rng.below(10) as i64).collect();
    let signals: Vec<Signal<i64>> = model.iter().map(|v| Signal::new(*v)).collect();

    // Each memo sums two earlier nodes with a fixed coefficient. `edges` keeps the model.
    let mut nodes: Vec<Source> = signals.iter().map(|s| Source::Signal(*s)).collect();
    let mut edges: Vec<(usize, usize, i64)> = Vec::new();
    for _ in 0..MEMOS {
        let left = rng.below(nodes.len() as u64) as usize;
        let right = rng.below(nodes.len() as u64) as usize;
        let coeff = rng.below(5) as i64 + 1;
        let (l, r) = (nodes[left], nodes[right]);
        let memo = Memo::new(move || l.get() * coeff - r.get());
        nodes.push(Source::Memo(memo));
        edges.push((left, right, coeff));
        model.push(0);
    }

    let last = *nodes.last().expect("graph has memos");
    let observed = Rc::new(Cell::new(i64::MIN));
    let sink = observed.clone();
    effect(move || sink.set(last.get()));

    let reference = |values: &mut Vec<i64>| {
        for (i, (left, right, coeff)) in edges.iter().enumerate() {
            values[SIGNALS + i] = values[*left] * coeff - values[*right];
        }
    };

    for _ in 0..STEPS {
        let idx = rng.below(SIGNALS as u64) as usize;
        let value = rng.below(20) as i64 - 10;
        model[idx] = value;
        signals[idx].set(value);
        reference(&mut model);
        assert_eq!(observed.get(), *model.last().expect("model has memos"));
    }
}
