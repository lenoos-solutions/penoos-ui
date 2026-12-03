# Button

A button runs an action when it is clicked, or when it is activated with Enter or Space. It is a real `<button>` element, so keyboard, focus, and assistive technology work without extra code. A button can be disabled, or marked as loading while an action runs.

## When to use

- For an action on the current view: save, submit, delete, open a dialog.
- Use a link instead when the control navigates to another page.
- Use `ButtonVariant::Destructive` only for actions that remove or overwrite data.
- Use `loading` while a request runs, so the user sees that work is in progress and cannot repeat it.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{button, ButtonKind, ButtonProps, ButtonSize, ButtonVariant};

let saving = Signal::new(false);
let save = button(
    r,
    ButtonProps::new("Save")
        .variant(ButtonVariant::Default)
        .size(ButtonSize::Lg)
        .kind(ButtonKind::Submit)
        .loading(saving)
        .on_click(move || saving.set(true)),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `label` | `&str` (in `ButtonProps::new`) | required | The visible text and the accessible name. |
| `variant` | `ButtonVariant` | `Default` | The look of the button. |
| `size` | `ButtonSize` | `Md` | The size. Every size keeps a target of at least 24 by 24 CSS pixels. |
| `kind` | `ButtonKind` | `Button` | The HTML `type`: `Button`, `Submit`, or `Reset`. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Sets `disabled`, so the button leaves the tab order. |
| `loading` | `Signal<bool>` | `false` | Reactive. Sets `aria-busy` and `aria-disabled`, shows a spinner, and ignores clicks. |
| `aria_label` | `&str` | none | Replaces the label as the accessible name. Use only when the label cannot say what the button does. |
| `on_click` | `impl FnMut()` | none | Runs on click, which keyboard Enter and Space also produce. |
| `loading_label` | `&str` (`ButtonProps::loading_label`) | `"Loading"` | The text announced when the button starts loading. Pass a translated string for other languages. |

## Variants

- `ButtonVariant::Default`: the main action.
- `ButtonVariant::Outline`: a secondary action with a border.
- `ButtonVariant::Ghost`: a low-emphasis action.
- `ButtonVariant::Destructive`: an action that destroys data.

`ButtonSize` has `Sm`, `Md` (default), and `Lg`.

## Behavior

- **Keyboard:** Tab reaches the button. Enter and Space click it. A disabled button is skipped by Tab.
- **Pointer:** a click runs `on_click` unless the button is disabled or loading.
- **Touch:** a tap produces a click, so the same rules apply.
- **Loading:** the button stays focusable and keeps its label. The spinner is hidden from assistive technology, and `aria-busy="true"` announces the busy state. Clicks are dropped while loading.
- **Accessibility:** the label is the accessible name unless `aria_label` is set. The `type` attribute is always present.
- **Icon-only:** `icon_button(r, props, &icon)` draws the icon slot in place of the label. The icon is `aria-hidden`. The label of `ButtonProps::new` is the accessible name, unless `aria_label` overrides it.
- **Loading announcement:** a visually hidden live region (`aria-live="polite"`) announces `loading_label` when loading starts. Its default is "Loading".

## Tests

Integration (`tests/components.rs`):

- `a_button_is_a_real_button_with_its_label_and_classes`
- `clicking_a_button_runs_its_handler`
- `a_disabled_button_leaves_the_tab_order_and_ignores_clicks`
- `a_loading_button_stays_focusable_announces_busy_and_ignores_clicks`
- `an_explicit_accessible_name_is_set_only_when_given`

Unit (`src/button.rs`):

- `icon_button_hides_the_icon_and_names_the_button_by_its_label`
- `loading_announcement_uses_the_localized_label_and_defaults_to_english`

- `a_split_button_runs_its_action_and_has_a_separate_menu_trigger`

## Not yet

None for this component.

## Split buttons

`split_button(r, label, on_click, menu_entries)` puts a primary button beside a "More options" menu, built with [dropdown menu](dropdown-menu.md). The primary button runs `on_click`, and the menu lists `menu_entries`. The menu's id is the label in lowercase with dashes, plus `-menu`, so two split buttons need different labels.
