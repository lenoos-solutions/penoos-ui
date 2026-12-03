//! Behavior of `view!` against the recording renderer. Each test checks one binding kind.

use penoos_ui_macros::view;
use penoos_ui_reactive::Signal;
use penoos_ui_view::Renderer;
use penoos_ui_view::mount;
use penoos_ui_view::testing::RecordingRenderer;

#[test]
fn builds_static_structure_once() {
    let mounted = mount(
        view! { <div class="card"><span>"Hello"</span></div> },
        RecordingRenderer::new(),
    );
    let renderer = mounted.renderer.borrow();

    assert_eq!(renderer.tag(mounted.root), Some("div"));
    assert_eq!(renderer.attr(mounted.root, "class"), Some("card"));
    let children = renderer.children(mounted.root);
    assert_eq!(children.len(), 1);
    assert_eq!(renderer.tag(children[0]), Some("span"));
    let text = renderer.children(children[0])[0];
    assert_eq!(renderer.text(text), Some("Hello"));
}

#[test]
fn text_binding_updates_only_when_its_signal_changes() {
    let count = Signal::new(1);
    let mounted = mount(
        view! { <p>"Count: " {count.get()}</p> },
        RecordingRenderer::new(),
    );
    let text_node = mounted.renderer.borrow().children(mounted.root)[1];
    assert_eq!(mounted.renderer.borrow().text(text_node), Some("1"));

    count.set(2);
    assert_eq!(mounted.renderer.borrow().text(text_node), Some("2"));
}

#[test]
fn dynamic_attribute_follows_its_signal() {
    let url = Signal::new("/home".to_owned());
    let mounted = mount(
        view! { <a href={url.get()}>"link"</a> },
        RecordingRenderer::new(),
    );
    assert_eq!(
        mounted.renderer.borrow().attr(mounted.root, "href"),
        Some("/home")
    );

    url.set("/about".to_owned());
    assert_eq!(
        mounted.renderer.borrow().attr(mounted.root, "href"),
        Some("/about")
    );
}

#[test]
fn class_directive_adds_and_removes_the_class() {
    let active = Signal::new(false);
    let mounted = mount(
        view! { <button class:active={active.get()}>"Go"</button> },
        RecordingRenderer::new(),
    );
    assert!(!mounted.renderer.borrow().has_class(mounted.root, "active"));

    active.set(true);
    assert!(mounted.renderer.borrow().has_class(mounted.root, "active"));

    active.set(false);
    assert!(!mounted.renderer.borrow().has_class(mounted.root, "active"));
}

#[test]
fn listener_runs_its_handler_and_the_binding_reflects_the_change() {
    let count = Signal::new(0);
    let mounted = mount(
        view! {
            <button on:click={move || count.update(|c| *c += 1)}>
                {count.get()}
            </button>
        },
        RecordingRenderer::new(),
    );
    let text_node = mounted.renderer.borrow().children(mounted.root)[0];

    let ran = RecordingRenderer::fire(&mounted.renderer, mounted.root, "click");
    assert_eq!(ran, 1);
    assert_eq!(count.get(), 1);
    assert_eq!(mounted.renderer.borrow().text(text_node), Some("1"));
}

#[test]
fn void_and_custom_elements_are_built() {
    let mounted = mount(
        view! { <div><input type="text" /><custom:my-card>"x"</custom:my-card></div> },
        RecordingRenderer::new(),
    );
    let renderer = mounted.renderer.borrow();
    let children = renderer.children(mounted.root);
    assert_eq!(renderer.tag(children[0]), Some("input"));
    assert_eq!(renderer.attr(children[0], "type"), Some("text"));
    assert!(renderer.children(children[0]).is_empty());
    assert_eq!(renderer.tag(children[1]), Some("my-card"));
}

#[test]
fn show_adds_and_removes_its_child() {
    let open = Signal::new(false);
    let mounted = mount(
        view! { <div><Show when={open.get()}><span>"panel"</span></Show></div> },
        RecordingRenderer::new(),
    );
    assert_eq!(mounted.renderer.borrow().children(mounted.root).len(), 1);

    open.set(true);
    let shown = mounted.renderer.borrow().children(mounted.root).to_vec();
    assert_eq!(shown.len(), 2);
    assert_eq!(mounted.renderer.borrow().tag(shown[0]), Some("span"));

    open.set(false);
    assert_eq!(mounted.renderer.borrow().children(mounted.root).len(), 1);
}

#[test]
fn for_renders_one_child_per_item_and_follows_the_list() {
    let items = Signal::new(vec![1, 2]);
    let mounted = mount(
        view! {
            <ul>
                <For each={items.get()} key={|n| *n} item="n">
                    <li>{n}</li>
                </For>
            </ul>
        },
        RecordingRenderer::new(),
    );
    let texts = |m: &penoos_ui_view::Mounted<RecordingRenderer>| -> Vec<String> {
        let r = m.renderer.borrow();
        r.children(m.root)
            .iter()
            .filter_map(|li| {
                r.children(*li)
                    .first()
                    .and_then(|t| r.text(*t))
                    .map(str::to_owned)
            })
            .collect()
    };
    assert_eq!(texts(&mounted), ["1", "2"]);

    items.set(vec![3, 2, 1]);
    assert_eq!(texts(&mounted), ["3", "2", "1"]);
}

#[test]
fn model_writes_the_value_to_the_control_and_back() {
    let text = penoos_ui_reactive::Signal::new(String::from("first"));
    let model = penoos_ui_view::Model::new(text);
    let mounted = mount(
        view! { <input model:value={model} /> },
        RecordingRenderer::new(),
    );
    let input = mounted.root;
    assert_eq!(
        mounted.renderer.borrow().attr(input, "value"),
        Some("first")
    );

    model.set(String::from("second"));
    assert_eq!(
        mounted.renderer.borrow().attr(input, "value"),
        Some("second")
    );

    mounted.renderer.borrow_mut().write_value(&input, "typed");
    RecordingRenderer::fire(&mounted.renderer, input, "input");
    assert_eq!(text.get(), "typed");
}
