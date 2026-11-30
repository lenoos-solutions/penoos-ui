//! Listeners follow the scope that registered them.

use penoos_reactive::Scope;
use penoos_view::testing::RecordingRenderer;
use penoos_view::{add_listener, create_element, mount};

#[test]
fn disposing_the_scope_removes_its_listeners() {
    let scope = Scope::new();
    let m = scope.run(|| {
        mount(
            |r| {
                let button = create_element(r, "button");
                add_listener(r, &button, "click", Box::new(|| {}));
                add_listener(r, &button, "focus", Box::new(|| {}));
                button
            },
            RecordingRenderer::new(),
        )
    });
    assert_eq!(m.renderer.borrow().listener_count(), 2);

    scope.dispose();

    assert_eq!(m.renderer.borrow().listener_count(), 0);
    assert_eq!(RecordingRenderer::fire(&m.renderer, m.root, "click"), 0);
}

#[test]
fn a_listener_outside_a_scope_stays() {
    let m = mount(
        |r| {
            let button = create_element(r, "button");
            add_listener(r, &button, "click", Box::new(|| {}));
            button
        },
        RecordingRenderer::new(),
    );
    assert_eq!(m.renderer.borrow().listener_count(), 1);
}

#[test]
fn platform_neutral_gestures_register_named_events() {
    use penoos_view::{add_gesture, create_element, Gesture};
    let m = penoos_view::mount(
        |r| {
            let node = create_element(r, "button");
            add_gesture(r, &node, Gesture::Tap, Box::new(|| {}));
            add_gesture(r, &node, Gesture::Hold, Box::new(|| {}));
            add_gesture(r, &node, Gesture::Swipe, Box::new(|| {}));
            add_gesture(r, &node, Gesture::Repeat, Box::new(|| {}));
            node
        },
        RecordingRenderer::new(),
    );
    assert_eq!(
        penoos_view::testing::RecordingRenderer::fire(&m.renderer, m.root, "click"),
        1
    );
    assert_eq!(
        penoos_view::testing::RecordingRenderer::fire(&m.renderer, m.root, "touchhold"),
        1
    );
    assert_eq!(
        penoos_view::testing::RecordingRenderer::fire(&m.renderer, m.root, "touchswipe"),
        1
    );
    assert_eq!(
        penoos_view::testing::RecordingRenderer::fire(&m.renderer, m.root, "touchrepeat"),
        1
    );
}
