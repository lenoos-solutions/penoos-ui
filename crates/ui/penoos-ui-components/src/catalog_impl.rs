//! P1 and P2 component implementations: catalog breadth over the same Renderer contract.
#![allow(dead_code, missing_docs)]

use penoos_view::{append_child, Renderer, Shared, Slot};

fn node<R: Renderer>(r: &Shared<R>, tag: &str, class: &str, text: &str) -> R::Node {
    let n = penoos_view::create_element(r, tag);
    penoos_view::set_attribute(r, &n, "class", class);
    penoos_view::append_child(r, &n, &penoos_view::create_text(r, text));
    n
}

pub fn accordion<R: Renderer>(r: &Shared<R>, title: &str, body: &Slot<R>) -> R::Node {
    let n = penoos_view::create_element(r, "details");
    penoos_view::set_attribute(r, &n, "class", "penoos-accordion");
    let s = penoos_view::create_element(r, "summary");
    penoos_view::append_child(r, &s, &penoos_view::create_text(r, title));
    penoos_view::append_child(r, &n, &s);
    if let Some(b) = body.render(r) {
        penoos_view::append_child(r, &n, &b)
    }
    n
}
pub fn collapsible<R: Renderer>(r: &Shared<R>, open: bool, title: &str, body: &Slot<R>) -> R::Node {
    let n = penoos_view::create_element(r, "details");
    if open {
        penoos_view::set_attribute(r, &n, "open", "")
    }
    let s = penoos_view::create_element(r, "summary");
    penoos_view::append_child(r, &s, &penoos_view::create_text(r, title));
    penoos_view::append_child(r, &n, &s);
    if let Some(b) = body.render(r) {
        penoos_view::append_child(r, &n, &b)
    }
    n
}
pub fn dropdown_menu<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "menu");
    for i in items {
        let item = node(r, "button", "penoos-menuitem", i);
        penoos_view::set_attribute(r, &item, "role", "menuitem");
        penoos_view::append_child(r, &n, &item)
    }
    n
}
pub fn context_menu<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    dropdown_menu(r, items)
}
pub fn menubar<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "menubar");
    for i in items {
        let x = node(r, "button", "penoos-menubar-item", i);
        penoos_view::set_attribute(r, &x, "role", "menuitem");
        penoos_view::append_child(r, &n, &x)
    }
    n
}
pub fn navigation_menu<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let nav = penoos_view::create_element(r, "nav");
    let ul = penoos_view::create_element(r, "ul");
    for i in items {
        let li = penoos_view::create_element(r, "li");
        penoos_view::append_child(r, &li, &node(r, "a", "penoos-link", i));
        penoos_view::append_child(r, &ul, &li)
    }
    penoos_view::append_child(r, &nav, &ul);
    nav
}
pub fn breadcrumb<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let nav = penoos_view::create_element(r, "nav");
    penoos_view::set_attribute(r, &nav, "aria-label", "Breadcrumb");
    let ol = penoos_view::create_element(r, "ol");
    for i in items {
        let li = penoos_view::create_element(r, "li");
        penoos_view::append_child(r, &li, &penoos_view::create_text(r, i));
        penoos_view::append_child(r, &ol, &li)
    }
    penoos_view::append_child(r, &nav, &ol);
    nav
}
pub fn pagination<R: Renderer>(r: &Shared<R>, page: usize, total: usize) -> R::Node {
    let nav = penoos_view::create_element(r, "nav");
    penoos_view::set_attribute(r, &nav, "aria-label", "Pagination");
    for i in 1..=total {
        let b = node(r, "button", "penoos-page", &i.to_string());
        penoos_view::set_attribute(
            r,
            &b,
            "aria-current",
            if i == page { "page" } else { "false" },
        );
        penoos_view::append_child(r, &nav, &b)
    }
    nav
}
pub fn command_palette<R: Renderer>(r: &Shared<R>, open: bool, items: &[&str]) -> R::Node {
    let d = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &d, "role", "dialog");
    penoos_view::set_attribute(r, &d, "aria-modal", "true");
    if !open {
        penoos_view::set_attribute(r, &d, "hidden", "")
    }
    let input = penoos_view::create_element(r, "input");
    penoos_view::set_attribute(r, &input, "role", "combobox");
    penoos_view::append_child(r, &d, &input);
    for i in items {
        penoos_view::append_child(r, &d, &node(r, "div", "penoos-command", i))
    }
    d
}
pub fn combobox<R: Renderer>(r: &Shared<R>, id: &str, options: &[&str]) -> R::Node {
    let input = penoos_view::create_element(r, "input");
    penoos_view::set_attribute(r, &input, "id", id);
    penoos_view::set_attribute(r, &input, "role", "combobox");
    penoos_view::set_attribute(r, &input, "aria-expanded", "false");
    let datalist = penoos_view::create_element(r, "datalist");
    for o in options {
        let opt = penoos_view::create_element(r, "option");
        penoos_view::set_attribute(r, &opt, "value", o);
        penoos_view::append_child(r, &datalist, &opt)
    }
    penoos_view::append_child(r, &input, &datalist);
    input
}
pub fn multi_select<R: Renderer>(r: &Shared<R>, id: &str, options: &[&str]) -> R::Node {
    let n = penoos_view::create_element(r, "select");
    penoos_view::set_attribute(r, &n, "id", id);
    penoos_view::set_attribute(r, &n, "multiple", "");
    for o in options {
        let x = penoos_view::create_element(r, "option");
        penoos_view::set_attribute(r, &x, "value", o);
        penoos_view::append_child(r, &x, &penoos_view::create_text(r, o));
        penoos_view::append_child(r, &n, &x)
    }
    n
}
pub fn date_picker<R: Renderer>(r: &Shared<R>, id: &str, value: &str) -> R::Node {
    let n = penoos_view::create_element(r, "input");
    penoos_view::set_attribute(r, &n, "id", id);
    penoos_view::set_attribute(r, &n, "type", "date");
    penoos_view::set_attribute(r, &n, "value", value);
    n
}
pub fn slider<R: Renderer>(r: &Shared<R>, id: &str, min: f64, max: f64, value: f64) -> R::Node {
    let n = penoos_view::create_element(r, "input");
    penoos_view::set_attribute(r, &n, "id", id);
    penoos_view::set_attribute(r, &n, "type", "range");
    penoos_view::set_attribute(r, &n, "min", &min.to_string());
    penoos_view::set_attribute(r, &n, "max", &max.to_string());
    penoos_view::set_attribute(r, &n, "value", &value.to_string());
    penoos_view::set_attribute(r, &n, "aria-valuemin", &min.to_string());
    penoos_view::set_attribute(r, &n, "aria-valuemax", &max.to_string());
    penoos_view::set_attribute(r, &n, "aria-valuenow", &value.to_string());
    n
}
pub fn stepper<R: Renderer>(r: &Shared<R>, steps: &[&str], active: usize) -> R::Node {
    let ol = penoos_view::create_element(r, "ol");
    penoos_view::set_attribute(r, &ol, "class", "penoos-stepper");
    for (i, s) in steps.iter().enumerate() {
        let li = node(
            r,
            "li",
            if i == active {
                "penoos-step is-active"
            } else {
                "penoos-step"
            },
            s,
        );
        penoos_view::set_attribute(
            r,
            &li,
            "aria-current",
            if i == active { "step" } else { "false" },
        );
        penoos_view::append_child(r, &ol, &li)
    }
    ol
}
pub fn carousel<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "region");
    penoos_view::set_attribute(r, &n, "aria-roledescription", "carousel");
    for i in items {
        penoos_view::append_child(r, &n, &node(r, "div", "penoos-carousel-item", i))
    }
    n
}
pub fn scroll_area<R: Renderer>(r: &Shared<R>, body: &Slot<R>) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "class", "penoos-scroll-area");
    if let Some(b) = body.render(r) {
        append_child(r, &n, &b)
    }
    n
}
pub fn bottom_navigation<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let n = penoos_view::create_element(r, "nav");
    penoos_view::set_attribute(r, &n, "aria-label", "Bottom navigation");
    for i in items {
        penoos_view::append_child(r, &n, &node(r, "button", "penoos-bottom-nav-item", i))
    }
    n
}
pub fn toolbar<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "toolbar");
    for i in items {
        penoos_view::append_child(r, &n, &node(r, "button", "penoos-tool", i))
    }
    n
}
pub fn toggle_group<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "group");
    for i in items {
        let b = node(r, "button", "penoos-toggle-item", i);
        penoos_view::set_attribute(r, &b, "aria-pressed", "false");
        penoos_view::append_child(r, &n, &b)
    }
    n
}
pub fn kbd<R: Renderer>(r: &Shared<R>, key: &str) -> R::Node {
    node(r, "kbd", "penoos-kbd", key)
}
pub fn chips<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    for i in items {
        penoos_view::append_child(r, &n, &node(r, "span", "penoos-chip", i))
    }
    n
}
pub fn empty_state<R: Renderer>(r: &Shared<R>, title: &str, description: &str) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "status");
    let h = node(r, "h2", "penoos-empty-title", title);
    let p = node(r, "p", "penoos-empty-description", description);
    penoos_view::append_child(r, &n, &h);
    penoos_view::append_child(r, &n, &p);
    n
}
pub fn data_table<R: Renderer>(r: &Shared<R>, headers: &[&str], rows: &[&[&str]]) -> R::Node {
    super::p0_impl::table(
        r,
        super::p0_impl::TableProps::new(
            headers.to_vec(),
            rows.iter().map(|r| r.to_vec()).collect(),
        ),
    )
}
pub fn dropzone<R: Renderer>(r: &Shared<R>, label: &str) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "group");
    penoos_view::set_attribute(r, &n, "aria-label", label);
    penoos_view::append_child(r, &n, &node(r, "span", "penoos-dropzone-label", label));
    n
}
pub fn chat_bubble<R: Renderer>(r: &Shared<R>, author: &str, text: &str) -> R::Node {
    let n = penoos_view::create_element(r, "article");
    penoos_view::set_attribute(r, &n, "aria-label", author);
    penoos_view::append_child(r, &n, &node(r, "strong", "penoos-chat-author", author));
    penoos_view::append_child(r, &n, &node(r, "p", "penoos-chat-text", text));
    n
}
pub fn rich_prompt<R: Renderer>(r: &Shared<R>, label: &str) -> R::Node {
    let n = penoos_view::create_element(r, "textarea");
    penoos_view::set_attribute(r, &n, "aria-label", label);
    penoos_view::set_attribute(r, &n, "class", "penoos-rich-prompt");
    n
}
pub fn marquee<R: Renderer>(r: &Shared<R>, text: &str) -> R::Node {
    node(r, "div", "penoos-marquee", text)
}
pub fn shimmer<R: Renderer>(r: &Shared<R>, width: &str, height: &str) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "class", "penoos-shimmer");
    penoos_view::set_style(r, &n, "width", width);
    penoos_view::set_style(r, &n, "height", height);
    n
}
pub fn image_blur<R: Renderer>(r: &Shared<R>, src: &str, alt: &str) -> R::Node {
    let n = penoos_view::create_element(r, "img");
    penoos_view::set_attribute(r, &n, "src", src);
    penoos_view::set_attribute(r, &n, "alt", alt);
    penoos_view::set_attribute(r, &n, "class", "penoos-image");
    n
}
pub fn phone_input<R: Renderer>(r: &Shared<R>, id: &str) -> R::Node {
    let n = penoos_view::create_element(r, "input");
    penoos_view::set_attribute(r, &n, "id", id);
    penoos_view::set_attribute(r, &n, "type", "tel");
    penoos_view::set_attribute(r, &n, "autocomplete", "tel");
    n
}
pub fn otp_input<R: Renderer>(r: &Shared<R>, length: usize) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "group");
    penoos_view::set_attribute(r, &n, "aria-label", "One-time password");
    for _ in 0..length {
        let x = penoos_view::create_element(r, "input");
        penoos_view::set_attribute(r, &x, "inputmode", "numeric");
        penoos_view::set_attribute(r, &x, "maxlength", "1");
        penoos_view::append_child(r, &n, &x)
    }
    n
}
