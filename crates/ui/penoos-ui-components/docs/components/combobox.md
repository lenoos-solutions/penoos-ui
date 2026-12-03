# Combobox

A text input with a filtered list of suggestions. Typing narrows the suggestions. The arrow keys highlight one, and Enter chooses it. The input keeps focus the whole time, and the highlight is exposed to assistive technology with `aria-activedescendant`.

## When to use

Use a combobox when the user can type part of a value and pick from many possible values, such as a country, a tag, or a user. For a short fixed list, use [Select](select.md). For a set of commands, use a command palette.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{combobox, ComboboxProps};
use penoos_ui_view::Model;

let language = Signal::new(String::new());

combobox(
    r,
    ComboboxProps::new("lang", "Language", Model::new(language))
        .placeholder("Type a language")
        .options(&["Rust", "Ruby", "Python", "TypeScript"]),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (constructor) | required | The input's id. The listbox and options derive their ids from it. |
| `label` | `&str` (constructor) | required | A visible label and the accessible name. |
| `value` | `Model<String>` (constructor) | required | The typed text and the chosen option. Typing writes it, and writing it updates the input. |
| `options` | `&[&str]` | empty | The suggestions, in display order. |
| `options_signal` | `Signal<Vec<String>>` (`ComboboxProps::options_signal`) | none | The list the host sets. It replaces `options`, and `suggest` writes into it. |
| `filter` | `Fn(&str, &str) -> bool` (`ComboboxProps::filter`) | case-insensitive substring | `filter(option, query)` decides whether an option is shown. Use it for fuzzy or prefix matching. |
| `suggest` | `Fn(&str) -> Option<Vec<String>>` (`ComboboxProps::suggest`) | none | Called on each input with the typed text. `Some` shows that list now. `None` means the list is loading, and the host sets it through `options_signal`. |
| `loading` | `Signal<bool>` (`ComboboxProps::loading`) | none | Set to true while `suggest` returns `None`, and read by a status text and `aria-busy` on the listbox. The host clears it when the list arrives. |
| `placeholder` | `&str` | none | Shown while the input is empty. It does not replace the label. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Disables the input and ignores keys and presses. |

## Variants

None. The combobox has one look. Styling comes from the `penoos-combobox`, `penoos-input`, `penoos-listbox`, and `penoos-option` classes.

## Behavior

- **Filtering:** suggestions that contain the typed text are shown, ignoring case, unless `filter` is set. Typing opens the list.
- **Asynchronous suggestions:** each input event calls `suggest`. A ready list is written into the options signal at once. A pending result leaves the old options in place, sets `loading`, and shows "Loading suggestions…" in a status line. The host writes the new list into `options_signal` and clears `loading`, and the options update in place.
- **Keyboard:** Arrow Down and Arrow Up open the list or move the highlight through the shown options, wrapping at both ends. Enter chooses the highlighted option and is default-prevented so it does not submit the form; with no highlight it does nothing. Escape closes an open list, keeps the text, and is default-prevented; a closed list leaves Escape alone.
- **Pointer:** pressing an option chooses it. The press does not move focus, so the input keeps focus.
- **Touch:** a tap chooses the option.
- **Leaving:** moving focus out of the input closes the list.
- **Disabled:** keys and presses are ignored.
- **Accessibility:** `role="combobox"` on the input with `aria-expanded`, `aria-controls`, `aria-autocomplete="list"`, and `aria-activedescendant`. The listbox is `hidden` while closed or when nothing matches, and each option is `role="option"`.

## Tests

In `src/combobox.rs`:

- `the_input_is_a_combobox_that_controls_its_listbox`
- `it_starts_closed_with_the_listbox_hidden`
- `typing_filters_the_options_and_opens_the_listbox`
- `a_query_with_no_match_keeps_the_listbox_collapsed`
- `arrow_down_opens_and_highlights_the_first_option_then_wraps`
- `arrow_up_from_the_first_option_wraps_to_the_last`
- `arrows_skip_options_that_the_filter_hides`
- `enter_chooses_the_highlighted_option_and_closes`
- `enter_without_a_highlight_leaves_the_text_alone`
- `escape_closes_the_listbox_and_keeps_the_text`
- `pressing_an_option_chooses_it`
- `leaving_the_input_closes_the_listbox`
- `the_model_drives_the_input_value_from_outside`
- `disabled_ignores_keys_and_presses`
- `step_wraps_and_starts_from_the_right_end`
- `a_custom_filter_replaces_the_substring_match`
- `ready_suggestions_show_at_once_and_pending_ones_show_loading_until_the_host_sets_them`

## Not yet

None for this component.

## Out of scope

- Multiple selection. The reason: a combobox holds one value. Use [MultiSelect](multi-select.md) for several values.
