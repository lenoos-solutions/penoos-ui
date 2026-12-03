# Command Palette

A command palette is a dialog with a search field and a filtered list of commands. The user types part of a command name and runs it with the keyboard. It suits an application with many commands that users find by name rather than by menu.

## When to use

- For an application with more commands than fit in its menus, where users search for an action.
- For a few well-known actions, use a [menubar](menubar.md) or a [dropdown menu](dropdown-menu.md), which are easier to scan.
- For choosing one value from a list of data, use a combobox or a select.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{command_palette, CommandItem, CommandPaletteProps};
use penoos_ui_view::Model;

let open = Model::new(Signal::new(false));
let saved = Signal::new(0usize);
let palette = command_palette(
    r,
    CommandPaletteProps::new(
        "commands",
        vec![
            CommandItem::new("Save").on_select(move || saved.set(1)),
            CommandItem::new("Save as").on_select(move || saved.set(2)),
            CommandItem::new("Open file").on_select(move || saved.set(3)),
        ],
    )
    .label("Commands")
    .placeholder("Search commands")
    .open(open),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (in `CommandPaletteProps::new`) | required | Prefixes the ids of the input, the list, and the options. |
| `items` | `Vec<CommandItem>` (in `CommandPaletteProps::new`) | required | The commands, in display order. |
| `label` | `&str` (`.label(..)`) | `Command palette` | The accessible name of the dialog. |
| `placeholder` | `&str` (`.placeholder(..)`) | `Type a command or search` | The hint of the search field. It is also the field's accessible name. |
| `open` | `Model<bool>` (`.open(..)`) | closed | Binds the visibility. Writing it shows or hides the palette. |

`CommandItem::new(label)` builds one command. Its `.on_select(handler)` runs when the command is chosen. `.disabled()` shows a command that cannot run, and `.group(name)` puts it under a heading.

## Variants

None.

## Behavior

- **Filtering:** each typed query keeps the commands whose label contains it, ignoring case. Other commands stay in the page, hidden. When nothing matches, a "No results" status appears.
- **Keyboard, from the search field:** ArrowDown and ArrowUp move through the visible commands and wrap. Disabled commands are skipped. Enter runs the active command and closes the palette. Escape closes the palette.
- **Disabled commands:** a disabled command is shown with `aria-disabled="true"`, but the arrows skip it, and a click or Enter cannot run it.
- **Groups:** a command with `group(name)` is preceded by a heading with that name. The heading is `role="presentation"`, so it reads as text and not as an option. Commands in a group should be adjacent. A heading is hidden while none of its commands match the query.
- **Focus:** when the palette opens, focus moves to the search field, so the user can type at once.
- **Reset:** when the palette closes, by any path, the query is cleared and the active command is reset. The next opening starts with every command.
- **Pointer:** a click on a visible command runs it and closes the palette.
- **Outside press:** `close_on_outside_press(pointer)` closes the palette when a press lands outside it, through the `Pointer` port (`penoos_ui_platform`). A press inside the palette does nothing special.
- **Shortcut:** `shortcut(keyboard)` opens the palette on Ctrl+K or Command+K, through the `Keyboard` port (`penoos_ui_platform`). The listener is removed when the palette's scope ends. The browser's own Ctrl+K action (for example, focusing the address bar in some browsers) is not suppressed, because the port cannot cancel default actions.
- **Touch:** a tap produces a click, so the same rules apply.
- **Accessibility:** the dialog is `role="dialog"` with `aria-modal="true"` and the given `label`. The search field is a `combobox` that controls the `listbox`, and `aria-activedescendant` names the active command. Commands are `role="option"` with `aria-selected`. The "No results" text is a `status` region. A hidden active command is not announced.

## Tests

Unit (`src/command-palette.rs`):

- `dialog_is_modal_and_named_and_hidden_when_closed`
- `input_is_a_combobox_controlling_the_listbox`
- `typing_hides_items_that_do_not_match`
- `no_match_shows_the_status_message`
- `arrows_move_over_visible_items_and_enter_runs_the_active_one`
- `escape_closes_the_palette`
- `clicking_an_option_runs_it_and_closes`
- `hidden_active_item_is_not_announced`
- `handled_keys_are_default_prevented_and_escape_is_not`
- `ctrl_or_command_k_opens_the_palette_and_other_keys_do_not`
- `a_press_outside_closes_the_palette_through_the_pointer_port`
- `disabled_items_are_skipped_by_the_arrows_and_never_run`
- `a_click_on_a_disabled_item_neither_runs_it_nor_closes_the_palette`
- `grouped_commands_sit_under_a_presentation_heading_that_hides_without_matches`
- `opening_moves_focus_to_the_search_input`
- `closing_clears_the_query_so_the_next_opening_starts_with_every_command`

## Not yet

None.
