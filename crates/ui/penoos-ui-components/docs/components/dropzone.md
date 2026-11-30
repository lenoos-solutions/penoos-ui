# Dropzone

A dropzone is a labelled area where the user drops files or activates to choose them from a file picker. The component draws the area, exposes the accepted types, and reports activation and drag state. The browser's file drop and file picker are handled by the platform layer.

## When to use

- A form needs file uploads, such as an avatar, attachments, or an import.
- The user can either drag files onto the area or pick them with the keyboard or a pointer.

Use a plain file input when no drag target is needed.

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::{dropzone, DropzoneProps};

let drag_over = Signal::new(false);
let uploading = Signal::new(false);

let node = dropzone(
    &renderer,
    DropzoneProps::new("Upload receipts")
        .accept("image/*,.pdf")
        .disabled(uploading)
        .drag_over(drag_over)
        .on_activate(|| open_file_picker()),
);
```

The platform layer reads `data-accept` on the root to filter the picker and dropped files, sets `drag_over` while a file hovers over the area, and calls the activation handler when the user chooses to browse.

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `label` | `&str` (in `new`) | required | The visible text and the accessible name. |
| `accept` | `&str` | any type | Accepted types, such as `image/*,.pdf`. Written to `data-accept`. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Sets `aria-disabled`, removes the element from the tab order, and ignores activation. |
| `drag_over` | `Signal<bool>` | `false` | Reactive. Toggles the `is-drag-over` class while a file is dragged over the area. |
| `on_activate` | `impl FnMut()` | none | Runs on click, Enter, or Space. The handler opens the file picker. |

## Variants

The component has one look. Style the active drop state with the `is-drag-over` class, and the disabled state with `aria-disabled="true"`.

## Behavior

- **Keyboard:** the area is focusable (`tabindex="0"`) unless disabled. Enter and Space run the activation handler. Other keys do nothing.
- **Pointer:** a click runs the activation handler. A disabled area ignores clicks.
- **Touch:** a tap is a click, so it behaves like a pointer click.
- **Drag and drop:** platform step. The platform layer handles the browser drop, reads `data-accept`, and sets `drag_over`.
- **Accessibility:** `role="button"` with an `aria-label` that matches the visible label. Disabled state is announced with `aria-disabled`.
- **Classes:** `penoos-dropzone` on the root, `penoos-dropzone__label` on the text, `is-drag-over` while dragging.

## Tests

- `is_a_labelled_button_that_carries_accepted_types`
- `click_and_enter_or_space_activate_but_other_keys_do_not`
- `disabled_state_leaves_the_tab_order_and_ignores_activation`
- `drag_over_state_toggles_its_class`

## Not yet

- Handling the browser's file drop and file picker inside this crate. Both are platform steps.
- Listing the selected files and their upload progress.
- Validating file size or type on the client. `accept` is a hint for the picker only.
