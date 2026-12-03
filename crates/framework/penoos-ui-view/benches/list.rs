//! 1000-row list benchmark (Phase 3 exit gate). Run with `cargo bench -p penoos-ui-view`.
//!
//! The scenarios follow the js-framework-benchmark operations. They run against the recording
//! renderer, so they measure the framework's own work (keyed diffing, scopes, effects, listener
//! registration) and not a browser's layout. Uses only `std` (ADR-003).

use std::hint::black_box;
use std::time::{Duration, Instant};

use penoos_ui_reactive::{Scope, Signal};
use penoos_ui_view::testing::RecordingRenderer;
use penoos_ui_view::{add_listener, append_child, create_element, create_text, for_each, mount};

/// Budget for any single scenario on 1000 rows. A regression above it fails the run.
const BUDGET: Duration = Duration::from_millis(250);

type Row = (u32, String);

fn rows(start: u32, count: u32) -> Vec<Row> {
    (start..start + count)
        .map(|id| (id, format!("row {id}")))
        .collect()
}

fn run(label: &str, op: impl FnOnce()) {
    let start = Instant::now();
    op();
    let elapsed = start.elapsed();
    println!("{label:<40} {:>9.3} ms", elapsed.as_secs_f64() * 1000.0);
    assert!(
        elapsed <= BUDGET,
        "{label} took {elapsed:?}, over the {BUDGET:?} budget"
    );
}

fn main() {
    let scope = Scope::new();
    scope.run(|| {
        let items = Signal::new(Vec::<Row>::new());
        let mounted = mount(
            |r| {
                let table = create_element(r, "tbody");
                for_each(
                    r,
                    &table,
                    move || items.get(),
                    |row: &Row| row.0,
                    |r, row| {
                        let tr = create_element(r, "tr");
                        let id = create_element(r, "td");
                        append_child(r, &id, &create_text(r, &row.0.to_string()));
                        let label = create_element(r, "td");
                        append_child(r, &label, &create_text(r, &row.1));
                        append_child(r, &tr, &id);
                        append_child(r, &tr, &label);
                        add_listener(r, &tr, "click", Box::new(|| {}));
                        tr
                    },
                );
                table
            },
            RecordingRenderer::new(),
        );
        let table = mounted.root;
        let count = || mounted.renderer.borrow().children(table).len();

        run("create 1000 rows", || items.set(rows(0, 1000)));
        assert_eq!(count(), 1001, "1000 rows and the block marker");

        run("update every 10th row", || {
            items.update(|v| v.iter_mut().step_by(10).for_each(|r| r.1.push('!')));
        });

        run("swap two rows", || items.update(|v| v.swap(1, 998)));

        run("remove one row", || {
            items.update(|v| {
                v.remove(500);
            });
        });

        run("append 1000 rows", || {
            items.update(|v| v.extend(rows(1000, 1000)));
        });
        assert_eq!(count(), 1999 + 1);

        run("replace all rows", || items.set(rows(5000, 1000)));

        run("clear", || items.set(Vec::new()));
        assert_eq!(mounted.renderer.borrow().listener_count(), 0);
        black_box(&mounted);
    });
}
