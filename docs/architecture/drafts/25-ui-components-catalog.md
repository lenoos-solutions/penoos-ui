# UI Components Catalog

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.3      |
| Status       | Draft      |
| Last updated | 2026-11-29 |

This catalog lists every component in the reference set, one entry each, with its name, title, description, behavior, variations, and a link to an SVG mockup. It is the detailed companion to [07-ui-components-and-styling.md](./07-ui-components-and-styling.md) §4 (priorities) and §8 (quality bar). Mockups are wireframes for layout and state, not pixel targets. Pixel values come from the tokens in [19](./19-theming-and-configuration.md).

## How to read this catalog

- **Reference set.** The 80 components listed in the [rust/ui component docs](https://rust-ui.com/docs/components), plus three Penoos components already drafted (canvas, screen share, text field). Version 0.2.0 adds 16 proposed components (marked *(proposed)*) drawn from the Quasar component, directive, and composable families. Their details are in [27](./27-ui-directives-and-composables.md) and [28](./28-rich-editor-and-onscreen-keyboard.md).
- **Name.** The rust/ui slug, which is also the mockup file name under `mockups/catalog/`.
- **Priority.** Taken from [07](./07-ui-components-and-styling.md) §4 (P0, P1, P2). Entries marked *(proposed)* are not in that list yet and need a decision.
- **Mockup.** A 480×320 SVG in [mockups/catalog/](./mockups/catalog/). Each mockup shows the default state and the main variation.

## Cross-cutting requirements

These apply to every entry. The entries do not repeat them.

- **Accessibility.** Follow the WAI-ARIA Authoring Practices pattern for the role. Keyboard operable, visible focus (`focus-visible`), correct names and states, WCAG 2.2 AA contrast ([07](./07-ui-components-and-styling.md) §5, [15](./15-quality-security-accessibility.md)).
- **Responsive and mobile.** Mobile-first layout. Touch targets are at least 44×44 CSS px on touch devices. Inputs use at least 16px text on mobile so the browser does not zoom.
- **RTL.** Logical CSS properties only (`inline-start`, `padding-inline`). Directional icons mirror. Numbers, phone numbers, and code stay LTR ([22](./22-providers-i18n-and-access.md) §5).
- **Intl.** Dates, numbers, and currency go through the Intl provider ([22](./22-providers-i18n-and-access.md) §4.4).
- **Motion.** Respects `prefers-reduced-motion`.
- **Themes.** Light and dark through tokens ([19](./19-theming-and-configuration.md)).
- **Forms.** Validation, help text, and per-field errors follow [07](./07-ui-components-and-styling.md) §9 and [04](./04-platform-and-web-apis.md) §3.8.
- **Icons.** SVG or font icons follow [07](./07-ui-components-and-styling.md) §10.

## Table of contents

### 1. Layout and navigation
- [Accordion](#accordion)
- [Aspect Ratio](#aspect-ratio)
- [Bottom Nav](#bottom-nav)
- [Breadcrumb](#breadcrumb)
- [Card Carousel](#card-carousel)
- [Carousel](#carousel)
- [Collapsible](#collapsible)
- [Infinite Scroll](#infinite-scroll)
- [Marquee](#marquee)
- [Menubar](#menubar)
- [Navigation Menu](#navigation-menu)
- [Pagination](#pagination)
- [Pull to Refresh](#pull-to-refresh)
- [Responsive](#responsive)
- [Scroll Area](#scroll-area)
- [Separator](#separator)
- [Stepper](#stepper)
- [Tabs](#tabs)
- [Toolbar](#toolbar)
- [Virtual Scroll](#virtual-scroll)

### 2. Overlays and menus
- [Alert Dialog](#alert-dialog)
- [Command](#command)
- [Context Menu](#context-menu)
- [Dialog](#dialog)
- [Drawer](#drawer)
- [Dropdown Menu](#dropdown-menu)
- [Hover Card](#hover-card)
- [Popover](#popover)
- [Popup Edit](#popup-edit)
- [Popup Proxy](#popup-proxy)
- [Sheet](#sheet)
- [Toast](#toast)
- [Tooltip](#tooltip)

### 3. Inputs and forms
- [AutoForm](#autoform)
- [Button](#button)
- [Button Action](#button-action)
- [Button Group](#button-group)
- [Checkbox](#checkbox)
- [Combobox](#combobox)
- [Date Picker](#date-picker)
- [Drag and Drop](#drag-and-drop)
- [Dropzone](#dropzone)
- [Field](#field)
- [Floating Action Button](#floating-action-button)
- [Form](#form)
- [Input](#input)
- [Input Group](#input-group)
- [Input OTP](#input-otp)
- [Input Phone](#input-phone)
- [Input Prompt](#input-prompt)
- [Knob](#knob)
- [Label](#label)
- [Multi Select](#multi-select)
- [Onscreen Keyboard](#onscreen-keyboard)
- [Pressable](#pressable)
- [Radio Button](#radio-button)
- [Radio Button Group](#radio-button-group)
- [Rating](#rating)
- [Rich Editor](#rich-editor)
- [Select](#select)
- [Slider](#slider)
- [Switch](#switch)
- [Textarea](#textarea)
- [Time Picker](#time-picker)
- [Toggle Group](#toggle-group)

### 4. Data display and content
- [Attachment](#attachment)
- [Avatar](#avatar)
- [Badge](#badge)
- [Bubble](#bubble)
- [Card](#card)
- [Chips](#chips)
- [Data Grid](#data-grid)
- [Data Table](#data-table)
- [Empty](#empty)
- [Image](#image)
- [Item](#item)
- [Kbd](#kbd)
- [List](#list)
- [Marker](#marker)
- [Mask](#mask)
- [Message](#message)
- [Slide Item](#slide-item)
- [Table](#table)
- [Timeline](#timeline)

### 5. Feedback and status
- [Alert](#alert)
- [Callout](#callout)
- [Progress](#progress)
- [Shimmer](#shimmer)
- [Skeleton](#skeleton)
- [Spinner](#spinner)
- [Status](#status)

### 6. Motion, direction, and theme
- [Animate](#animate)
- [Animate Group](#animate-group)
- [Direction Provider](#direction-provider)
- [Parallax](#parallax)
- [Theme Toggle](#theme-toggle)

### 7. Penoos additions
- [Canvas](#canvas)
- [Screen Share](#screen-share)
- [Text Field](#text-field)

---

## 1. Layout and navigation

### Accordion
- **Name:** `accordion` · **Priority:** P1
- **Description:** A stack of sections that expand and collapse to show their content.
- **Behavior:** Enter or Space toggles a section. Arrow keys move between headers, and Home and End jump to the first and last header. Each header is a button with `aria-expanded` and `aria-controls`. Supports single-open or multi-open mode.
- **Variations:** single open, multiple open, bordered, flush, icon at start or end.
- **Mockup:** [accordion.svg](./mockups/catalog/accordion.svg)

### Aspect Ratio
- **Name:** `aspect-ratio` · **Priority:** P2 *(proposed)*
- **Description:** Keeps a child (usually media) at a fixed width-to-height ratio.
- **Behavior:** Uses the CSS `aspect-ratio` property with no runtime measurement. The child fills the box and crops with `object-fit`.
- **Variations:** 16:9, 4:3, 1:1 presets, custom ratio, cover or contain.
- **Mockup:** [aspect-ratio.svg](./mockups/catalog/aspect-ratio.svg)

### Bottom Nav
- **Name:** `bottom-nav` · **Priority:** P1
- **Description:** A fixed bar of three to five destinations at the bottom of the screen on mobile.
- **Behavior:** The current destination has `aria-current`. The bar respects the safe-area inset. It hides at the desktop breakpoint. Labels are always visible.
- **Variations:** icon with label, icon only (with an accessible name), badge count, three, four, or five items.
- **Mockup:** [bottom-nav.svg](./mockups/catalog/bottom-nav.svg)

### Breadcrumb
- **Name:** `breadcrumb` · **Priority:** P1
- **Description:** Shows where the current page sits in the hierarchy.
- **Behavior:** A `nav` with `aria-label="Breadcrumb"`. The last item has `aria-current="page"`. On narrow screens the middle items collapse into a menu.
- **Variations:** custom separator, collapsed ellipsis, home icon.
- **Mockup:** [breadcrumb.svg](./mockups/catalog/breadcrumb.svg)

### Card Carousel
- **Name:** `card-carousel` · **Priority:** P2 *(proposed)*
- **Description:** A horizontal row of cards that snaps as the user scrolls.
- **Behavior:** Native scroll snap. Arrow buttons, swipe on touch, and arrow keys when the row has focus. Direction reverses under RTL.
- **Variations:** peek at the edge, one card visible, several cards per breakpoint.
- **Mockup:** [card-carousel.svg](./mockups/catalog/card-carousel.svg)

### Carousel
- **Name:** `carousel` · **Priority:** P1
- **Description:** A set of slides with previous and next controls and position indicators.
- **Behavior:** `role="region"` with `aria-roledescription="carousel"`. Each slide has an accessible name such as "1 of 5". Autoplay is optional and can be paused (WCAG 2.2.2). Arrow keys move between slides.
- **Variations:** loop, autoplay, vertical, dot indicators, several slides per view.
- **Mockup:** [carousel.svg](./mockups/catalog/carousel.svg)

### Collapsible
- **Name:** `collapsible` · **Priority:** P1
- **Description:** One region that the user shows or hides with a trigger.
- **Behavior:** The trigger has `aria-expanded`. Enter and Space toggle it. Hidden content uses the `hidden` attribute. Height animation respects reduced motion.
- **Variations:** open by default, controlled state, disabled.
- **Mockup:** [collapsible.svg](./mockups/catalog/collapsible.svg)

### Infinite Scroll
- **Name:** `infinite-scroll` · **Priority:** P2 *(proposed)*
- **Description:** Loads the next page of items when the user reaches the end of a list.
- **Behavior:** A sentinel near the end is watched with an intersection observer ([26](./26-web-platform-api-catalog.md)). Shows a loading status that is announced once. Errors show a retry control, not a silent stop. An end-of-data message is shown at the end. Scroll position is kept when the user returns.
- **Variations:** window scroll, container scroll, with retry, with virtual rows (see Virtual Scroll).
- **Mockup:** [infinite-scroll.svg](./mockups/catalog/infinite-scroll.svg)

### Marquee
- **Name:** `marquee` · **Priority:** P2
- **Description:** Content that scrolls continuously across the screen.
- **Behavior:** Pauses on hover and focus. Stops when reduced motion is set. Duplicated copies are hidden from assistive technology.
- **Variations:** direction, speed, reverse, pause on hover.
- **Mockup:** [marquee.svg](./mockups/catalog/marquee.svg)

### Menubar
- **Name:** `menubar` · **Priority:** P1
- **Description:** A horizontal bar of menus such as File and Edit.
- **Behavior:** Roles `menubar`, `menu`, and `menuitem`. Roving tabindex. Left and Right move between menus, Down opens the current menu, and Escape closes it.
- **Variations:** checkbox items, radio items, shortcut hints, submenus.
- **Mockup:** [menubar.svg](./mockups/catalog/menubar.svg)

### Navigation Menu
- **Name:** `navigation-menu` · **Priority:** P1
- **Description:** Site navigation with optional mega-menu panels.
- **Behavior:** Sits inside a `nav` landmark. Hover or focus opens a panel after a short delay. Arrow keys move between items. Escape closes the panel and returns focus to its trigger.
- **Variations:** plain links, panel with a grid of links, collapsed list on mobile.
- **Mockup:** [navigation-menu.svg](./mockups/catalog/navigation-menu.svg)

### Pagination
- **Name:** `pagination` · **Priority:** P1
- **Description:** Page controls for a long list.
- **Behavior:** A `nav` with an `aria-label`. The current page has `aria-current="page"`. Gaps are shown as an ellipsis. Previous and next are disabled at the ends.
- **Variations:** compact, full, with page size select, icon-only controls, with an infinite scroll alternative (see Infinite Scroll).
- **Mockup:** [pagination.svg](./mockups/catalog/pagination.svg)

### Pull to Refresh
- **Name:** `pull-to-refresh` · **Priority:** P2 *(proposed)*
- **Description:** Reloads a list when the user pulls down from the top.
- **Behavior:** Works with a touch pull and with a visible refresh control for keyboard and pointer users. The pull is detected with the touch pan directive ([27](./27-ui-directives-and-composables.md)), and only an intentional pull from the top starts a refresh. Start and result are announced. The indicator stops moving with reduced motion.
- **Variations:** inline indicator, overlay indicator, custom spinner.
- **Mockup:** [pull-to-refresh.svg](./mockups/catalog/pull-to-refresh.svg)

### Responsive
- **Name:** `responsive` · **Priority:** P0 *(proposed)*
- **Description:** Changes layout and behavior by viewport size and by container size.
- **Behavior:** Breakpoints come from the tokens in [19](./19-theming-and-configuration.md). Uses media queries and a resize observer ([26](./26-web-platform-api-catalog.md)), with container queries where the platform supports them. Panels collapse rather than disappear, and each collapsed panel has a way back. The current breakpoint is available to components through a composable ([27](./27-ui-directives-and-composables.md)).
- **Variations:** layout switch, collapsed navigation, overflow to menu, container-based layout.
- **Mockup:** [responsive.svg](./mockups/catalog/responsive.svg)

### Scroll Area
- **Name:** `scroll-area` · **Priority:** P1
- **Description:** A region with a styled scrollbar.
- **Behavior:** Keeps native scrolling and keyboard scrolling. The scrollbar shows on hover or focus. The thumb position mirrors under RTL.
- **Variations:** vertical, horizontal, both axes, auto-hide, container for virtual lists (see Virtual Scroll).
- **Mockup:** [scroll-area.svg](./mockups/catalog/scroll-area.svg)

### Separator
- **Name:** `separator` · **Priority:** P0
- **Description:** A visual divider, horizontal or vertical.
- **Behavior:** Has `role="separator"` when it carries meaning. A `decorative` prop hides it from assistive technology. Uses a border token.
- **Variations:** horizontal, vertical, with a label.
- **Mockup:** [separator.svg](./mockups/catalog/separator.svg)

### Stepper
- **Name:** `stepper` · **Priority:** P1
- **Description:** A progress indicator for a multi-step flow.
- **Behavior:** Each step shows its state (complete, current, upcoming, or error). The current step has `aria-current="step"`. Steps are clickable only when the flow allows it. Switches to vertical on mobile.
- **Variations:** horizontal, vertical, with descriptions, linear or free navigation.
- **Mockup:** [stepper.svg](./mockups/catalog/stepper.svg)

### Tabs
- **Name:** `tabs` · **Priority:** P0
- **Description:** Switches between panels that share one context.
- **Behavior:** Roles `tablist`, `tab`, and `tabpanel`. Arrow keys move focus, Home and End jump to the ends. Activation is automatic or manual. Roving tabindex.
- **Variations:** line, pill, vertical, scrollable on narrow screens, with icons, with badge.
- **Mockup:** [tabs.svg](./mockups/catalog/tabs.svg)

### Toolbar
- **Name:** `toolbar` · **Priority:** P1
- **Description:** A group of related controls that share one tab stop.
- **Behavior:** Role `toolbar`. Roving tabindex across all controls. Separators divide groups. Wraps or scrolls on mobile.
- **Variations:** icon only, labelled, toggle groups inside, vertical.
- **Mockup:** [toolbar.svg](./mockups/catalog/toolbar.svg)

### Virtual Scroll
- **Name:** `virtual-scroll` · **Priority:** P1 *(proposed)*
- **Description:** Renders only the rows that are visible in a long list.
- **Behavior:** Spacers keep the scroll height correct. Row height is fixed or measured. Keyboard focus stays on a rendered row and is restored when that row scrolls back into view. Each row exposes its set size and position to assistive technology. Frame timing is checked against the performance budget ([18](./18-rendering-and-displays.md)).
- **Variations:** fixed height, measured height, grid, with infinite loading.
- **Mockup:** [virtual-scroll.svg](./mockups/catalog/virtual-scroll.svg)

## 2. Overlays and menus

### Alert Dialog
- **Name:** `alert-dialog` · **Priority:** P1 *(proposed)*
- **Description:** A modal that asks the user to confirm an important or destructive action.
- **Behavior:** Role `alertdialog` with `aria-modal`. Initial focus goes to the least destructive action. Escape cancels. Outside click does not dismiss. The page behind is inert.
- **Variations:** confirm, destructive, confirm by typing a value.
- **Mockup:** [alert-dialog.svg](./mockups/catalog/alert-dialog.svg)

### Command
- **Name:** `command` · **Priority:** P1
- **Description:** A searchable list of actions, usually opened with a shortcut such as Ctrl or Cmd+K.
- **Behavior:** Combobox pattern with a listbox. Typing filters the list. Arrow keys and Enter choose an item. Groups have headings. Escape closes.
- **Variations:** dialog, inline, grouped items, shortcut hints, recent items.
- **Mockup:** [command.svg](./mockups/catalog/command.svg)

### Context Menu
- **Name:** `context-menu` · **Priority:** P1
- **Description:** A menu opened by right-click, the Menu key, or a long press.
- **Behavior:** Opens at the pointer. Shift+F10 and the Menu key also open it. Roles `menu` and `menuitem`. Escape returns focus to the trigger area.
- **Variations:** checkbox items, radio items, submenus, shortcut hints.
- **Mockup:** [context-menu.svg](./mockups/catalog/context-menu.svg)

### Dialog
- **Name:** `dialog` · **Priority:** P0
- **Description:** A modal window on top of the page.
- **Behavior:** Role `dialog` with `aria-modal`. Focus is trapped inside and moves to the first control on open. Escape closes. Focus returns to the trigger. Background scroll is locked.
- **Variations:** small, large, full screen on mobile, scrollable body, footer actions.
- **Mockup:** [dialog.svg](./mockups/catalog/dialog.svg)

### Drawer
- **Name:** `drawer` · **Priority:** P1
- **Description:** A panel that slides up or in from an edge. On mobile it works as a bottom sheet.
- **Behavior:** Drag handle. Swipe down to dismiss past a threshold. Optional snap points. Same focus rules as Dialog.
- **Variations:** bottom, top, start, end, snap points.
- **Mockup:** [drawer.svg](./mockups/catalog/drawer.svg)

### Dropdown Menu
- **Name:** `dropdown-menu` · **Priority:** P1
- **Description:** A menu opened by a button.
- **Behavior:** Enter, Space, or Down opens it. Arrow keys move, typeahead selects. Escape closes. Roles `menu` and `menuitem`. Positioned, and flips at viewport edges.
- **Variations:** checkbox items, radio items, submenus, shortcut hints, icon items, destructive item.
- **Mockup:** [dropdown-menu.svg](./mockups/catalog/dropdown-menu.svg)

### Hover Card
- **Name:** `hover-card` · **Priority:** P2 *(proposed)*
- **Description:** A preview card that opens when the user hovers or focuses a trigger.
- **Behavior:** Opens after a delay. Also opens on keyboard focus. Escape closes. The content is reachable, so the pointer can move onto it. Must not hold information that only hover can reveal.
- **Variations:** positions, with avatar and text, custom delays.
- **Mockup:** [hover-card.svg](./mockups/catalog/hover-card.svg)

### Popover
- **Name:** `popover` · **Priority:** P0
- **Description:** A floating, non-modal panel anchored to a trigger.
- **Behavior:** Escape closes. When the panel holds interactive content, focus moves into it. Outside click closes it. Flips to stay in view.
- **Variations:** with arrow, placements, modal or non-modal, form inside.
- **Mockup:** [popover.svg](./mockups/catalog/popover.svg)

### Popup Edit
- **Name:** `popup-edit` · **Priority:** P2 *(proposed)*
- **Description:** Edits a value in a popup anchored to the value, instead of editing in place.
- **Behavior:** Focus moves into the popup and returns to the trigger when it closes. Save runs validation first, and errors appear next to the input. Escape cancels. Saving with the keyboard uses Enter, unless the field is multi-line.
- **Variations:** text, number, select, multi-line.
- **Mockup:** [popup-edit.svg](./mockups/catalog/popup-edit.svg)

### Popup Proxy
- **Name:** `popup-proxy` · **Priority:** P2 *(proposed)*
- **Description:** Shows the same content as a popup on wide screens and as a bottom sheet on narrow screens.
- **Behavior:** One content tree is used in both modes. The mode comes from the breakpoint in Responsive. The sheet has a drag handle and a close button. Focus trapping and Escape apply in both modes.
- **Variations:** popup, bottom sheet, full-screen dialog.
- **Mockup:** [popup-proxy.svg](./mockups/catalog/popup-proxy.svg)

### Sheet
- **Name:** `sheet` · **Priority:** P0
- **Description:** A side panel that slides in from an edge.
- **Behavior:** Same focus and modal rules as Dialog. The start and end edges follow the document direction under RTL. Escape closes.
- **Variations:** left, right, top, bottom, sizes.
- **Mockup:** [sheet.svg](./mockups/catalog/sheet.svg)

### Toast
- **Name:** `toast` · **Priority:** P0
- **Description:** A short message that does not block the user, shown in a stack.
- **Behavior:** `role="status"` for normal messages and `role="alert"` for errors. Auto-dismisses; pauses on hover and focus. Optional action button. Swipe to dismiss on touch. Maximum visible count.
- **Variations:** success, error, info, with action, placements.
- **Mockup:** [toast.svg](./mockups/catalog/toast.svg)

### Tooltip
- **Name:** `tooltip` · **Priority:** P0
- **Description:** A short text label shown on hover or focus.
- **Behavior:** Shows on hover and focus after a delay. Linked with `aria-describedby`. Escape dismisses. The pointer can move onto it without it closing. Not for essential content.
- **Variations:** sides, delays, with keyboard shortcut.
- **Mockup:** [tooltip.svg](./mockups/catalog/tooltip.svg)

## 3. Inputs and forms

### AutoForm
- **Name:** `auto-form` · **Priority:** P1 *(proposed)*
- **Description:** Builds a form from a typed schema. Each field gets a control, a label, help text, validation, and error text.
- **Behavior:** Control type comes from the schema type. Required comes from the schema. Server errors map to fields by path, for example `products[3].name` ([07](./07-ui-components-and-styling.md) §9). Submit is blocked while a configured async validation is pending.
- **Variations:** single column, two columns at a wide breakpoint, sections, per-field custom control, read-only.
- **Mockup:** [auto-form.svg](./mockups/catalog/auto-form.svg)

### Button
- **Name:** `button` · **Priority:** P0
- **Description:** Starts an action.
- **Behavior:** Native `button`. Disabled and loading states; loading sets `aria-busy` and locks input. Visible focus ring. Touch target at least 44×44 px on mobile.
- **Variations:** default, secondary, outline, ghost, destructive, link; sizes sm, md, lg, icon; full width.
- **Mockup:** [button.svg](./mockups/catalog/button.svg)

### Button Action
- **Name:** `button-action` · **Priority:** P1 *(proposed)*
- **Description:** A button that runs an async action and shows its pending, success, and error states.
- **Behavior:** Disabled while pending. Result is announced through a status live region. Error state offers retry.
- **Variations:** inline confirm, progress indicator, icon that changes state.
- **Mockup:** [button-action.svg](./mockups/catalog/button-action.svg)

### Button Group
- **Name:** `button-group` · **Priority:** P1
- **Description:** Buttons joined into one control with shared borders.
- **Behavior:** Role `group` with an `aria-label`. Order reverses under RTL. Stacks vertically on narrow screens.
- **Variations:** horizontal, vertical, attached, with icons.
- **Mockup:** [button-group.svg](./mockups/catalog/button-group.svg)

### Checkbox
- **Name:** `checkbox` · **Priority:** P0
- **Description:** A yes or no choice, with an indeterminate state for groups.
- **Behavior:** Native `input type="checkbox"`. Space toggles. Indeterminate is set through the DOM property. The label is part of the click target. Help text and errors linked with `aria-describedby`.
- **Variations:** default, indeterminate, with description, group.
- **Mockup:** [checkbox.svg](./mockups/catalog/checkbox.svg)

### Combobox
- **Name:** `combobox` · **Priority:** P1
- **Description:** A text input with a filtered list of options.
- **Behavior:** ARIA 1.2 combobox pattern. Arrow keys move through options and Enter selects. Typing filters. Async option loading shows a loading state. Custom empty text.
- **Variations:** single, creatable, async search, grouped options.
- **Mockup:** [combobox.svg](./mockups/catalog/combobox.svg)

### Date Picker
- **Name:** `date-picker` · **Priority:** P1
- **Description:** Chooses a date, or a date range, from a calendar.
- **Behavior:** The field shows the date through the Intl provider ([22](./22-providers-i18n-and-access.md) §4.4). The calendar grid uses arrow keys. PageUp and PageDown change month. Week start comes from the locale. Arrows mirror under RTL. Mobile can use the native date input.
- **Variations:** single, range, with time, min and max dates, Gregorian and Persian (Solar Hijri) calendars, and other calendar systems (see [22](./22-providers-i18n-and-access.md) §4 and the calendar notes in [07](./07-ui-components-and-styling.md) §12). The Persian variant is described here but not drawn in the mockup. Its formatter is a bundled calendar plug-in in 1.0 (OQ-I18N-02, Accepted).
- **Mockup:** [date-picker.svg](./mockups/catalog/date-picker.svg)

### Drag and Drop
- **Name:** `drag-and-drop` · **Priority:** P2
- **Description:** Reorders items by dragging them.
- **Behavior:** Pointer and touch drag. Keyboard alternative: Space picks up, arrows move, Space drops, Escape cancels. Each step is announced. Mirrors under RTL. No action depends on drag alone.
- **Variations:** vertical list, grid, between lists, drag handle only.
- **Mockup:** [drag-and-drop.svg](./mockups/catalog/drag-and-drop.svg)

### Dropzone
- **Name:** `dropzone` · **Priority:** P2
- **Description:** An area that accepts dropped files or files chosen from a picker.
- **Behavior:** Highlights while a file is dragged over. Checks type and size per file. Keyboard opens the picker. Rejected files are listed with a reason for each. Mobile uses the picker.
- **Variations:** single file, multiple files, images only, thumbnail previews.
- **Mockup:** [dropzone.svg](./mockups/catalog/dropzone.svg)

### Field
- **Name:** `field` · **Priority:** P0
- **Description:** Wraps a control with its label, description, help text, and error message.
- **Behavior:** Links label, help text, and errors to the control with `aria-describedby`. Sets `aria-invalid` and `aria-required`. Shows the errors for the field path, from a server or from local validation ([07](./07-ui-components-and-styling.md) §9).
- **Variations:** vertical and horizontal layout, help tooltip, optional marker.
- **Mockup:** [field.svg](./mockups/catalog/field.svg)

### Floating Action Button
- **Name:** `floating-action-button` · **Priority:** P1 *(proposed)*
- **Description:** A prominent action that floats above the content.
- **Behavior:** Placed at the bottom end, clear of the safe area and of other fixed bars. Has an accessible name even when only an icon is shown. In speed dial, items are announced in order and Escape closes them.
- **Variations:** round, extended with label, speed dial, mini.
- **Mockup:** [fab.svg](./mockups/catalog/fab.svg)

### Form
- **Name:** `form` · **Priority:** P0
- **Description:** Owns field state, validation, and submit for a group of fields.
- **Behavior:** Validates on blur or on submit, configurable. On submit, focuses the first invalid field. Shows server errors by path. Blocks double submit.
- **Variations:** sync validation, async validation, server errors, layout presets.
- **Mockup:** [form.svg](./mockups/catalog/form.svg)

### Input
- **Name:** `input` · **Priority:** P0
- **Description:** A single-line text field.
- **Behavior:** Native `input`, with its label supplied by Field. Sets `type`, `autocomplete`, and `inputmode` for the mobile keyboard. Text is at least 16px on mobile.
- **Variations:** text, email, password with show and hide, number, search, clear button, sizes.
- **Mockup:** [input.svg](./mockups/catalog/input.svg)

### Input Group
- **Name:** `input-group` · **Priority:** P1
- **Description:** An input with prefix or suffix addons, such as text, an icon, or a button.
- **Behavior:** Addons share the input frame. Addon text is included in the accessible name. Sides swap under RTL.
- **Variations:** prefix text, suffix button, icon addon, addons on both sides.
- **Mockup:** [input-group.svg](./mockups/catalog/input-group.svg)

### Input OTP
- **Name:** `input-otp` · **Priority:** P2
- **Description:** A one-time code entered into separate slots.
- **Behavior:** Focus moves forward on input and back on Backspace. Pasting fills all slots. Uses `autocomplete="one-time-code"`. Each slot announces its position.
- **Variations:** 4, 6, or 8 slots; grouped with a separator.
- **Mockup:** [input-otp.svg](./mockups/catalog/input-otp.svg)

### Input Phone
- **Name:** `input-phone` · **Priority:** P2
- **Description:** A phone number input with a country picker.
- **Behavior:** Country picker is searchable. Number formatting follows the locale. Uses `type="tel"`. Validation errors are shown per field.
- **Variations:** with country flag, without country picker, read-only.
- **Mockup:** [input-phone.svg](./mockups/catalog/input-phone.svg)

### Input Prompt
- **Name:** `input-prompt` · **Priority:** P2
- **Description:** A multi-line, chat-style input with attachments and a send button.
- **Behavior:** Enter sends and Shift+Enter adds a line (configurable). Grows to a maximum height. Attachments use the Dropzone rules. Send is disabled while empty or pending.
- **Variations:** with attachments, with a tools bar, with a voice button.
- **Mockup:** [input-prompt.svg](./mockups/catalog/input-prompt.svg)

### Knob
- **Name:** `knob` · **Priority:** P2 *(proposed)*
- **Description:** A rotary control for a value in a range.
- **Behavior:** Drag, mouse wheel, and arrow keys change the value. Uses `role="slider"` with `aria-valuemin`, `aria-valuemax`, and `aria-valuenow`. Touch uses a circular or vertical drag. The value is shown and announced.
- **Variations:** continuous, stepped, with label, with arc.
- **Mockup:** [knob.svg](./mockups/catalog/knob.svg)

### Label
- **Name:** `label` · **Priority:** P0
- **Description:** The accessible name for a control.
- **Behavior:** `for` points at the control. Clicking the label focuses the control. The required marker is text, not color alone.
- **Variations:** required, optional hint, with help icon.
- **Mockup:** [label.svg](./mockups/catalog/label.svg)

### Multi Select
- **Name:** `multi-select` · **Priority:** P1
- **Description:** Chooses several options from a list.
- **Behavior:** Listbox with checkboxes. Selected items appear as chips. Backspace removes the last chip. Space and Enter toggle an option. Optional select-all.
- **Variations:** searchable, grouped, maximum selections, chips or count display.
- **Mockup:** [multi-select.svg](./mockups/catalog/multi-select.svg)

### Onscreen Keyboard
- **Name:** `onscreen-keyboard` · **Priority:** P2 *(proposed)*
- **Description:** A keyboard drawn by the app, with layouts for several languages.
- **Behavior:** Attached to a field or used standalone. A language key switches layouts. Composition uses composition events for input methods. Every key has a name. Privacy rules: key input is never logged. Full design in [28](./28-rich-editor-and-onscreen-keyboard.md).
- **Variations:** docked, floating, numeric, multi-language.
- **Mockup:** [onscreen-keyboard.svg](./mockups/catalog/onscreen-keyboard.svg)

### Pressable
- **Name:** `pressable` · **Priority:** P1 *(proposed)*
- **Description:** A low-level wrapper that gives any element consistent press, hover, and focus behavior.
- **Behavior:** Pointer, touch, and keyboard presses fire the same events. Prevents accidental text selection. The caller supplies the role.
- **Variations:** as button, as link, with press scale.
- **Mockup:** [pressable.svg](./mockups/catalog/pressable.svg)

### Radio Button
- **Name:** `radio-button` · **Priority:** P0 (part of Radio Button Group)
- **Description:** One option within a radio group.
- **Behavior:** Native `input type="radio"`. Arrow keys move and select inside the group. Space selects.
- **Variations:** default, with description, card style.
- **Mockup:** [radio-button.svg](./mockups/catalog/radio-button.svg)

### Radio Button Group
- **Name:** `radio-button-group` · **Priority:** P0
- **Description:** A set of radio buttons under one label, with one error message.
- **Behavior:** `fieldset` with `legend`. Arrow keys move. Only one tab stop. The group error is linked through Field.
- **Variations:** vertical, horizontal, card style, with descriptions.
- **Mockup:** [radio-button-group.svg](./mockups/catalog/radio-button-group.svg)

### Rating
- **Name:** `rating` · **Priority:** P1 *(proposed)*
- **Description:** Chooses a rating from a fixed scale of stars or icons.
- **Behavior:** Uses a slider role for a continuous scale, or a radio group for whole values. Arrow keys change the value, and Home and End go to the ends. Each star has an accessible name. Filled and empty shapes differ, so color is not the only signal. Read-only mode shows the average and the count.
- **Variations:** stars, hearts, half values, read only.
- **Mockup:** [rating.svg](./mockups/catalog/rating.svg)

### Rich Editor
- **Name:** `rich-editor` · **Priority:** P1 *(proposed)*
- **Description:** A WYSIWYG editor with formatting, lists, links, and images, built on a pluggable document model. Modeled on Quasar's `QEditor` (props checked against 2.36.0); the feature list is pending (OQ-EDT-01 in [28](./28-rich-editor-and-onscreen-keyboard.md)).
- **Behavior:** Pasted and loaded HTML is sanitized. The toolbar follows the arrow-key toolbar pattern. Plugins add formats, toolbar items, and shortcuts. Every change is a command with undo. Full design in [28](./28-rich-editor-and-onscreen-keyboard.md).
- **Variations:** toolbar, inline, read only, with plugin items.
- **Mockup:** [rich-editor.svg](./mockups/catalog/rich-editor.svg)

### Select
- **Name:** `select` · **Priority:** P0
- **Description:** Chooses one option from a dropdown.
- **Behavior:** Uses the native select on mobile, or a listbox with the same roles. Type-ahead, arrow keys, Enter to choose. Shows a placeholder.
- **Variations:** grouped options, disabled options, searchable (use Combobox).
- **Mockup:** [select.svg](./mockups/catalog/select.svg)

### Slider
- **Name:** `slider` · **Priority:** P1
- **Description:** Chooses a value or a range on a track.
- **Behavior:** Role `slider` with `aria-valuenow`, min, and max. Arrow, PageUp, PageDown, Home, and End. Pointer and touch drag. Direction reverses under RTL.
- **Variations:** single value, range, stepped, value label, vertical.
- **Mockup:** [slider.svg](./mockups/catalog/slider.svg)

### Switch
- **Name:** `switch` · **Priority:** P0
- **Description:** An on and off control for settings that take effect at once.
- **Behavior:** Role `switch` with `aria-checked`. Space toggles. The label describes what turns on.
- **Variations:** label on either side, with icon, disabled.
- **Mockup:** [switch.svg](./mockups/catalog/switch.svg)

### Textarea
- **Name:** `textarea` · **Priority:** P0
- **Description:** A multi-line text field.
- **Behavior:** Label supplied by Field. Optional auto-grow. A `maxlength` counter is announced to assistive technology.
- **Variations:** fixed rows, auto-grow, with counter.
- **Mockup:** [textarea.svg](./mockups/catalog/textarea.svg)

### Time Picker
- **Name:** `time-picker` · **Priority:** P1 *(proposed)*
- **Description:** Chooses a time of day, with a clock dial or with typed values.
- **Behavior:** Hours and minutes are separate spin fields, and digits can be typed. The 12-hour or 24-hour format comes from the Intl provider ([22](./22-providers-i18n-and-access.md) §4.4). Step, minimum, and maximum come from props. Arrow keys change the active field.
- **Variations:** clock dial, text inputs, 12-hour, 24-hour, range.
- **Mockup:** [time-picker.svg](./mockups/catalog/time-picker.svg)

### Toggle Group
- **Name:** `toggle-group` · **Priority:** P1
- **Description:** A set of toggle buttons, single or multiple selection.
- **Behavior:** Each toggle has `aria-pressed`. Arrow keys move within the group. The selection is announced.
- **Variations:** single, multiple, icon only, outline, vertical.
- **Mockup:** [toggle-group.svg](./mockups/catalog/toggle-group.svg)

## 4. Data display and content

### Attachment
- **Name:** `attachment` · **Priority:** P2 *(proposed)*
- **Description:** Shows an uploaded file with its name, size, status, and a remove action.
- **Behavior:** The remove button's name includes the file name. Upload progress is shown. Error state has text. Opens a preview.
- **Variations:** compact chip, card with thumbnail, uploading, failed.
- **Mockup:** [attachment.svg](./mockups/catalog/attachment.svg)

### Avatar
- **Name:** `avatar` · **Priority:** P0
- **Description:** A picture or initials that represent a user.
- **Behavior:** Alt text comes from the name. Falls back to initials when the image fails. Decorative mode for repeated avatars.
- **Variations:** sizes, stacked group, status dot with text.
- **Mockup:** [avatar.svg](./mockups/catalog/avatar.svg)

### Badge
- **Name:** `badge` · **Priority:** P0
- **Description:** A small label for a status or a count.
- **Behavior:** Text, not color alone, carries the meaning. Counts above 99 show 99+ and the full value in the accessible name.
- **Variations:** default, secondary, outline, destructive, dot.
- **Mockup:** [badge.svg](./mockups/catalog/badge.svg)

### Bubble
- **Name:** `bubble` · **Priority:** P2
- **Description:** A chat message bubble with author, time, and status.
- **Behavior:** Incoming and outgoing sides mirror under RTL. Timestamps use the Intl provider. Consecutive messages group. Status is announced as text.
- **Variations:** incoming, outgoing, grouped, with avatar.
- **Mockup:** [bubble.svg](./mockups/catalog/bubble.svg)

### Card
- **Name:** `card` · **Priority:** P0
- **Description:** A container with header, body, and footer.
- **Behavior:** Uses `article` when it stands alone. A whole-card link has one focusable link.
- **Variations:** plain, with media, interactive, horizontal on wide screens.
- **Mockup:** [card.svg](./mockups/catalog/card.svg)

### Chips
- **Name:** `chips` · **Priority:** P1
- **Description:** Compact tags, filters, or removable items.
- **Behavior:** Remove buttons have names that include the chip text. Filter chips use `aria-pressed`. Delete removes a focused chip.
- **Variations:** removable, filter, input chips, with icon, sizes.
- **Mockup:** [chips.svg](./mockups/catalog/chips.svg)

### Data Grid
- **Name:** `data-grid` · **Priority:** P1 *(proposed)*
- **Description:** A spreadsheet-like grid with cell navigation and editing.
- **Behavior:** ARIA grid roles. Arrow keys move between cells. Large sets are virtualized. Enter starts editing.
- **Variations:** read-only, editable, frozen columns, virtualized rows, infinite row loading.
- **Mockup:** [data-grid.svg](./mockups/catalog/data-grid.svg)

### Data Table
- **Name:** `data-table` · **Priority:** P1
- **Description:** A table with sorting, filtering, paging, and row selection.
- **Behavior:** Sortable headers are buttons with `aria-sort`. Row selection uses checkboxes. Paging can call the server through an async resource. On mobile the rows stack as cards.
- **Variations:** sort, filter, pagination, row selection, column visibility, stacked on mobile.
- **Mockup:** [data-table.svg](./mockups/catalog/data-table.svg)

### Empty
- **Name:** `empty` · **Priority:** P1
- **Description:** A placeholder for a screen with no data, with a message and an optional action.
- **Behavior:** Heading and description. The primary action is a button. Illustration is decorative.
- **Variations:** no results, first use, error.
- **Mockup:** [empty.svg](./mockups/catalog/empty.svg)

### Image
- **Name:** `image` · **Priority:** P2
- **Description:** A responsive image with a placeholder and lazy loading.
- **Behavior:** Requires `alt`, or a decorative flag. Width and height are set to prevent layout shift. Blur-up placeholder. `srcset` and `sizes`.
- **Variations:** fill, fixed ratio (with Aspect Ratio), caption, lazy.
- **Mockup:** [image.svg](./mockups/catalog/image.svg)

### Item
- **Name:** `item` · **Priority:** P2 *(proposed)*
- **Description:** A row with media, title, description, and actions.
- **Behavior:** The whole row can be a link. Action buttons keep their own focus. Long titles truncate, with the full text available.
- **Variations:** with media, with actions, outlined, in a grouped list.
- **Mockup:** [item.svg](./mockups/catalog/item.svg)

### Kbd
- **Name:** `kbd` · **Priority:** P1
- **Description:** Shows a keyboard shortcut.
- **Behavior:** Uses the `kbd` element. Modifier names follow the platform (Cmd on Apple devices, Ctrl elsewhere). Key glyphs stay LTR.
- **Variations:** single key, key combination, inside a tooltip.
- **Mockup:** [kbd.svg](./mockups/catalog/kbd.svg)

### List
- **Name:** `list` · **Priority:** P1 *(proposed)*
- **Description:** A vertical list of items with optional avatar, icon, title, caption, and trailing content.
- **Behavior:** Uses list and listitem semantics. Clickable items are focusable and activate on Enter and Space. Dense, two-line, and three-line variants share one item component. Long lists use Virtual Scroll.
- **Variations:** simple, two-line, three-line, with avatar, with actions, selectable.
- **Mockup:** [list.svg](./mockups/catalog/list.svg)

### Marker
- **Name:** `marker` · **Priority:** P2 *(proposed)*
- **Description:** A highlight for a point or a span of text on a visual.
- **Behavior:** Decorative mark with a visible text alternative. Color is paired with a pattern or label.
- **Variations:** highlight text, numbered pin, dot.
- **Mockup:** [marker.svg](./mockups/catalog/marker.svg)

### Mask
- **Name:** `mask` · **Priority:** P2 *(proposed)*
- **Description:** A clip shape applied to media.
- **Behavior:** Uses CSS `clip-path` or `mask-image`. Falls back to a rectangle where unsupported. Decorative.
- **Variations:** circle, rounded, custom SVG shape.
- **Mockup:** [mask.svg](./mockups/catalog/mask.svg)

### Message
- **Name:** `message` · **Priority:** P2
- **Description:** A chat or notification message with a role and content.
- **Behavior:** Text is labelled with its role. Markdown is rendered through a sanitizer. Each message can have actions.
- **Variations:** user, assistant, system, with actions, streaming.
- **Mockup:** [message.svg](./mockups/catalog/message.svg)

### Slide Item
- **Name:** `slide-item` · **Priority:** P2 *(proposed)*
- **Description:** A row that reveals actions when swiped.
- **Behavior:** Swipe reveals actions through the touch swipe directive ([27](./27-ui-directives-and-composables.md)). The same actions are in a menu for keyboard and screen reader users, so swipe is never the only way to act. Delete asks for confirmation when the action cannot be undone.
- **Variations:** one side, both sides, with undo message.
- **Mockup:** [slide-item.svg](./mockups/catalog/slide-item.svg)

### Table
- **Name:** `table` · **Priority:** P0
- **Description:** A static semantic table.
- **Behavior:** `th` with `scope`. Has a `caption`. Optional sticky header. A wide table scrolls inside a focusable region on mobile.
- **Variations:** striped, dense, caption, sticky header, stacked on mobile.
- **Mockup:** [table.svg](./mockups/catalog/table.svg)

### Timeline
- **Name:** `timeline` · **Priority:** P2 *(proposed)*
- **Description:** An ordered list of dated events, with optional icons and status.
- **Behavior:** Uses list semantics, with each event's date in a `time` element. Alternating layout is for wide screens only. On narrow screens the timeline is one column. Status is shown by text and icon, not by color alone.
- **Variations:** one side, alternating, horizontal, with status.
- **Mockup:** [timeline.svg](./mockups/catalog/timeline.svg)

## 5. Feedback and status

### Alert
- **Name:** `alert` · **Priority:** P0
- **Description:** An inline message for important information.
- **Behavior:** `role="alert"` for errors and `role="status"` for information. Icon and text. Dismiss button has a name.
- **Variations:** info, success, warning, destructive, with action, dismissible.
- **Mockup:** [alert.svg](./mockups/catalog/alert.svg)

### Callout
- **Name:** `callout` · **Priority:** P1 *(proposed)*
- **Description:** A highlighted note inside content.
- **Behavior:** Not interactive. Has a heading and an icon. The icon is decorative.
- **Variations:** note, tip, warning, danger.
- **Mockup:** [callout.svg](./mockups/catalog/callout.svg)

### Progress
- **Name:** `progress` · **Priority:** P0
- **Description:** Shows how far a task has come.
- **Behavior:** Role `progressbar` with `aria-valuenow`. `aria-valuetext` gives a readable value. Indeterminate when the total is unknown.
- **Variations:** linear, circular, with label, segmented.
- **Mockup:** [progress.svg](./mockups/catalog/progress.svg)

### Shimmer
- **Name:** `shimmer` · **Priority:** P2
- **Description:** An animated highlight over placeholder content.
- **Behavior:** Stops under reduced motion. Hidden from assistive technology, with `aria-busy` on the region.
- **Variations:** text lines, card, avatar.
- **Mockup:** [shimmer.svg](./mockups/catalog/shimmer.svg)

### Skeleton
- **Name:** `skeleton` · **Priority:** P0
- **Description:** A placeholder shape shown while content loads.
- **Behavior:** `aria-busy` on the container. Shapes match the final layout so nothing shifts. Reduced motion turns off the pulse.
- **Variations:** text, circle, rectangle, card.
- **Mockup:** [skeleton.svg](./mockups/catalog/skeleton.svg)

### Spinner
- **Name:** `spinner` · **Priority:** P0
- **Description:** An indeterminate loading indicator.
- **Behavior:** `role="status"` with a label. Waits briefly before it shows, to avoid flashing. Reduced motion slows the rotation.
- **Variations:** sizes, inline, inside a button.
- **Mockup:** [spinner.svg](./mockups/catalog/spinner.svg)

### Status
- **Name:** `status` · **Priority:** P1 *(proposed)*
- **Description:** A dot or pill that shows the state of a system (online, offline, syncing).
- **Behavior:** Text label always present. Color is paired with an icon or text. Changes are announced through a live region.
- **Variations:** online, offline, pending, error.
- **Mockup:** [status.svg](./mockups/catalog/status.svg)

## 6. Motion, direction, and theme

### Animate
- **Name:** `animate` · **Priority:** P2 *(proposed)*
- **Description:** Enter and exit transitions for an element.
- **Behavior:** Animates `transform` and `opacity`. Off when reduced motion is set, in the user's preferences, or in the theme.
- **Variations:** fade, slide, scale, with delay.
- **Mockup:** [animate.svg](./mockups/catalog/animate.svg)

### Animate Group
- **Name:** `animate-group` · **Priority:** P2 *(proposed)*
- **Description:** A staggered entrance for the items of a list.
- **Behavior:** Applies Animate to each child in order. Same reduced-motion rule. Skips the stagger for long lists.
- **Variations:** stagger, reverse, grid.
- **Mockup:** [animate-group.svg](./mockups/catalog/animate-group.svg)

### Direction Provider
- **Name:** `direction-provider` · **Priority:** P0 *(proposed)*
- **Description:** Sets `ltr` or `rtl` for a part of the page.
- **Behavior:** Sets the `dir` attribute and provides the direction through context. Directional icons mirror. Numbers, phone numbers, and code stay LTR. Direction follows the locale by default ([22](./22-providers-i18n-and-access.md) §5).
- **Variations:** from locale, forced LTR, forced RTL, per subtree.
- **Mockup:** [direction-provider.svg](./mockups/catalog/direction-provider.svg)

### Parallax
- **Name:** `parallax` · **Priority:** P2 *(proposed)*
- **Description:** Moves background layers at a different rate from the content while the user scrolls.
- **Behavior:** Uses scroll-driven motion where supported, with a fallback. Reduced motion turns the effect off and shows a static background. Text stays readable at every offset. The effect has no layout cost on the main thread.
- **Variations:** background image, layered, with speed factor.
- **Mockup:** [parallax.svg](./mockups/catalog/parallax.svg)

### Theme Toggle
- **Name:** `theme-toggle` · **Priority:** P1
- **Description:** Switches between light, dark, and system themes.
- **Behavior:** Three states with an accessible name. The choice is saved through the storage layer. Follows the system setting. No flash of the wrong theme on load.
- **Variations:** icon button, menu, segmented control.
- **Mockup:** [theme-toggle.svg](./mockups/catalog/theme-toggle.svg)

## 7. Penoos additions

These components are drafted in Penoos but not in the rust/ui list.

### Canvas
- **Name:** `canvas` · **Priority:** P2 *(proposed)*
- **Description:** A drawing surface for custom graphics.
- **Behavior:** Has fallback text. Pointer and keyboard interaction is defined per use. Not a replacement for SVG where meaning must be exposed.
- **Variations:** 2D, with overlay controls.
- **Mockup:** [canvas.svg](./mockups/catalog/canvas.svg)

### Screen Share
- **Name:** `screen-share` · **Priority:** P2 *(proposed)*
- **Description:** Shows a shared display surface and its start and stop controls.
- **Behavior:** Start and stop controls show the current state. Start and stop are announced. Permission is requested through the platform.
- **Variations:** preview, with stop bar.
- **Mockup:** [screen-share.svg](./mockups/catalog/screen-share.svg)

### Text Field
- **Name:** `text-field` · **Priority:** P0 *(proposed)*
- **Description:** Draft name for a text input inside Field. Kept until the catalog uses Input and Field only.
- **Behavior:** Same as Input with Field wrapping (see above).
- **Variations:** see Input.
- **Mockup:** [text-field.svg](./mockups/catalog/text-field.svg)

## Change log

| Version | Date       | Change |
|---------|------------|--------|
| 0.1.0   | 2026-11-28 | Catalog created from the rust/ui component list, with mockups. Filed as `ui-components-catalog.md`. |
| 0.2.3   | 2026-11-29 | OQ-I18N-02 accepted (register 20 v0.10.0): the Persian calendar is a bundled plug-in in 1.0. |
| 0.2.2   | 2026-11-29 | Recorded the Jalali leaning (OQ-I18N-02): a bundled calendar plug-in in 1.0, which matches this section. Leaning, not Accepted. |
| 0.2.1   | 2026-11-29 | Verification pass. Quasar component names checked against the `quasar` npm package, version 2.36.0. Editor note updated to match doc 28 v0.2.1. |
| 0.2.0   | 2026-11-29 | Renamed to `25-ui-components-catalog.md`. Added 16 proposed components with mockups: Floating Action Button, Infinite Scroll, Knob, List, Onscreen Keyboard, Parallax, Pull to Refresh, Popup Edit, Popup Proxy, Rating, Responsive, Rich Editor, Slide Item, Time Picker, Timeline, Virtual Scroll. Updated Date Picker (Gregorian and Persian calendars), Pagination, Scroll Area, and Data Grid (infinite row loading). Linked to docs 26–28 and OQ-I18N-02. |
