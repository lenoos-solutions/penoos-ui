//! Benchmark and energy budget checks.

use penoos_ui_bench::{Budget, Frame, check, missed_key_frames};

#[test]
fn a_frame_passes_only_when_all_budgets_hold() {
    let budget = Budget::default();
    assert!(
        check(
            &Frame {
                ms: 16.0,
                cpu_ms: 8.0,
                gpu_ms: 8.0,
                dropped: 0,
                energy_mj: 50.0
            },
            budget
        )
        .passed()
    );
    assert!(
        !check(
            &Frame {
                ms: 17.0,
                cpu_ms: 9.0,
                gpu_ms: 9.0,
                dropped: 0,
                energy_mj: 50.0
            },
            budget
        )
        .passed()
    );
    assert!(
        !check(
            &Frame {
                ms: 16.0,
                cpu_ms: 8.0,
                gpu_ms: 8.0,
                dropped: 2,
                energy_mj: 50.0
            },
            budget
        )
        .passed()
    );
    assert!(
        !check(
            &Frame {
                ms: 16.0,
                cpu_ms: 8.0,
                gpu_ms: 8.0,
                dropped: 0,
                energy_mj: 101.0
            },
            budget
        )
        .passed()
    );
}

#[test]
fn key_frame_drops_are_summed_across_a_window() {
    assert_eq!(
        missed_key_frames(&[
            Frame {
                ms: 16.0,
                cpu_ms: 8.0,
                gpu_ms: 8.0,
                dropped: 1,
                energy_mj: 10.0
            },
            Frame {
                ms: 16.0,
                cpu_ms: 8.0,
                gpu_ms: 8.0,
                dropped: 2,
                energy_mj: 10.0
            },
        ]),
        3
    );
}
