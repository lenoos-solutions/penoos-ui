//! HTML output of `view!` through the SSR renderer. Snapshots are exact strings.

use std::cell::Cell;
use std::rc::Rc;

use penoos_ui_macros::view;
use penoos_ui_reactive::Signal;
use penoos_ui_router::{MemoryHistory, Outlet, RouteSpec, RouteTable, Router};
use penoos_ui_ssr::{SsrRenderer, render_to_string};
use penoos_ui_view::{Renderer, append_child, create_element, create_text, on_mount};

fn html(
    build: impl FnOnce(&penoos_ui_view::Shared<SsrRenderer>) -> penoos_ui_ssr::SsrNode,
) -> String {
    render_to_string(build).html
}

#[test]
fn renders_elements_attributes_and_text() {
    let page = html(view! { <div class="card" id="a"><span>"Hello"</span></div> });
    assert_eq!(page, r#"<div class="card" id="a"><span>Hello</span></div>"#);
}

#[test]
fn text_and_attributes_are_escaped_by_context() {
    let name = String::from("<script>alert(1)</script> & \"quotes\" 'single'");
    let page = html({
        // Each binding is its own effect, so each one owns its copy.
        let (title, body) = (name.clone(), name.clone());
        view! { <p title={title.clone()}>{body.clone()}</p> }
    });
    assert_eq!(
        page,
        "<p title=\"&lt;script&gt;alert(1)&lt;/script&gt; &amp; &quot;quotes&quot; &#39;single&#39;\">\
         &lt;script&gt;alert(1)&lt;/script&gt; &amp; \"quotes\" 'single'</p>"
    );
    assert!(!page.contains("<script"));
}

#[test]
fn signals_render_their_current_value() {
    let count = Signal::new(41);
    count.set(42);
    let page = html(view! { <p>"Count: " {count.get()}</p> });
    assert_eq!(page, "<p>Count: <!--s-->42</p>");
}

#[test]
fn classes_and_styles_are_written_and_merged() {
    let active = true;
    let page = html(
        view! { <div class="a b" class:b={active} class:c={active} class:d={false} style:width={"10px"} style:color={"red"}></div> },
    );
    assert_eq!(
        page,
        r#"<div class="a b c" style="width:10px;color:red"></div>"#
    );
}

#[test]
fn show_hides_with_display_none() {
    let page = html(view! { <p show={false}>"x"</p> });
    assert_eq!(page, r#"<p style="display:none">x</p>"#);
}

#[test]
fn void_elements_have_no_end_tag() {
    let page = html(view! { <div><input type="text" value="v" /><br /></div> });
    assert_eq!(page, r#"<div><input type="text" value="v"><br></div>"#);
}

#[test]
fn blocks_leave_position_markers_and_render_their_branch() {
    let shown = Signal::new(true);
    let page = html(view! { <ul><Show when={shown.get()}><li>"yes"</li></Show></ul> });
    assert_eq!(page, "<ul><li>yes</li><!----></ul>");

    shown.set(false);
    let page = html(view! { <ul><Show when={shown.get()}><li>"yes"</li></Show></ul> });
    assert_eq!(page, "<ul><!----></ul>");
}

#[test]
fn lists_render_every_item_in_order() {
    let items = Signal::new(vec![1, 2, 3]);
    let page = html(view! {
        <ul><For each={items.get()} key={|n: &i32| *n} item="n"><li>{n}</li></For></ul>
    });
    assert_eq!(page, "<ul><li>1</li><li>2</li><li>3</li><!----></ul>");
}

#[test]
fn event_handlers_and_models_are_accepted_and_dropped() {
    let clicks = Rc::new(Cell::new(0));
    let render = render_to_string({
        let clicks = Rc::clone(&clicks);
        move |r| {
            let button = create_element(r, "button");
            let clicks = Rc::clone(&clicks);
            penoos_ui_view::add_listener(r, &button, "click", Box::new(move || clicks.set(1)));
            append_child(r, &button, &create_text(r, "go"));
            button
        }
    });
    assert_eq!(render.html, "<button>go</button>");
    assert_eq!(clicks.get(), 0, "the server never runs handlers");
}

#[test]
fn unsafe_attributes_and_urls_are_refused_and_reported() {
    let render = render_to_string(|r| {
        let a = create_element(r, "a");
        penoos_ui_view::set_attribute(r, &a, "onclick", "alert(1)");
        penoos_ui_view::set_attribute(r, &a, "href", " JaVa\tScRiPt:alert(1)");
        penoos_ui_view::set_attribute(r, &a, "title", "ok");
        penoos_ui_view::set_attribute(r, &a, "x\"y", "1");
        penoos_ui_view::set_attribute(r, &a, "src", "data:text/html;base64,PHNjcmlwdD4=");
        a
    });
    assert_eq!(render.html, r#"<a title="ok"></a>"#);
    assert_eq!(render.warnings.len(), 4);
}

#[test]
fn safe_urls_and_image_data_urls_pass() {
    let page = html(|r| {
        let a = create_element(r, "img");
        penoos_ui_view::set_attribute(r, &a, "src", "data:image/png;base64,AAAA");
        a
    });
    assert_eq!(page, r#"<img src="data:image/png;base64,AAAA">"#);
}

#[test]
fn style_values_cannot_inject_css() {
    let render = render_to_string(|r| {
        let d = create_element(r, "div");
        penoos_ui_view::set_style(r, &d, "color", "red; background: url(x)");
        penoos_ui_view::set_style(r, &d, "width", "expression(alert(1))");
        penoos_ui_view::set_style(r, &d, "bad prop", "1");
        penoos_ui_view::set_style(r, &d, "height", "5px");
        d
    });
    assert_eq!(render.html, r#"<div style="height:5px"></div>"#);
    assert_eq!(render.warnings.len(), 3);
}

#[test]
fn script_text_that_could_close_the_element_is_dropped() {
    let page = html(|r| {
        let s = create_element(r, "script");
        append_child(r, &s, &create_text(r, "var a = 1;</script><b>x"));
        s
    });
    assert_eq!(page, "<script></script>");
    let page = html(|r| {
        let s = create_element(r, "style");
        append_child(r, &s, &create_text(r, "a > b { color: red }"));
        s
    });
    assert_eq!(
        page, "<style>a > b { color: red }</style>",
        "plain CSS is kept as written"
    );
}

#[test]
fn an_invalid_tag_name_is_replaced() {
    let render = render_to_string(|r| create_element(r, "x onload=alert(1)"));
    assert_eq!(render.html, "<div></div>");
    assert_eq!(render.warnings.len(), 1);
}

#[test]
fn mount_hooks_never_run_on_the_server_nor_later() {
    let ran = Rc::new(Cell::new(false));
    render_to_string({
        let ran = Rc::clone(&ran);
        move |r| {
            on_mount(move || ran.set(true));
            create_element(r, "p")
        }
    });
    assert!(!ran.get());

    // A later build on the same thread must not run the first render's hook.
    render_to_string(|r| create_element(r, "p"));
    assert!(!ran.get());
}

#[test]
fn effects_are_disposed_after_the_render() {
    let signal = Signal::new(0);
    let runs = Rc::new(Cell::new(0));
    render_to_string({
        let runs = Rc::clone(&runs);
        move |r| {
            let runs = Rc::clone(&runs);
            penoos_ui_reactive::effect(move || {
                signal.get();
                runs.set(runs.get() + 1);
            });
            create_element(r, "p")
        }
    });
    assert_eq!(runs.get(), 1);
    signal.set(1);
    assert_eq!(runs.get(), 1, "the request left no live effects");
}

#[test]
fn a_panicking_build_still_disposes_its_scope() {
    let signal = Signal::new(0);
    let runs = Rc::new(Cell::new(0));
    let counter = Rc::clone(&runs);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        render_to_string(move |_| {
            penoos_ui_reactive::effect(move || {
                signal.get();
                counter.set(counter.get() + 1);
            });
            panic!("view failed");
        })
    }));
    assert!(result.is_err());
    signal.set(1);
    assert_eq!(runs.get(), 1);
}

#[test]
fn a_route_renders_its_view_on_the_server() {
    let mut table = RouteTable::<()>::new();
    table.add(RouteSpec::new("/")).unwrap();
    table.add(RouteSpec::new("/users/:id<u64>")).unwrap();
    let router = Router::new(table, MemoryHistory::new("/users/42"));
    let reader = router.clone();
    let page = html(move |r| {
        let main = create_element(r, "main");
        let reader2 = reader.clone();
        Outlet::<SsrRenderer>::new()
            .route("/", |r| create_text(r, "home"))
            .route("/users/:id<u64>", move |r| {
                let id = match reader2.current().resolution {
                    penoos_ui_router::Resolution::Found(m) => {
                        m.params.get("id").unwrap().to_owned()
                    }
                    _ => String::new(),
                };
                let p = create_element(r, "p");
                append_child(r, &p, &create_text(r, &format!("user {id}")));
                p
            })
            .not_found(|r| create_text(r, "404"))
            .mount(r, &main, &reader, 0);
        main
    });
    assert_eq!(page, "<main><p>user 42</p><!----></main>");
}

#[test]
fn deep_trees_do_not_overflow_the_stack() {
    let page = html(|r| {
        let root = create_element(r, "div");
        let mut current = root;
        for _ in 0..20_000 {
            let next = create_element(r, "div");
            append_child(r, &current, &next);
            current = next;
        }
        root
    });
    assert!(page.starts_with("<div><div>"));
    assert_eq!(page.matches("</div>").count(), 20_001);
}

#[test]
fn renderer_reads_back_written_values() {
    let mut r = SsrRenderer::new();
    let input = r.create_element("input");
    r.write_value(&input, "typed");
    assert_eq!(r.read_value(&input), "typed");
    assert_eq!(r.to_html(input), r#"<input value="typed">"#);
}

#[test]
fn the_server_skips_directives_that_need_a_browser() {
    use penoos_ui_view::{Capability, Directive, use_directive};

    struct Tooltip(Rc<Cell<bool>>);
    impl Directive<SsrRenderer> for Tooltip {
        type Value = ();
        fn requires(&self) -> &'static [Capability] {
            &[Capability::Layers]
        }
        fn mounted(
            &self,
            _: &penoos_ui_view::Shared<SsrRenderer>,
            _: &penoos_ui_ssr::SsrNode,
            _: &(),
        ) {
            self.0.set(true);
        }
    }

    let ran = Rc::new(Cell::new(false));
    let flag = Rc::clone(&ran);
    let page = html(move |r| {
        let button = create_element(r, "button");
        assert!(use_directive(r, &button, Tooltip(flag), || ()).is_err());
        button
    });
    assert_eq!(page, "<button></button>");
    assert!(!ran.get());
}
