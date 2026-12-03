//! A small accessibility checker over the recorded tree, run on a page that uses every
//! component. It checks the rules that components can break by construction: accessible names,
//! label and description references, unique ids, and hidden interactive content.

use std::collections::HashSet;

use penoos_ui_components::{
    AlertVariant, BadgeVariant, ButtonProps, CardProps, Orientation, TextFieldProps, ToggleProps,
    alert, badge, button, card, checkbox, progress, separator, skeleton, spinner, switch,
    text_field,
};
use penoos_ui_reactive::Signal;
use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
use penoos_ui_view::{Model, Shared, Slot, append_child, create_element, create_text, mount};

type R = RecordingRenderer;

fn walk(r: &R, node: RecordedNode, visit: &mut impl FnMut(RecordedNode)) {
    visit(node);
    for child in r.children(node) {
        walk(r, *child, visit);
    }
}

fn text(r: &R, node: RecordedNode) -> String {
    let mut out = String::new();
    walk(r, node, &mut |n| {
        if r.attr(n, "aria-hidden") != Some("true")
            && let Some(t) = r.text(n)
        {
            out.push_str(t);
        }
    });
    out.trim().to_owned()
}

/// Returns every violation found under `root`.
fn violations(r: &R, root: RecordedNode) -> Vec<String> {
    let mut nodes = Vec::new();
    walk(r, root, &mut |n| nodes.push(n));
    let ids: Vec<&str> = nodes.iter().filter_map(|n| r.attr(*n, "id")).collect();
    let mut problems = Vec::new();

    let mut seen = HashSet::new();
    for id in &ids {
        if !seen.insert(*id) {
            problems.push(format!("duplicate id `{id}`"));
        }
    }
    let by_id = |id: &str| nodes.iter().copied().find(|n| r.attr(*n, "id") == Some(id));

    for node in &nodes {
        let tag = r.tag(*node).unwrap_or("");
        let role = r.attr(*node, "role");
        for attribute in ["aria-labelledby", "aria-describedby"] {
            if let Some(list) = r.attr(*node, attribute) {
                for id in list.split_whitespace() {
                    if by_id(id).is_none() {
                        problems.push(format!("<{tag}> {attribute} points to missing id `{id}`"));
                    }
                }
            }
        }
        let interactive = matches!(tag, "button" | "input") || role == Some("checkbox");
        if interactive && r.attr(*node, "aria-hidden") == Some("true") {
            problems.push(format!("interactive <{tag}> is aria-hidden"));
        }
        let needs_name = matches!(tag, "button" | "input")
            || matches!(role, Some("progressbar" | "status" | "checkbox" | "switch"));
        if needs_name && role != Some("status") || (role == Some("status") && tag == "span") {
            let by_label = r
                .attr(*node, "aria-labelledby")
                .and_then(by_id)
                .map(|n| text(r, n));
            let by_for = r.attr(*node, "id").and_then(|id| {
                nodes
                    .iter()
                    .copied()
                    .find(|n| r.tag(*n) == Some("label") && r.attr(*n, "for") == Some(id))
                    .map(|n| text(r, n))
            });
            let name = [
                r.attr(*node, "aria-label").map(str::to_owned),
                by_label,
                by_for,
                (tag == "button").then(|| text(r, *node)),
            ]
            .into_iter()
            .flatten()
            .find(|n| !n.is_empty());
            if name.is_none() {
                problems.push(format!("<{tag} role={role:?}> has no accessible name"));
            }
        }
        if tag == "input" && r.attr(*node, "type") != Some("hidden") {
            let has_label = r.attr(*node, "id").is_some_and(|id| {
                nodes
                    .iter()
                    .any(|n| r.tag(*n) == Some("label") && r.attr(*n, "for") == Some(id))
            });
            if !has_label && r.attr(*node, "aria-label").is_none() {
                problems.push("an input has no label".to_owned());
            }
        }
    }
    problems
}

fn kitchen_sink(r: &Shared<R>) -> RecordedNode {
    let root = create_element(r, "main");
    let (name, news, dark) = (
        Signal::new(String::new()),
        Signal::new(true),
        Signal::new(false),
    );
    let error = Signal::new(Some("Required".to_owned()));
    let progress_value = Signal::new(40.0);
    let content = Slot::<R>::new(|r| create_text(r, "Inside the card"));
    let parts = [
        button(r, ButtonProps::new("Save").on_click(|| {})),
        button(r, ButtonProps::new("×").aria_label("Close")),
        text_field(
            r,
            TextFieldProps::new("name", "Name", Model::new(name))
                .description("Shown on your profile")
                .error(error)
                .required(),
        ),
        checkbox(
            r,
            ToggleProps::new("news", "Newsletter", Model::new(news)).description("Monthly"),
        ),
        switch(r, ToggleProps::new("dark", "Dark mode", Model::new(dark))),
        card(
            r,
            CardProps::new("plan").title("Plan").description("Pro"),
            &content,
        ),
        badge(r, "New", BadgeVariant::Accent),
        alert(r, AlertVariant::Danger, "Error", "It failed"),
        alert(r, AlertVariant::Info, "Note", "Be aware"),
        separator(r, Orientation::Horizontal, false),
        separator(r, Orientation::Vertical, true),
        spinner(r, "Loading"),
        progress(r, "Upload", Some(progress_value), 100.0),
        progress(r, "Preparing", None, 100.0),
        skeleton(r, "10rem", "1rem"),
    ];
    for part in parts {
        append_child(r, &root, &part);
    }
    root
}

#[test]
fn a_page_with_every_component_has_no_accessibility_violations() {
    let m = mount(kitchen_sink, RecordingRenderer::new());
    let renderer = m.renderer.borrow();
    let problems = violations(&renderer, m.root);
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn the_checker_finds_the_problems_it_claims_to() {
    let m = mount(
        |r| {
            let root = create_element(r, "div");
            let nameless = create_element(r, "button");
            let unlabelled = create_element(r, "input");
            let dangling = create_element(r, "input");
            penoos_ui_view::set_attribute(r, &dangling, "id", "x");
            penoos_ui_view::set_attribute(r, &dangling, "aria-label", "x");
            penoos_ui_view::set_attribute(r, &dangling, "aria-describedby", "missing");
            let twin_a = create_element(r, "p");
            let twin_b = create_element(r, "p");
            penoos_ui_view::set_attribute(r, &twin_a, "id", "same");
            penoos_ui_view::set_attribute(r, &twin_b, "id", "same");
            let hidden = create_element(r, "button");
            penoos_ui_view::set_attribute(r, &hidden, "aria-label", "h");
            penoos_ui_view::set_attribute(r, &hidden, "aria-hidden", "true");
            for n in [nameless, unlabelled, dangling, twin_a, twin_b, hidden] {
                append_child(r, &root, &n);
            }
            root
        },
        RecordingRenderer::new(),
    );
    let problems = violations(&m.renderer.borrow(), m.root);
    for expected in [
        "<button role=None> has no accessible name",
        "an input has no label",
        "points to missing id `missing`",
        "duplicate id `same`",
        "interactive <button> is aria-hidden",
    ] {
        assert!(
            problems.iter().any(|p| p.contains(expected)),
            "missing `{expected}` in {problems:#?}"
        );
    }
}
