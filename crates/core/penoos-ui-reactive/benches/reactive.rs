//! Baseline timings for the reactive core (Phase 1 gate). Run with `cargo bench -p penoos-ui-reactive`.
//! Uses only `std`, so the crate keeps zero dependencies (ADR-003).

use std::hint::black_box;
use std::time::Instant;

use penoos_ui_reactive::{Memo, Signal, batch, effect};

fn time_per_op(label: &str, iterations: u32, mut op: impl FnMut()) {
    for _ in 0..iterations / 10 {
        op();
    }
    let start = Instant::now();
    for _ in 0..iterations {
        op();
    }
    let nanos = start.elapsed().as_nanos() / u128::from(iterations);
    println!("{label:<48} {nanos:>10} ns/op");
}

fn main() {
    let fanout = Signal::new(0u64);
    for _ in 0..1000 {
        effect(move || {
            black_box(fanout.get());
        });
    }
    let mut tick = 0u64;
    time_per_op("write one signal, 1000 effects", 2_000, || {
        tick += 1;
        fanout.set(tick);
    });

    let chain_source = Signal::new(0u64);
    let mut chain = Memo::new(move || chain_source.get());
    for _ in 0..100 {
        let prev = chain;
        chain = Memo::new(move || prev.get() + 1);
    }
    let chain_end = chain;
    effect(move || {
        black_box(chain_end.get());
    });
    let mut step = 0u64;
    time_per_op("write source, memo chain depth 100", 2_000, || {
        step += 1;
        chain_source.set(step);
    });

    let batched = Signal::new(0u64);
    for _ in 0..100 {
        effect(move || {
            black_box(batched.get());
        });
    }
    let mut round = 0u64;
    time_per_op("batch 10 writes, 100 effects", 2_000, || {
        round += 10;
        batch(|| {
            for k in 0..10 {
                batched.set(round + k);
            }
        });
    });
}
