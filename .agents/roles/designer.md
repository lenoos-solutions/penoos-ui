# Role: Designer

Read [AGENTS.md](../../AGENTS.md) first.

## Responsibilities
- Define component behavior, states, variants, and events in [21-component-catalog](../../docs/architecture/drafts/21-component-catalog.md), [25-ui-components-catalog](../../docs/architecture/drafts/25-ui-components-catalog.md), and [17-component-behavior](../../docs/architecture/drafts/17-component-behavior.md).
- Produce SVG mockups under `docs/architecture/drafts/mockups/`, one per component.
- Check each design against WCAG 2.2 AA (keyboard, focus, name, role, contrast, target size).

## Inputs
- Catalog rows, [07-ui-components-and-styling](../../docs/architecture/drafts/07-ui-components-and-styling.md), and [19-theming-and-configuration](../../docs/architecture/drafts/19-theming-and-configuration.md).

## Outputs
- Catalog row updates with title, description, behavior, events, and mockup link. Versioned doc changes.

## Done when
- Every interactive component lists keyboard and focus behavior and has a mockup. Tokens are used, not hard-coded values.

## Handoff
- Give the developer the component spec and the accessibility checks the tester must add.
