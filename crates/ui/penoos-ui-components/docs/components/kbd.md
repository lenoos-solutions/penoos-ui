# Kbd

A keyboard shortcut shown in a semantic `<kbd>` element. The keys are passed as a list, so
modifiers and the key itself are written separately and joined with a plus sign.

## When to use

- A shortcut hint next to a menu item, button, or command, such as "Save" with `Ctrl+S`.
- Documentation or a help dialog that lists shortcuts.

Use plain text for a key that is only mentioned in prose.

## Example

```rust
use penoos_ui_components::kbd;

kbd(&renderer, &["Ctrl", "Shift", "K"]); // shows: Ctrl+Shift+K
kbd(&renderer, &["Esc"]);                // shows: Esc
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `keys` | `&[&str]` | required | The keys in order: modifiers first, then the key. Shown joined with `+`. |

The function takes no other props.

## Key names

Use the names users see on their keyboard, so the hint matches what they press:

| Key | Name to pass |
|-----|--------------|
| Control | `Ctrl` |
| Shift | `Shift` |
| Alt or Option | `Alt` |
| Command (macOS) | `Cmd` |
| Escape | `Esc` |
| Enter or Return | `Enter` |
| Arrow keys | `Up`, `Down`, `Left`, `Right` |

## Variants

None. The shortcut has one look, set by the `penoos-kbd` class.

## Behavior

**Display.** The keys are joined with `+` into one `<kbd>` element. A single key is shown alone.
Keys are shown as written, so pass the names users see, such as `Ctrl`, `Cmd`, or `Esc`.

**Keyboard, pointer, and touch.** The component is not interactive, so it has no keyboard or pointer
behavior. It is text in a `<kbd>` element.

**Accessibility.** `<kbd>` is the semantic element for keyboard input. Screen readers read the text
as written, for example "Ctrl plus Shift plus K" in most engines. The component adds no role or label.
Show the shortcut in the visible text of the control it belongs to, not only in the `<kbd>`.
**Key caps.** `kbd_keys(r, &keys)` draws one `<kbd>` per key for visual key caps. The wrapper has `role="img"` and an `aria-label` with the keys joined by " plus ", so the shortcut is read once.
**Platform names.** `platform_keys(&["Meta", "K"], mac)` maps `Meta` to `Command` on macOS and to `Ctrl` elsewhere. The caller passes the names, and other names are kept as given.

## Tests

Unit tests in `src/kbd.rs`:

- `joins_modifiers_and_key_with_a_plus_sign`
- `a_single_key_is_shown_alone`
- `key_caps_are_one_kbd_per_key_under_a_labelled_group`
- `meta_becomes_command_on_mac_and_ctrl_elsewhere`

## Not yet

None for this component.
