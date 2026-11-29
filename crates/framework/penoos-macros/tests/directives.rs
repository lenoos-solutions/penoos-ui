//! Built-in and custom directives in `view!`: `style:`, `show`, `ref`, and `use:`.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_macros::view;
use penoos_reactive::{Scope, Signal};
use penoos_view::testing::{RecordedNode, RecordingRenderer};
use penoos_view::{mount, Directive, NodeRef, Shared};

#[test]
fn style_binding_follows_its_signal() {
    let width = Signal::new(10);
    let mounted = mount(
        view! { <div style:width={format!("{}px", width.get())}></div> },
        RecordingRenderer::new(),
    );
    assert_eq!(
        mounted.renderer.borrow().style(mounted.root, "width"),
        Some("10px")
    );

    width.set(20);
    assert_eq!(
        mounted.renderer.borrow().style(mounted.root, "width"),
        Some("20px")
    );
}

#[test]
fn show_hides_without_removing_the_node() {
    let visible = Signal::new(true);
    let mounted = mount(
        view! { <div show={visible.get()}>"x"</div> },
        RecordingRenderer::new(),
    );
    let display = |m: &penoos_view::Mounted<RecordingRenderer>| {
        m.renderer
            .borrow()
            .style(m.root, "display")
            .map(str::to_owned)
    };
    assert_eq!(display(&mounted), None);

    visible.set(false);
    assert_eq!(display(&mounted), Some("none".to_owned()));
    assert_eq!(mounted.renderer.borrow().children(mounted.root).len(), 1);

    visible.set(true);
    assert_eq!(display(&mounted), None);
}

#[test]
fn ref_stores_the_element_node() {
    let handle = NodeRef::<RecordingRenderer>::new();
    assert!(handle.get().is_none());
    let mounted = mount(
        {
            let handle = handle.clone();
            view! { <input ref={handle} /> }
        },
        RecordingRenderer::new(),
    );
    assert_eq!(handle.get(), Some(mounted.root));
}

type Log = Rc<RefCell<Vec<String>>>;

/// Records each directive callback so tests can check the order.
struct Spy(Log);

impl Directive<RecordingRenderer> for Spy {
    type Value = i32;

    fn mounted(&self, _: &Shared<RecordingRenderer>, _: &RecordedNode, value: &i32) {
        self.0.borrow_mut().push(format!("mounted {value}"));
    }

    fn updated(&self, _: &Shared<RecordingRenderer>, _: &RecordedNode, value: &i32) {
        self.0.borrow_mut().push(format!("updated {value}"));
    }

    fn unmounted(&self, _: &Shared<RecordingRenderer>, _: &RecordedNode) {
        self.0.borrow_mut().push("unmounted".to_owned());
    }
}

#[test]
fn use_runs_mounted_updated_and_unmounted_in_order() {
    let log: Log = Rc::default();
    let value = Signal::new(1);
    let scope = Scope::new();
    let _mounted = scope.run(|| {
        let spy = Spy(Rc::clone(&log));
        mount(
            view! { <div use:spy={value.get()}></div> },
            RecordingRenderer::new(),
        )
    });
    assert_eq!(*log.borrow(), ["mounted 1"]);

    value.set(2);
    assert_eq!(*log.borrow(), ["mounted 1", "updated 2"]);

    scope.dispose();
    assert_eq!(*log.borrow(), ["mounted 1", "updated 2", "unmounted"]);

    value.set(3);
    assert_eq!(log.borrow().len(), 3, "a disposed directive stops updating");
}

#[test]
fn event_modifiers_become_listener_options() {
    let mounted = mount(
        view! { <a on:click.prevent.stop={|| {}} on:focus={|| {}}></a> },
        RecordingRenderer::new(),
    );
    let r = mounted.renderer.borrow();
    let options = r
        .listener_options(mounted.root, "click")
        .expect("click listener");
    assert!(options.prevent_default && options.stop_propagation);
    assert!(!options.once && !options.passive);
    assert_eq!(
        r.listener_options(mounted.root, "focus"),
        None,
        "no modifiers, no options"
    );
}
