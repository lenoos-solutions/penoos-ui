//! `#[component]` with props: a component takes props and returns a view built by `view!`.

use penoos_ui_macros::{Props, component, view};
use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
use penoos_ui_view::{Shared, mount};

#[derive(Props)]
struct GreetingProps {
    name: String,
    #[prop(default = 1)]
    times: u32,
}

#[component]
fn Greeting(props: GreetingProps) -> impl FnOnce(&Shared<RecordingRenderer>) -> RecordedNode {
    view! { <p class="greeting">{format!("Hello {} x{}", props.name, props.times)}</p> }
}

#[test]
fn component_renders_from_built_props() {
    let props = GreetingProps::builder()
        .name("Ada".into())
        .times(2)
        .build()
        .unwrap();
    let mounted = mount(Greeting(props), RecordingRenderer::new());
    let renderer = mounted.renderer.borrow();

    assert_eq!(renderer.tag(mounted.root), Some("p"));
    assert_eq!(renderer.attr(mounted.root, "class"), Some("greeting"));
    let text = renderer.children(mounted.root)[0];
    assert_eq!(renderer.text(text), Some("Hello Ada x2"));
}
