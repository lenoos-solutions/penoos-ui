# Form

A form is a semantic `<form>` element that groups fields and actions. It gives assistive technology a form landmark and lets a `submit` button submit it. The form does not validate or send data itself. The caller owns the submit behavior, and the fields inside report their errors through their own `error` signals.

## When to use

- To group the fields and the submit button of one task, such as sign-in or a profile edit.
- Put a [button](button.md) with `ButtonKind::Submit` inside the form to submit it.
- Do not use a form to group fields that are unrelated. Use a [card](card.md) or a section.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{
    button, form, text_field, ButtonKind, ButtonProps, InputKind, TextFieldProps,
};
use penoos_ui_view::{append_child, create_element, Model, Slot};

let email = Signal::new(String::new());
let body = Slot::new(move |r| {
    let fields = create_element(r, "div");
    let input = text_field(
        r,
        TextFieldProps::new("email", "Email", Model::new(email)).kind(InputKind::Email),
    );
    let submit = button(r, ButtonProps::new("Sign in").kind(ButtonKind::Submit));
    append_child(r, &fields, &input);
    append_child(r, &fields, &submit);
    fields
});
let sign_in = form(r, &body);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `body` | `&Slot<R>` (argument to `form`) | none | The fields and actions. Rendered inside the form when the slot has content. |
| `on_submit` | `FnMut()` (`FormProps::on_submit`) | none | Runs on submit, when `validate` passes. Used with `form_with`. The browser's submit is prevented. |
| `validate` | `Fn() -> bool` (`FormProps::validate`) | none | Checked on submit before `on_submit`. `false` stops the submit. |
| `error_summary` | `Signal<Vec<String>>` (`FormProps::error_summary`) | none | The messages of the invalid fields, in a `role="alert"` list. The list is hidden while it is empty. |
| `pending` | `Signal<bool>` (`FormProps::pending`) | none | While true, the fields sit in a disabled `fieldset` and submits are ignored. |

## Variants

None.

## Behavior

- **Keyboard:** Enter in a text field submits the form when it has a submit button, as the browser does for any form. Tab moves through the fields in document order.
- **Pointer and touch:** a click or tap on a submit button submits the form.
- **Submission:** the form does not prevent its default submission and does not handle the event. The caller adds the handler or relies on the browser's default.
- **Accessibility:** the `<form>` element is a form landmark when it has an accessible name. The fields keep their own labels and error messages.

## Tests

Unit (`src/form.rs`):

- `the_form_wraps_its_body`
- `a_form_without_a_body_is_empty`
- `submit_runs_the_handler_only_when_validation_passes`
- `a_handled_submit_prevents_the_browser_default`
- `pending_disables_the_fields_and_ignores_submits`
- `the_error_summary_lists_every_message_and_is_hidden_while_empty`

## Not yet

None for this component.
