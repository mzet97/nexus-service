# Tasks — SPEC-009: Entitlements & Metering

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Plan limits/switches enforcement helpers | `within_limit`, `switch_enabled` | `tests/billing.rs` | VERIFIED |
| T-002 | Usage records + counters schema | migration 000011 | suite | VERIFIED |
| T-003 | Idempotent consume + per-tenant counters | `actions/metering.rs` | `tests/metering.rs` (2) | VERIFIED |
| T-004 | API metering with Idempotency-Key | `projects::api_store` | API tests green | VERIFIED |
| T-005 | Atomic concurrent-quota hardening (tx + counter lock + retries) | actions/metering.rs | tests/metering.rs concurrent race test | VERIFIED |
| T-006 | Usage dashboard + near-limit alerts | — | — | PLANNED (SPEC-011/022) |
