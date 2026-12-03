# Accordion

An accordion is a stack of sections. Each section has a summary that the user clicks to show or hide its content. Use one section on its own, or a group in which one or several sections are open at a time.

## When to use

- To hide secondary detail, such as the full terms or the help for each field of a form.
- To group a long list of questions and answers, where one answer at a time is enough.
- Do not use an accordion for steps that must be done in order. Use a [stepper](stepper.md).
- Do not use an accordion for a single hidden block. Use a [collapsible](collapsible.md), which the owner can control from outside.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{accordion, accordion_group, AccordionMode};
use penoos_ui_view::{create_text, Model, Slot};

// One section with its own state.
let details = accordion(r, "Shipping", &Slot::new(|r| create_text(r, "Ships in two days.")));

// A group where opening one section closes the others.
let open = Model::new(Signal::new(Vec::<usize>::new()));
let bodies = [
    Slot::new(|r| create_text(r, "Answer one.")),
    Slot::new(|r| create_text(r, "Answer two.")),
];
let faq = accordion_group(r, AccordionMode::Single, open, &["Question one", "Question two"], &bodies);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `title` | `&str` (argument to `accordion`) | required | The summary text. |
| `body` | `&Slot<R>` (argument to `accordion`) | empty | The content shown while the section is open. |
| `mode` | `AccordionMode` (argument to `accordion_group`) | `Single` | `Single` closes the other sections when one opens. `Multiple` lets each section open independently. |
| `open` | `Model<Vec<usize>>` (argument to `accordion_group`) | required | The indexes of the open sections, sorted. A write opens or closes the matching sections. |
| `titles` | `&[&str]` (argument to `accordion_group`) | required | One summary per section. |
| `bodies` | `&[Slot<R>]` (argument to `accordion_group`) | required | One body per title, in the same order. |
| `disabled` | `bool` (argument to `accordion_with_disabled`), `&[bool]` (argument to `accordion_group_with_disabled`) | `false` | A disabled section's summary is disabled and its click does nothing. |

## Variants

- `AccordionMode::Single`: at most one section is open. Opening a section closes the others.
- `AccordionMode::Multiple`: any number of sections is open. Each section toggles on its own.
- A single `accordion` is the same as a one-section group, with its own state.

## Behavior

- **Keyboard:** Enter or Space on a focused summary toggles its section. The summary is a native control, so it is in the tab order. In a group, ArrowDown and ArrowUp move focus to the next or previous summary and wrap at the ends, and Home and End move it to the first or last summary. Each handled key cancels its default action.
- **Pointer and touch:** a click on a summary toggles its section.
- **State:** the click cancels the browser's own toggle, so the group's model is the only source of the open state. A write to `open` updates the sections in the same frame.
- **Accessibility:** each section is a `details` element with a `summary`. The browser exposes the expanded state, and it hides the body while the section is closed.
- **Disabled:** a disabled section's summary has `disabled` and `aria-disabled="true"`, and a click does nothing. Arrow keys still reach it, as the APG pattern allows. A write to `open` still opens or closes it.
- **Animation:** the body sits in a `penoos-accordion__body` wrapper. Opening and closing animate with a CSS transition of the grid rows, from `0fr` to `1fr`, so the body slides open. Reduced motion turns the transition off. Browsers without the `::details-content` pseudo-element open and close at once, which keeps the page usable.

## Related

- [Collapsible](collapsible.md) is one section whose state is a `Model<bool>`.
- [Tabs](tabs.md) show one panel at a time, chosen from a row of labels.

## Tests

Unit (`src/accordion.rs`):

- `single_section_starts_closed_and_toggles_on_click`
- `summary_click_cancels_the_native_toggle`
- `single_mode_opening_a_section_closes_the_others`
- `single_mode_closing_the_open_section_leaves_none_open`
- `multiple_mode_keeps_sections_open_independently`
- `model_write_opens_the_matching_sections`
- `arrow_keys_move_focus_between_summaries_and_wrap`
- `home_and_end_move_focus_to_the_first_and_last_summary`
- `modified_and_unrelated_keys_leave_focus_alone`
- `disabled_section_ignores_clicks_and_exposes_disabled_state`
- `each_body_sits_in_the_element_the_stylesheet_animates`

Integration (`tests/catalog2.rs`):

- `accordion_and_breadcrumb_are_semantic`

## Not yet

- A controlled single section that takes a `Model<bool>`. Use [collapsible](collapsible.md) for that.
