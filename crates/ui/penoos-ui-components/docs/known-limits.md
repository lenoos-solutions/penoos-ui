# penoos-ui-components: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires. The limits come from the "Not yet"
and "Out of scope" sections of each page in [components](components/README.md).

| Priority | Meaning |
|----------|---------|
| P0 | A correctness, safety, or accessibility defect, such as a component that cannot be operated by keyboard or gives assistive technology wrong information. |
| P1 | A documented requirement of the component's purpose that is not blocking. |
| P2 | A later stage, or a convenience. |

## Open limits

| ID | Priority | Component | Limit | Next step |
|----|----------|-----------|-------|-----------|
| KL-UI-01 | P2 | [Accordion](components/accordion.md) | No controlled single section that takes a `Model<bool>`. Use collapsible instead. | Add a controlled single-section variant, or keep collapsible as the documented path. |
| KL-UI-02 | P2 | [Alert](components/alert.md) | No icon for each tone; the tone is carried by text and the stylesheet. | Add optional icons per tone. |
| KL-UI-03 | P2 | [Alert](components/alert.md) | No actions inside the alert. | Add an actions slot. |
| KL-UI-04 | P2 | [Carousel](components/carousel.md) | No visible slide count such as "2 / 3". Slides already carry it for screen readers. | Add an optional visible counter. |
| KL-UI-05 | P2 | [Collapsible](components/collapsible.md) | No animated open and close. | Add a transition on the panel height. |
| KL-UI-06 | P2 | [Context menu](components/context-menu.md) | No radio items or submenus in the menu. The shared menu items support them, but no test covers them. | Wire radio items and submenus, and add tests. |
| KL-UI-07 | P1 | [Dropdown menu](components/dropdown-menu.md) | The panel is not positioned against the viewport edges. | Add collision handling, or document the CSS rules that keep the panel visible. |
| KL-UI-08 | P2 | [Menubar](components/menubar.md) | A pointer open of the bar does not move focus into the menu. | Decide whether pointer opens should move focus, as the context menu does. |
| KL-UI-09 | P2 | [Menubar](components/menubar.md) | No submenus and no radio items. | Add them with the shared menu items. |
| KL-UI-10 | P2 | [Multi-select](components/multi-select.md) | The options are not filtered as the user types. Use combobox for that. | Add a type-to-filter input, or keep combobox as the documented path. |
| KL-UI-11 | P1 | [Navigation menu](components/navigation-menu.md) | The active page is not marked with `aria-current`. | Set `aria-current="page"` on the link for the active route. |
| KL-UI-12 | P1 | [Popover](components/popover.md) | A click that opens the panel does not move focus into it. Only ArrowDown moves focus to the first link. | Move focus into the panel on a click open, as well as on ArrowDown. |
| KL-UI-13 | P1 | [Popover](components/popover.md) | The panel is not placed against the trigger, and collision is not handled. | Add placement and collision handling, or document the CSS rules. |
| KL-UI-14 | P1 | [Radio group](components/radio-group.md) | In right-to-left layouts, Left and Right keep their logical meaning and do not swap. | Swap the horizontal arrows when the direction is RTL. |
| KL-UI-15 | P2 | [Radio group](components/radio-group.md) | The options are `role="radio"` buttons, not native `<input type="radio">` elements. | Keep the ARIA version for model control, or move to native inputs. |
| KL-UI-16 | P2 | [Select](components/select.md) | No multiple selection. Use MultiSelect instead. | Keep MultiSelect as the documented path. |
| KL-UI-17 | P2 | [Select](components/select.md) | No custom-styled dropdown panel; the native picker is used. | Keep the native picker, or add a custom panel. |
| KL-UI-18 | P2 | [Select](components/select.md) | No form validation messages. | Compose with the field component. |
| KL-UI-19 | P2 | [Separator](components/separator.md) | Separators in a menu cannot be skipped by the keyboard. | Build this with the menu component. |
| KL-UI-20 | P2 | [Text field](components/text-field.md) | No multi-line input. Use the textarea component. | Keep textarea as the documented path. |
| KL-UI-21 | P2 | [Text field](components/text-field.md) | No built-in validation rules. Validation stays with the caller, which sets `error`. | Decide whether built-in rules are in scope. |
| KL-UI-22 | P2 | [Tooltip](components/tooltip.md) | Placement sides (top, bottom, left, right) and collision handling are not built. Placement is left to CSS. | Add placement and collision handling, or document the CSS rules. |
| KL-UI-23 | P2 | [Tooltip](components/tooltip.md) | No touch-specific interaction, such as tap to toggle or long press to show. | Add tap-to-toggle and long-press handling. |
| KL-UI-24 | P0 | [Tooltip](components/tooltip.md) | The tooltip id is derived from its text. Two tooltips with the same text share an id, so `aria-describedby` can point to the wrong tooltip. | Use an explicit id prop, or make the id unique per instance. |

## Out of scope (decided)

These items are decided and not open work. They are kept here so the boundary stays visible.

| Component | Out of scope | Reason |
|-----------|--------------|--------|
| [Auto form](components/auto-form.md) | Running validation on submit. The caller validates and sets the `errors` signal. | By design. The form has no submit button. Use [Form](components/form.md) for a submit check. |
| [Chat bubble](components/chat-bubble.md) | Rich content such as attachments, reactions, or code blocks. | The host provides rich content through the `body` slot. |
| [Chips](components/chips.md) | Reordering chips by drag and drop. | Keyboard reorder with Alt and ArrowLeft or ArrowRight is provided instead. |
| [Combobox](components/combobox.md) | Multiple selection. | A combobox holds one value. Use [MultiSelect](components/multi-select.md). |
| [Context menu](components/context-menu.md) | Focusing the first item on a pointer open. | APG moves focus only for keyboard opens. |
| [Data table](components/data-table.md) | Filtering rows, column visibility, and row selection. | [Data grid](components/data-grid.md) covers them. |
| [Data table](components/data-table.md) | Pagination. | All rows are rendered. [Data grid](components/data-grid.md) pages large sets. |
| [Data table](components/data-table.md) | Multi-column sorting. | Only one column is sorted at a time. [Data grid](components/data-grid.md) sorts by several columns. |
| [Date picker](components/date-picker.md) | A custom calendar popup and keyboard navigation of a calendar grid. | The native date control provides the calendar and its keys. |
| [Date picker](components/date-picker.md) | Date-and-time and date-range pickers. | Use two date pickers for a range, or a separate component. |
| [Rich prompt](components/rich-prompt.md) | Attachments, mentions, and slash-command menus. | The host application provides them around the prompt. |
| [Slider](components/slider.md) | Custom pointer dragging. | The native range input already handles pointer and touch input. |

Last reviewed: 2026-12-02.
