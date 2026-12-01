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
| `files` | `Signal<Vec<DroppedFile>>` (`.files(..)`) | none | The accepted files. Each file is listed with its name and, when it has a `progress` signal, a `<progress>` bar. |
| `incoming` | `Signal<Vec<FileCandidate>>` (`.incoming(..)`) | none | The files that the platform layer offers, from a drop or the picker. Each set is validated once. |
| `max_bytes` | `u64` (`.max_bytes(..)`) | none | Rejects a file larger than this many bytes. |
| `allowed_types` | `&[&str]` (`.allowed_types(..)`) | any | Rejects a file that matches none of the types: a MIME type, a wildcard such as `image/*`, or an extension such as `.pdf`. |
| `on_reject` | `impl FnMut(&[Rejection])` | none | Runs with the rejections of each set that has any. Each `Rejection` has the file `name` and a readable `message`. |

`FileCandidate` has `name`, `size`, `mime`, and an optional `progress` signal. The host creates the candidates, and a candidate's progress signal is copied to its accepted file, so the host can update the bar.

## Variants

The component has one look. Style the active drop state with the `is-drag-over` class, and the disabled state with `aria-disabled="true"`.

## Behavior

- **Keyboard:** the area is focusable (`tabindex="0"`) unless disabled. Enter and Space run the activation handler. Other keys do nothing.
- **Pointer:** a click runs the activation handler. A disabled area ignores clicks.
- **Touch:** a tap is a click, so it behaves like a pointer click.
- **Drag and drop:** platform step. The platform layer handles the browser drop, reads `data-accept`, sets `drag_over`, and sets `incoming` with the files it received. The host also handles the browser's file picker, and calls the activation handler's picker itself.
- **Validation:** each candidate in `incoming` is checked against `max_bytes` and `allowed_types`. Accepted candidates are appended to `files`. Rejected ones are listed in the error list, one message each, and `on_reject` runs with them. A later set with no rejections clears the list.
- **File list:** each accepted file shows its name. A `<progress>` element with `max="1"` shows its progress signal, and is hidden for a file without one.
- **Accessibility:** `role="button"` with an `aria-label` that matches the visible label. Disabled state is announced with `aria-disabled`. The file and error lists sit inside the button. The error list is `role="alert"`, so a rejection is announced.
- **Classes:** `penoos-dropzone` on the root, `penoos-dropzone__label` on the text, `is-drag-over` while dragging.

## Tests

Unit (`src/dropzone.rs`):

- `is_a_labelled_button_that_carries_accepted_types`
- `click_and_enter_or_space_activate_but_other_keys_do_not`
- `disabled_state_leaves_the_tab_order_and_ignores_activation`
- `drag_over_state_toggles_its_class`
- `enter_and_space_prevent_the_default_action_only_when_enabled`
- `accepted_files_are_listed_with_a_progress_bar_that_follows_the_signal`
- `rejected_candidates_are_reported_and_listed_as_errors`
- `a_set_without_rejections_clears_the_error_list`
- `type_patterns_match_wildcards_mime_types_and_extensions`

## Not yet

- Handling the browser's file drop and file picker inside this crate. Both are platform steps, so the host does them and feeds `incoming`.
