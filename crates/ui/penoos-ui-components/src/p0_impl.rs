//! Remaining P0 components: textarea, radio group, select, dialog, sheet, tabs,
//! Legacy private implementation for P0 component breadth.

#![allow(dead_code, missing_docs)]

use penoos_reactive::Signal;
use penoos_view::{
    add_listener, append_child, bind_model, set_attribute, set_class, Model, Renderer, Shared, Slot,
};

use crate::util::{bind_attr, el, html_bool, text_in};

/// Textarea props.
pub struct TextareaProps {
    id: String,
    label: String,
    value: Model<String>,
    rows: u32,
}

impl TextareaProps {
    pub fn new(id: &str, label: &str, value: Model<String>) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            value,
            rows: 3,
        }
    }
    pub fn rows(mut self, rows: u32) -> Self {
        self.rows = rows.max(1);
        self
    }
}

/// Builds a labelled textarea.
pub fn textarea<R: Renderer>(r: &Shared<R>, p: TextareaProps) -> R::Node {
    let wrapper = el(r, "div", &[("class", "penoos-field")]);
    let label = el(r, "label", &[("for", &p.id), ("class", "penoos-label")]);
    text_in(r, &label, &p.label);
    let node = el(
        r,
        "textarea",
        &[
            ("id", &p.id),
            ("rows", &p.rows.to_string()),
            ("class", "penoos-textarea"),
        ],
    );
    bind_model(r, &node, p.value);
    append_child(r, &wrapper, &label);
    append_child(r, &wrapper, &node);
    wrapper
}

/// A radio option: value and visible label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioOption {
    pub value: String,
    pub label: String,
}

/// Radio group props.
pub struct RadioProps {
    pub name: String,
    pub value: Model<String>,
    pub options: Vec<RadioOption>,
}

/// Builds a labelled radio group.
pub fn radio_group<R: Renderer>(r: &Shared<R>, p: RadioProps) -> R::Node {
    let group = el(
        r,
        "div",
        &[("role", "radiogroup"), ("class", "penoos-radio-group")],
    );
    for opt in p.options {
        let radio = el(
            r,
            "button",
            &[
                ("type", "button"),
                ("role", "radio"),
                ("class", "penoos-radio"),
            ],
        );
        let selected = p.value.get() == opt.value;
        set_attribute(
            r,
            &radio,
            "aria-checked",
            if selected { "true" } else { "false" },
        );
        text_in(r, &radio, &opt.label);
        let value = p.value;
        let choice = opt.value.clone();
        add_listener(
            r,
            &radio,
            "click",
            Box::new(move || value.set(choice.clone())),
        );
        append_child(r, &group, &radio);
    }
    group
}

/// Select props.
pub struct SelectProps {
    pub id: String,
    pub label: String,
    pub value: Model<String>,
    pub options: Vec<(String, String)>,
}

/// Builds a labelled native select.
pub fn select<R: Renderer>(r: &Shared<R>, p: SelectProps) -> R::Node {
    let wrapper = el(r, "div", &[("class", "penoos-field")]);
    let label = el(r, "label", &[("for", &p.id), ("class", "penoos-label")]);
    text_in(r, &label, &p.label);
    let select = el(r, "select", &[("id", &p.id), ("class", "penoos-select")]);
    bind_model(r, &select, p.value);
    for (value, text) in p.options {
        let option = el(r, "option", &[("value", &value)]);
        text_in(r, &option, &text);
        append_child(r, &select, &option);
    }
    append_child(r, &wrapper, &label);
    append_child(r, &wrapper, &select);
    wrapper
}

/// Avatar props.
#[derive(Clone, Debug)]
pub struct AvatarProps {
    pub name: String,
    pub src: Option<String>,
    pub size: u32,
}
impl AvatarProps {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            src: None,
            size: 40,
        }
    }
    pub fn src(mut self, s: &str) -> Self {
        self.src = Some(s.to_owned());
        self
    }
    pub fn size(mut self, s: u32) -> Self {
        self.size = s.max(16);
        self
    }
}

/// Builds an avatar. An image is used when `src` is set; otherwise initials are shown.
pub fn avatar<R: Renderer>(r: &Shared<R>, p: AvatarProps) -> R::Node {
    if let Some(src) = p.src {
        el(
            r,
            "img",
            &[
                ("src", &src),
                ("alt", &p.name),
                ("width", &p.size.to_string()),
                ("height", &p.size.to_string()),
                ("class", "penoos-avatar"),
            ],
        )
    } else {
        let initials = p
            .name
            .split_whitespace()
            .take(2)
            .filter_map(|w| w.chars().next())
            .collect::<String>()
            .to_ascii_uppercase();
        let node = el(
            r,
            "span",
            &[
                ("role", "img"),
                ("aria-label", &p.name),
                ("class", "penoos-avatar"),
            ],
        );
        text_in(r, &node, &initials);
        node
    }
}

/// Dialog props.
pub struct DialogProps {
    pub id: String,
    pub title: String,
    pub open: Signal<bool>,
}
impl DialogProps {
    pub fn new(id: &str, title: &str, open: Signal<bool>) -> Self {
        Self {
            id: id.to_owned(),
            title: title.to_owned(),
            open,
        }
    }
}

/// Builds a modal dialog. The background remains in the tree and is hidden with `aria-hidden`.
pub fn dialog<R: Renderer>(r: &Shared<R>, p: DialogProps, body: &Slot<R>) -> R::Node {
    let root = el(
        r,
        "div",
        &[
            ("role", "dialog"),
            ("aria-modal", "true"),
            ("class", "penoos-dialog"),
        ],
    );
    set_attribute(r, &root, "aria-labelledby", &format!("{}-title", p.id));
    let title = el(r, "h2", &[("id", &format!("{}-title", p.id))]);
    text_in(r, &title, &p.title);
    append_child(r, &root, &title);
    if let Some(body) = body.render(r) {
        append_child(r, &root, &body)
    }
    let open = p.open;
    let r2 = Shared::clone(r);
    let root2 = root.clone();
    penoos_reactive::effect(move || {
        if open.get() {
            set_attribute(&r2, &root2, "aria-hidden", "false");
            set_class(&r2, &root2, "is-open", true)
        } else {
            set_attribute(&r2, &root2, "aria-hidden", "true");
            set_class(&r2, &root2, "is-open", false)
        }
    });
    root
}

/// Builds a side sheet.
pub fn sheet<R: Renderer>(
    r: &Shared<R>,
    open: Signal<bool>,
    title: &str,
    body: &Slot<R>,
) -> R::Node {
    let root = el(
        r,
        "aside",
        &[
            ("role", "dialog"),
            ("aria-modal", "true"),
            ("class", "penoos-sheet"),
        ],
    );
    let h = el(r, "h2", &[]);
    text_in(r, &h, title);
    append_child(r, &root, &h);
    if let Some(body) = body.render(r) {
        append_child(r, &root, &body)
    }
    bind_attr(r, &root, "aria-hidden", move || html_bool(!open.get()));
    root
}

/// Builds a tablist with labels and panels. `labels` and `panels` share indexes.
pub fn tabs<R: Renderer>(
    r: &Shared<R>,
    active: Model<usize>,
    labels: &[&str],
    panels: &[Slot<R>],
) -> R::Node {
    let root = el(r, "div", &[("class", "penoos-tabs")]);
    let list = el(r, "div", &[("role", "tablist")]);
    append_child(r, &root, &list);
    for (i, label) in labels.iter().enumerate() {
        let tab = el(r, "button", &[("role", "tab"), ("class", "penoos-tab")]);
        text_in(r, &tab, label);
        set_attribute(
            r,
            &tab,
            "aria-selected",
            if i == active.get() { "true" } else { "false" },
        );
        let v = active;
        add_listener(r, &tab, "click", Box::new(move || v.set(i)));
        append_child(r, &list, &tab);
    }
    for (i, panel) in panels.iter().enumerate() {
        if let Some(node) = panel.render(r) {
            let panel_el = el(
                r,
                "div",
                &[("role", "tabpanel"), ("class", "penoos-tab-panel")],
            );
            set_class(r, &panel_el, "is-hidden", i != active.get());
            append_child(r, &panel_el, &node);
            append_child(r, &root, &panel_el)
        }
    }
    root
}

/// Tooltip text attached to a trigger slot.
pub fn tooltip<R: Renderer>(r: &Shared<R>, text: &str, trigger: &Slot<R>) -> R::Node {
    let wrapper = el(r, "span", &[("class", "penoos-tooltip")]);
    if let Some(t) = trigger.render(r) {
        append_child(r, &wrapper, &t)
    }
    let tip = el(
        r,
        "span",
        &[("role", "tooltip"), ("class", "penoos-tooltip__text")],
    );
    text_in(r, &tip, text);
    append_child(r, &wrapper, &tip);
    wrapper
}

/// Popover body with open state.
pub fn popover<R: Renderer>(
    r: &Shared<R>,
    open: Signal<bool>,
    trigger: &Slot<R>,
    body: &Slot<R>,
) -> R::Node {
    let root = el(r, "div", &[("class", "penoos-popover")]);
    if let Some(t) = trigger.render(r) {
        append_child(r, &root, &t)
    }
    let panel = el(
        r,
        "div",
        &[("role", "dialog"), ("class", "penoos-popover__panel")],
    );
    if let Some(b) = body.render(r) {
        append_child(r, &panel, &b)
    }
    bind_attr(r, &panel, "hidden", move || html_bool(!open.get()));
    append_child(r, &root, &panel);
    root
}

/// Toast props.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastTone {
    Info,
    Success,
    Warning,
    Danger,
}

/// Builds a live-region toast.
pub fn toast<R: Renderer>(r: &Shared<R>, tone: ToastTone, text: &str) -> R::Node {
    let role = if matches!(tone, ToastTone::Danger | ToastTone::Warning) {
        "alert"
    } else {
        "status"
    };
    let class = match tone {
        ToastTone::Info => "penoos-toast--info",
        ToastTone::Success => "penoos-toast--success",
        ToastTone::Warning => "penoos-toast--warning",
        ToastTone::Danger => "penoos-toast--danger",
    };
    let node = el(
        r,
        "div",
        &[("role", role), ("class", &format!("penoos-toast {class}"))],
    );
    text_in(r, &node, text);
    node
}

/// Table props.
pub struct TableProps {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}
impl TableProps {
    pub fn new(headers: Vec<&str>, rows: Vec<Vec<&str>>) -> Self {
        Self {
            headers: headers.iter().map(|s| s.to_string()).collect(),
            rows: rows
                .into_iter()
                .map(|r| r.iter().map(|s| s.to_string()).collect())
                .collect(),
        }
    }
}

/// Builds a semantic table.
pub fn table<R: Renderer>(r: &Shared<R>, p: TableProps) -> R::Node {
    let node = el(r, "table", &[("class", "penoos-table")]);
    let thead = el(r, "thead", &[]);
    let tr = el(r, "tr", &[]);
    for h in p.headers {
        let th = el(r, "th", &[("scope", "col")]);
        text_in(r, &th, &h);
        append_child(r, &tr, &th)
    }
    append_child(r, &thead, &tr);
    append_child(r, &node, &thead);
    let tbody = el(r, "tbody", &[]);
    for row in p.rows {
        let tr = el(r, "tr", &[]);
        for cell in row {
            let td = el(r, "td", &[]);
            text_in(r, &td, &cell);
            append_child(r, &tr, &td)
        }
        append_child(r, &tbody, &tr)
    }
    append_child(r, &node, &tbody);
    node
}
