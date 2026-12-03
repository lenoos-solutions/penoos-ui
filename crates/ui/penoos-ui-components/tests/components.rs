//! Behavior of every component, with the recording renderer, plus exact HTML snapshots from the
//! server renderer.

use std::cell::Cell;
use std::rc::Rc;

use penoos_ui_components::{
    AlertVariant, BadgeVariant, ButtonKind, ButtonProps, ButtonSize, ButtonVariant, CardProps,
    InputKind, Orientation, TextFieldProps, ToggleProps, alert, badge, button, card, checkbox,
    progress, separator, skeleton, spinner, switch, text_field,
};
use penoos_ui_reactive::Signal;
use penoos_ui_ssr::render_to_string;
use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
use penoos_ui_view::{Model, Mounted, Shared, Slot, create_text, mount};

type R = RecordingRenderer;

fn build(f: impl FnOnce(&Shared<R>) -> RecordedNode) -> Mounted<R> {
    mount(f, RecordingRenderer::new())
}

fn attr(m: &Mounted<R>, node: RecordedNode, name: &str) -> Option<String> {
    m.renderer.borrow().attr(node, name).map(str::to_owned)
}

/// The first descendant (or the node itself) with this tag.
fn find(m: &Mounted<R>, node: RecordedNode, tag: &str) -> Option<RecordedNode> {
    let r = m.renderer.borrow();
    fn walk(r: &R, node: RecordedNode, tag: &str) -> Option<RecordedNode> {
        if r.tag(node) == Some(tag) {
            return Some(node);
        }
        r.children(node).iter().find_map(|c| walk(r, *c, tag))
    }
    walk(&r, node, tag)
}

fn text_of(m: &Mounted<R>, node: RecordedNode) -> String {
    let r = m.renderer.borrow();
    fn walk(r: &R, node: RecordedNode, out: &mut String) {
        if let Some(t) = r.text(node) {
            out.push_str(t);
        }
        for c in r.children(node) {
            walk(r, *c, out);
        }
    }
    let mut out = String::new();
    walk(&r, node, &mut out);
    out
}

fn click(m: &Mounted<R>, node: RecordedNode) -> usize {
    RecordingRenderer::fire(&m.renderer, node, "click")
}

// ---- Button ----

#[test]
fn a_button_is_a_real_button_with_its_label_and_classes() {
    let page = render_to_string(|r| {
        button(
            r,
            ButtonProps::new("Save")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Lg)
                .kind(ButtonKind::Submit),
        )
    });
    assert_eq!(
        page.html,
        "<button class=\"penoos-button penoos-button--outline penoos-button--lg\" type=\"submit\">\
         <span class=\"penoos-spinner penoos-spinner--inline\" aria-hidden=\"true\" \
         style=\"display:none\"></span><span class=\"penoos-sr-only\" aria-live=\"polite\"><!----></span>Save</button>"
    );
}

#[test]
fn clicking_a_button_runs_its_handler() {
    let clicks = Rc::new(Cell::new(0));
    let counter = Rc::clone(&clicks);
    let m = build(|r| {
        button(
            r,
            ButtonProps::new("Go").on_click(move || counter.set(counter.get() + 1)),
        )
    });
    click(&m, m.root);
    click(&m, m.root);
    assert_eq!(clicks.get(), 2);
}

#[test]
fn a_disabled_button_leaves_the_tab_order_and_ignores_clicks() {
    let disabled = Signal::new(true);
    let clicks = Rc::new(Cell::new(0));
    let counter = Rc::clone(&clicks);
    let m = build(|r| {
        button(
            r,
            ButtonProps::new("Go")
                .disabled(disabled)
                .on_click(move || counter.set(counter.get() + 1)),
        )
    });
    assert_eq!(attr(&m, m.root, "disabled").as_deref(), Some(""));
    click(&m, m.root);
    assert_eq!(clicks.get(), 0);

    disabled.set(false);
    assert_eq!(attr(&m, m.root, "disabled"), None);
    click(&m, m.root);
    assert_eq!(clicks.get(), 1);
}

#[test]
fn a_loading_button_stays_focusable_announces_busy_and_ignores_clicks() {
    let loading = Signal::new(false);
    let clicks = Rc::new(Cell::new(0));
    let counter = Rc::clone(&clicks);
    let m = build(|r| {
        button(
            r,
            ButtonProps::new("Save")
                .loading(loading)
                .on_click(move || counter.set(counter.get() + 1)),
        )
    });
    let spinner_node = find(&m, m.root, "span").unwrap();
    assert_eq!(attr(&m, m.root, "aria-busy"), None);
    assert_eq!(
        m.renderer.borrow().style(spinner_node, "display"),
        Some("none")
    );

    loading.set(true);
    assert_eq!(attr(&m, m.root, "aria-busy").as_deref(), Some("true"));
    assert_eq!(attr(&m, m.root, "aria-disabled").as_deref(), Some("true"));
    assert_eq!(
        attr(&m, m.root, "disabled"),
        None,
        "it must stay in the tab order"
    );
    assert!(m.renderer.borrow().has_class(m.root, "is-loading"));
    assert_eq!(m.renderer.borrow().style(spinner_node, "display"), None);
    click(&m, m.root);
    assert_eq!(clicks.get(), 0);

    loading.set(false);
    click(&m, m.root);
    assert_eq!(clicks.get(), 1);
    assert_eq!(attr(&m, m.root, "aria-busy"), None);
}

#[test]
fn an_explicit_accessible_name_is_set_only_when_given() {
    let plain = build(|r| button(r, ButtonProps::new("Close")));
    assert_eq!(attr(&plain, plain.root, "aria-label"), None);
    let named = build(|r| button(r, ButtonProps::new("×").aria_label("Close dialog")));
    assert_eq!(
        attr(&named, named.root, "aria-label").as_deref(),
        Some("Close dialog")
    );
}

// ---- Text field ----

fn field(
    value: Signal<String>,
    error: Option<Signal<Option<String>>>,
    description: bool,
    required: bool,
) -> Mounted<R> {
    build(move |r| {
        let mut props =
            TextFieldProps::new("email", "Email", Model::new(value)).kind(InputKind::Email);
        if description {
            props = props.description("We never share it.");
        }
        if let Some(error) = error {
            props = props.error(error);
        }
        if required {
            props = props.required();
        }
        text_field(r, props)
    })
}

#[test]
fn a_field_binds_its_label_input_and_help_text() {
    let m = field(Signal::new(String::new()), None, true, false);
    let label = find(&m, m.root, "label").unwrap();
    let input = find(&m, m.root, "input").unwrap();
    assert_eq!(attr(&m, label, "for"), attr(&m, input, "id"));
    assert_eq!(attr(&m, input, "type").as_deref(), Some("email"));
    assert_eq!(
        attr(&m, input, "aria-describedby").as_deref(),
        Some("email-description")
    );
    assert_eq!(attr(&m, input, "aria-invalid"), None);
    assert_eq!(text_of(&m, label), "Email");
}

#[test]
fn typing_writes_the_model_and_the_model_writes_the_input() {
    let value = Signal::new(String::from("a@b.c"));
    let m = field(value, None, false, false);
    let input = find(&m, m.root, "input").unwrap();
    assert_eq!(attr(&m, input, "value").as_deref(), Some("a@b.c"));

    value.set(String::from("x@y.z"));
    assert_eq!(attr(&m, input, "value").as_deref(), Some("x@y.z"));

    penoos_ui_view::Renderer::write_value(&mut *m.renderer.borrow_mut(), &input, "typed");
    RecordingRenderer::fire(&m.renderer, input, "input");
    assert_eq!(value.get(), "typed");
}

#[test]
fn an_error_marks_the_input_invalid_and_is_announced_politely() {
    let error = Signal::new(None);
    let m = field(Signal::new(String::new()), Some(error), true, false);
    let input = find(&m, m.root, "input").unwrap();
    let live = m
        .renderer
        .borrow()
        .children(m.root)
        .iter()
        .copied()
        .find(|n| attr(&m, *n, "id").as_deref() == Some("email-error"))
        .expect("the error element is always present");
    assert_eq!(attr(&m, live, "aria-live").as_deref(), Some("polite"));
    assert_eq!(text_of(&m, live), "");

    error.set(Some("Enter a valid email".into()));
    assert_eq!(text_of(&m, live), "Enter a valid email");
    assert_eq!(attr(&m, input, "aria-invalid").as_deref(), Some("true"));
    assert_eq!(
        attr(&m, input, "aria-describedby").as_deref(),
        Some("email-description email-error")
    );

    error.set(None);
    assert_eq!(attr(&m, input, "aria-invalid"), None);
    assert_eq!(
        attr(&m, input, "aria-describedby").as_deref(),
        Some("email-description")
    );
    assert_eq!(text_of(&m, live), "");
}

#[test]
fn a_required_field_says_so_to_assistive_technology_and_hides_the_asterisk() {
    let m = field(Signal::new(String::new()), None, false, true);
    let input = find(&m, m.root, "input").unwrap();
    assert_eq!(attr(&m, input, "required").as_deref(), Some(""));
    assert_eq!(attr(&m, input, "aria-required").as_deref(), Some("true"));
    let star = find(&m, find(&m, m.root, "label").unwrap(), "span").unwrap();
    assert_eq!(attr(&m, star, "aria-hidden").as_deref(), Some("true"));
}

// ---- Checkbox and switch ----

fn toggle_page(
    make: fn(&Shared<R>, ToggleProps) -> RecordedNode,
    checked: Signal<bool>,
    disabled: Signal<bool>,
) -> Mounted<R> {
    build(move |r| {
        make(
            r,
            ToggleProps::new("news", "Newsletter", Model::new(checked))
                .description("Monthly.")
                .disabled(disabled),
        )
    })
}

#[test]
fn checkbox_and_switch_have_their_roles_and_follow_the_model() {
    for (make, role) in [
        (
            checkbox::<R> as fn(&Shared<R>, ToggleProps) -> RecordedNode,
            "checkbox",
        ),
        (switch::<R>, "switch"),
    ] {
        let checked = Signal::new(false);
        let m = toggle_page(make, checked, Signal::new(false));
        let control = find(&m, m.root, "button").unwrap();
        assert_eq!(attr(&m, control, "role").as_deref(), Some(role));
        assert_eq!(attr(&m, control, "aria-checked").as_deref(), Some("false"));
        assert_eq!(
            attr(&m, control, "aria-describedby").as_deref(),
            Some("news-description")
        );

        click(&m, control);
        assert!(checked.get(), "{role}: a click flips the model");
        assert_eq!(attr(&m, control, "aria-checked").as_deref(), Some("true"));

        checked.set(false);
        assert_eq!(
            attr(&m, control, "aria-checked").as_deref(),
            Some("false"),
            "{role}: the model drives the state"
        );
    }
}

#[test]
fn the_toggle_is_named_by_its_visible_label() {
    let m = toggle_page(checkbox::<R>, Signal::new(false), Signal::new(false));
    let control = find(&m, m.root, "button").unwrap();
    let label = find(&m, m.root, "label").unwrap();
    assert_eq!(attr(&m, control, "aria-labelledby"), attr(&m, label, "id"));
    assert_eq!(attr(&m, label, "for"), attr(&m, control, "id"));
    assert_eq!(text_of(&m, label), "Newsletter");
}

#[test]
fn a_disabled_toggle_ignores_clicks() {
    let (checked, disabled) = (Signal::new(false), Signal::new(true));
    let m = toggle_page(switch::<R>, checked, disabled);
    let control = find(&m, m.root, "button").unwrap();
    assert_eq!(attr(&m, control, "disabled").as_deref(), Some(""));
    click(&m, control);
    assert!(!checked.get());
    disabled.set(false);
    click(&m, control);
    assert!(checked.get());
}

// ---- Card ----

#[test]
fn a_card_is_labelled_by_its_title_and_renders_its_slot() {
    let slot = Slot::<R>::new(|r| create_text(r, "body text"));
    let m = build(|r| {
        card(
            r,
            CardProps::new("plan")
                .title("Pro plan")
                .description("For teams")
                .heading_level(2),
            &slot,
        )
    });
    assert_eq!(m.renderer.borrow().tag(m.root), Some("section"));
    let heading = find(&m, m.root, "h2").expect("the level is configurable");
    assert_eq!(attr(&m, m.root, "aria-labelledby"), attr(&m, heading, "id"));
    assert_eq!(text_of(&m, m.root), "Pro planFor teamsbody text");
}

#[test]
fn a_card_without_a_title_or_content_has_no_empty_wrapper_or_label() {
    let m = build(|r| card(r, CardProps::new("x"), &Slot::empty()));
    assert_eq!(attr(&m, m.root, "aria-labelledby"), None);
    assert!(m.renderer.borrow().children(m.root).is_empty());
    let clamped = build(|r| {
        card(
            r,
            CardProps::new("y").title("T").heading_level(9),
            &Slot::empty(),
        )
    });
    assert!(
        find(&clamped, clamped.root, "h6").is_some(),
        "levels are clamped to 1..=6"
    );
}

// ---- Alert, badge, separator, spinner, skeleton ----

#[test]
fn alerts_use_alert_for_problems_and_status_for_news() {
    for (variant, role) in [
        (AlertVariant::Info, "status"),
        (AlertVariant::Success, "status"),
        (AlertVariant::Warning, "alert"),
        (AlertVariant::Danger, "alert"),
    ] {
        let m = build(|r| alert(r, variant, "Heads up", "Something happened"));
        assert_eq!(
            attr(&m, m.root, "role").as_deref(),
            Some(role),
            "{variant:?}"
        );
        assert_eq!(text_of(&m, m.root), "Heads upSomething happened");
    }
}

#[test]
fn badges_carry_their_variant_class() {
    let m = build(|r| badge(r, "New", BadgeVariant::Danger));
    assert!(
        m.renderer
            .borrow()
            .attr(m.root, "class")
            .unwrap()
            .contains("penoos-badge--danger")
    );
    assert_eq!(text_of(&m, m.root), "New");
}

#[test]
fn a_separator_is_semantic_or_hidden_from_assistive_technology() {
    let semantic = build(|r| separator(r, Orientation::Vertical, false));
    assert_eq!(
        attr(&semantic, semantic.root, "role").as_deref(),
        Some("separator")
    );
    assert_eq!(
        attr(&semantic, semantic.root, "aria-orientation").as_deref(),
        Some("vertical")
    );
    let decorative = build(|r| separator(r, Orientation::Horizontal, true));
    assert_eq!(
        attr(&decorative, decorative.root, "role").as_deref(),
        Some("none")
    );
    assert_eq!(attr(&decorative, decorative.root, "aria-orientation"), None);
}

#[test]
fn a_spinner_announces_its_label_and_a_skeleton_stays_silent() {
    let s = build(|r| spinner(r, "Loading results"));
    assert_eq!(attr(&s, s.root, "role").as_deref(), Some("status"));
    assert_eq!(
        attr(&s, s.root, "aria-label").as_deref(),
        Some("Loading results")
    );
    let k = build(|r| skeleton(r, "12rem", "1rem"));
    assert_eq!(attr(&k, k.root, "aria-hidden").as_deref(), Some("true"));
    assert_eq!(k.renderer.borrow().style(k.root, "width"), Some("12rem"));
}

// ---- Progress ----

#[test]
fn progress_reports_its_value_and_clamps_out_of_range_input() {
    let value = Signal::new(25.0);
    let m = build(|r| progress(r, "Upload", Some(value), 50.0));
    let bar = find(&m, m.root, "div").unwrap();
    assert_eq!(attr(&m, m.root, "role").as_deref(), Some("progressbar"));
    assert_eq!(attr(&m, m.root, "aria-valuemax").as_deref(), Some("50"));
    assert_eq!(attr(&m, m.root, "aria-valuenow").as_deref(), Some("25"));
    let width = |m: &Mounted<R>| {
        m.renderer
            .borrow()
            .style(m.renderer.borrow().children(m.root)[0], "width")
            .map(str::to_owned)
    };
    assert_eq!(width(&m).as_deref(), Some("50%"));
    let _ = bar;

    value.set(500.0);
    assert_eq!(attr(&m, m.root, "aria-valuenow").as_deref(), Some("50"));
    assert_eq!(width(&m).as_deref(), Some("100%"));
    value.set(-3.0);
    assert_eq!(attr(&m, m.root, "aria-valuenow").as_deref(), Some("0"));
    value.set(f64::NAN);
    assert_eq!(
        attr(&m, m.root, "aria-valuenow"),
        None,
        "a non-number reads as unknown"
    );
}

#[test]
fn indeterminate_progress_has_no_value_and_a_bad_max_falls_back() {
    let m = build(|r| progress(r, "Working", None, f64::NAN));
    assert_eq!(attr(&m, m.root, "aria-valuenow"), None);
    assert_eq!(attr(&m, m.root, "aria-valuemax").as_deref(), Some("100"));
    assert!(m.renderer.borrow().has_class(m.root, "is-indeterminate"));
}

// ---- Server render ----

#[test]
fn components_render_on_the_server_with_the_same_markup() {
    let value = Signal::new(String::from("hi"));
    let page = render_to_string(|r| {
        text_field(
            r,
            TextFieldProps::new("name", "Name", Model::new(value))
                .description("Your name")
                .required(),
        )
    });
    assert!(page.warnings.is_empty(), "{:?}", page.warnings);
    assert!(page.html.starts_with(
        "<div class=\"penoos-field\"><label class=\"penoos-label\" for=\"name\">Name<span"
    ));
    assert!(page.html.contains("value=\"hi\""));
    assert!(page.html.contains("aria-describedby=\"name-description\""));
    assert!(
        page.html.contains(
            "<p class=\"penoos-error\" id=\"name-error\" aria-live=\"polite\"><!----></p>"
        )
    );
}
