# Tasks — SPEC-008: Subscriptions

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Subscriptions schema + model | migration 000010 | suite | VERIFIED |
| T-002 | State machine + transitions guard | `src/support/billing.rs`, `actions/billing.rs` | illegal-transition tests | VERIFIED |
| T-003 | subscribe/cancel/status API | `handlers/billing.rs` | `tests/subscriptions.rs` (3) | VERIFIED |
| T-004 | Trial handling + dunning (past_due grace) | — | — | PLANNED (SPEC-013 Workflow 2/3) |
| T-005 | Plan change (upgrade/downgrade proration via provider) | — | — | BLOCKED (Stripe) |
