# Label

A label is the visible name of a form control. It is a `<label>` bound to the control with `for`, so clicking the text focuses the control and screen readers read the text as the control's name. Use it when a control needs a label but a text field, checkbox, or switch does not already provide one.

## When to use

- To name a control that the library does not wrap, such as a native `<select>` or a custom input.
- Do not use a label where a [text field](text-field.md), [checkbox](checkbox.md), or [switch](switch.md) is used. Those components render their own label.
- Do not use a placeholder in place of a label. A placeholder disappears when the user types.

## Example

```rust
use penoos_ui_components::label;

let name_label = label(r, "country", "Country");
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `for_id` | `&str` (argument to `label`) | required | The `id` of the control the label names. The label's `for` attribute is set to this value. |
| `text` | `&str` (argument to `label`) | required | The visible text. It is also the accessible name of the control. |

## Variants

None.

## Behavior

- **Keyboard:** not focusable. The control it names is reached by Tab as usual.
- **Pointer and touch:** a click or tap on the text focuses the named control.
- **Accessibility:** the text is the name of the control with the matching `id`. The label must match an `id` in the same document, or the control has no name.
- **Required:** `label_required(r, for_id, text)` adds an asterisk hidden from assistive technology and a visually hidden " required", so the name read is "Email required". Use it for controls that are not text fields.
- **Control id:** `control_id(base)` returns `"{base}-control"`. Use it for both the control's `id` and the label's `for_id`, so they cannot drift apart.

## Writing the text

- Name the control, not the action. "Country" is a good label, "Choose your country" is not.
- Keep it short enough to read at a glance on a small screen.
- Use the same words as the surrounding page, so the label matches its heading.
- Do not end the text with a colon or an asterisk. Show required state with the control's `required` attribute.
- Do not hide the label to save space. A placeholder is not a replacement.

## Ids

- Give the control an `id` that is unique on the page. A duplicate `id` breaks the link.
- Use the same `for_id` string that the control was built with, character for character.
- Ids are case-sensitive: `Email` and `email` are different controls.

## Related(text-field.md) draws its own label, so it does not need this component.
- [Checkbox](checkbox.md) and [switch](switch.md) also draw their own labels.

## Tests

- `a_label_names_the_control_it_is_for`
- `a_required_label_hides_the_asterisk_and_says_required_for_assistive_technology`
- `the_control_id_is_derived_from_the_base_id`

## Not yet

None for this component.
