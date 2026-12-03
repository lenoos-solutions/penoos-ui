# Empty State

An empty state tells the user why a view has no content and what to do next. It shows a heading, a short description, and an optional action such as a button. It is announced to assistive technology when it appears.

## When to use

- A list, table, or search result has no items yet, or the filters match nothing.
- A feature has not been set up, and one step unlocks it.

Do not use it for errors. Use `alert` for a failure the user must notice.

## Example

```rust
use penoos_ui_components::{button, empty_state, ButtonProps, EmptyStateProps, HeadingLevel};
use penoos_ui_view::Slot;

let props = EmptyStateProps::new("No projects yet", "Create a project to start tracking work.")
    .heading_level(HeadingLevel::H2)
    .action(Slot::new(|r| {
        button(r, ButtonProps::new("New project").on_click(|| open_new_project()))
    }));
let node = empty_state(&renderer, props);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `title` | `&str` (in `new`) | required | The heading that names the empty view. |
| `description` | `&str` (in `new`) | required | Says why the view is empty and what to do next. |
| `heading_level` | `HeadingLevel` | `H2` | The heading tag, `H1` to `H6`, so the heading fits the page outline. |
| `action` | `Slot<R>` | none | Content rendered after the description, usually a button or link. |
| `live` | `Signal<bool>` (`EmptyStateProps::live`) | none | Each change of the signal re-announces the title and the description, for a view whose content changes while it stays on screen. |
| `icon` | `Slot<R>` (`EmptyStateProps::icon`) | none | A decorative icon rendered above the title. |

## Variants

The component has no visual variants. Choose the heading level to match the page outline, and pass an action only when the user can act.

| `HeadingLevel` | Element |
|----------------|---------|
| `H1` | `<h1>` |
| `H2` (default) | `<h2>` |
| `H3` to `H6` | `<h3>` to `<h6>` |

## Behavior

- **Keyboard:** the component has no focusable element of its own. The action slot receives focus like any other control.
- **Pointer and touch:** the component does not respond to input. The action slot does.
- **Accessibility:** the root has `role="status"`, so the title and description are announced when the empty state appears. The title is a real heading at the configured level.
- **Classes:** `penoos-empty-state` on the root, `penoos-empty-title` on the heading, `penoos-empty-description` on the paragraph.
- **Icon:** the icon slot is rendered above the title in a wrapper with `aria-hidden="true"`, so it adds no announcement.

- **Live announcements:** the wrapper is `role="status"`, so the message is read when it is inserted. With `live`, a visually hidden polite region is updated on each change of the signal, so the title and description are read again. The first run is the insertion, which is not announced twice. A repeated message gets a zero-width suffix that alternates, so a browser sees a change and reads it again.

## Tests

- `title_and_description_are_announced_in_a_status_region`
- `heading_level_is_configurable`
- `action_slot_renders_after_the_description`
- `icon_slot_renders_first_and_is_hidden_from_assistive_technology`
- `each_change_of_the_live_signal_repeats_the_announcement_but_insertion_does_not`

## Not yet

None for this component.
