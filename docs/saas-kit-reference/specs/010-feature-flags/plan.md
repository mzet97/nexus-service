# Plan — SPEC-010: Feature Flags

- **Spec / Status:** SPEC-010 / APPROVED (retroactive)
- **Approach:** Native `#[flag]` functions with the database store — no custom flag engine. Flags demonstrated live on the showcase so the mechanism is visible, not just defined. Rejected: config-file flags (no per-scope persistence) and merging flags with entitlements (different concerns, constitution-level rule).
- **Surfaces:** migration 000007 (`laravel::feature::table!()`), `src/features.rs`, showcase handler.
- **Test strategy:** catalog/status contract tests (`tests/showcase.rs`) + live resolution on `/features`.
