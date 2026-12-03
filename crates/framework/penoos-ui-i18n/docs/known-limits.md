# penoos-ui-i18n: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-I18N-01 | P1 | Formatting | Number, date, and relative-time formatting with `Intl` on the web is not implemented. The crate doc says it is out of scope here. | Add an `Intl` formatter for the web target ([doc 22](../../../../docs/architecture/drafts/22-providers-i18n-and-access.md) §4). |
| KL-I18N-02 | P1 | Formatting | The opt-in ICU4X formatter behind the `i18n-icu` feature is not implemented. The crate has no such feature. | Add the feature and the formatter, per OQ-I18N-01 ([doc 22](../../../../docs/architecture/drafts/22-providers-i18n-and-access.md), [roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 8, step 6). |
| KL-I18N-03 | P2 | Catalogs | Catalogs are not loaded lazily with their route chunk. | Load each catalog with its route chunk ([doc 22](../../../../docs/architecture/drafts/22-providers-i18n-and-access.md) §4). |
| KL-I18N-04 | P2 | Calendars | The Jalali calendar is not implemented. | Add it under the calendar rules in [doc 07](../../../../docs/architecture/drafts/07-ui-components-and-styling.md) §12. |
| KL-I18N-05 | P2 | Typed keys | Typed keys are constants written by `typed_keys`, not a generated `Key` enum. | Generate a `Key` enum from the catalogs ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 5, step 7). |

Last reviewed: 2026-12-02.
