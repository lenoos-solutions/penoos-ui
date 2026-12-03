# Components

Every Penoos UI component has one page here. Each page states what the component is for, shows an example, lists its props and variants, and describes its keyboard, pointer, and accessibility behavior. The pages follow the structure of the [Leptos UI catalogue](https://leptos.rust-ui.com/docs/components), adapted to Penoos UI's Rust API.

Each component lives in one source file under `src/`, named after the component (for example `src/button.rs`). The registry in [registry/index.json](../../../../../registry/index.json) lists the same components with their source checksums and dependencies.

## Foundations

| Component | Page | Source |
|-----------|------|--------|
| Button | [button.md](./button.md) | `src/button.rs` |
| Label | [label.md](./label.md) | `src/label.rs` |
| Text field | [text-field.md](./text-field.md) | `src/field.rs` |
| Form | [form.md](./form.md) | `src/form.rs` |
| Checkbox | [checkbox.md](./checkbox.md) | `src/toggle.rs` |
| Switch | [switch.md](./switch.md) | `src/toggle.rs` |

## Display

| Component | Page | Source |
|-----------|------|--------|
| Alert | [alert.md](./alert.md) | `src/alert.rs` |
| Avatar | [avatar.md](./avatar.md) | `src/avatar.rs` |
| Badge | [badge.md](./badge.md) | `src/badge.rs` |
| Card | [card.md](./card.md) | `src/card.rs` |
| Chat bubble | [chat-bubble.md](./chat-bubble.md) | `src/chat-bubble.rs` |
| Chips | [chips.md](./chips.md) | `src/chips.rs` |
| Empty state | [empty-state.md](./empty-state.md) | `src/empty-state.rs` |
| Image | [image.md](./image.md) | `src/image.rs` |
| Kbd | [kbd.md](./kbd.md) | `src/kbd.rs` |
| Marquee | [marquee.md](./marquee.md) | `src/marquee.rs` |
| Progress | [progress.md](./progress.md) | `src/progress.rs` |
| Separator | [separator.md](./separator.md) | `src/separator.rs` |
| Shimmer | [shimmer.md](./shimmer.md) | `src/shimmer.rs` |
| Skeleton | [skeleton.md](./skeleton.md) | `src/skeleton.rs` |
| Spinner | [spinner.md](./spinner.md) | `src/spinner.rs` |
| Table | [table.md](./table.md) | `src/table.rs` |
| Data table | [data-table.md](./data-table.md) | `src/data-table.rs` |
| Data grid | [data-grid.md](./data-grid.md) | `src/data-grid.rs` |
| Toast | [toast.md](./toast.md) | `src/toast.rs` |

## Inputs and selection

| Component | Page | Source |
|-----------|------|--------|
| AutoForm | [auto-form.md](./auto-form.md) | `src/auto-form.rs` |
| Combobox | [combobox.md](./combobox.md) | `src/combobox.rs` |
| Date picker | [date-picker.md](./date-picker.md) | `src/date-picker.rs` |
| Multi-select | [multi-select.md](./multi-select.md) | `src/multi-select.rs` |
| OTP input | [otp-input.md](./otp-input.md) | `src/otp-input.rs` |
| Phone input | [phone-input.md](./phone-input.md) | `src/phone-input.rs` |
| Radio group | [radio-group.md](./radio-group.md) | `src/radio-group.rs` |
| Rich prompt | [rich-prompt.md](./rich-prompt.md) | `src/rich-prompt.rs` |
| Select | [select.md](./select.md) | `src/select.rs` |
| Slider | [slider.md](./slider.md) | `src/slider.rs` |
| Textarea | [textarea.md](./textarea.md) | `src/textarea.rs` |
| Toggle group | [toggle-group.md](./toggle-group.md) | `src/toggle-group.rs` |
| Dropzone | [dropzone.md](./dropzone.md) | `src/dropzone.rs` |

## Navigation and menus

| Component | Page | Source |
|-----------|------|--------|
| Accordion | [accordion.md](./accordion.md) | `src/accordion.rs` |
| Bottom navigation | [bottom-navigation.md](./bottom-navigation.md) | `src/bottom-navigation.rs` |
| Breadcrumb | [breadcrumb.md](./breadcrumb.md) | `src/breadcrumb.rs` |
| Carousel | [carousel.md](./carousel.md) | `src/carousel.rs` |
| Collapsible | [collapsible.md](./collapsible.md) | `src/collapsible.rs` |
| Command palette | [command-palette.md](./command-palette.md) | `src/command-palette.rs` |
| Context menu | [context-menu.md](./context-menu.md) | `src/context-menu.rs` |
| Dropdown menu | [dropdown-menu.md](./dropdown-menu.md) | `src/dropdown-menu.rs` |
| Menubar | [menubar.md](./menubar.md) | `src/menubar.rs` |
| Navigation menu | [navigation-menu.md](./navigation-menu.md) | `src/navigation-menu.rs` |
| Pagination | [pagination.md](./pagination.md) | `src/pagination.rs` |
| Scroll area | [scroll-area.md](./scroll-area.md) | `src/scroll-area.rs` |
| Stepper | [stepper.md](./stepper.md) | `src/stepper.rs` |
| Tabs | [tabs.md](./tabs.md) | `src/tabs.rs` |
| Toolbar | [toolbar.md](./toolbar.md) | `src/toolbar.rs` |

## Overlays

| Component | Page | Source |
|-----------|------|--------|
| Dialog | [dialog.md](./dialog.md) | `src/dialog.rs` |
| Popover | [popover.md](./popover.md) | `src/popover.rs` |
| Sheet | [sheet.md](./sheet.md) | `src/sheet.rs` |
| Tooltip | [tooltip.md](./tooltip.md) | `src/tooltip.rs` |

## Conventions for every page

- **Title and description** first, then when to use the component.
- **Props** as a table with type, default, and meaning. Reactive props say so.
- **Behavior** lists keyboard, pointer, touch, and accessibility (ARIA role, name, and state).
- **Not yet** lists the features deliberately left out. Scope follows the YAGNI rule in [AGENTS.md](../../../../../AGENTS.md) §3.0.
- **Tests** names the tests that prove the behavior.
