# Plan — SPEC-009: Entitlements & Metering

- **Spec / Status:** SPEC-009 / APPROVED (retroactive)
- **Approach:** Records + counters: every consumption is an idempotency-keyed record; a per-period counter aggregates for O(1) limit checks. Limits come from the effective plan (SPEC-008). Rejected: counting rows per check (slow, race-prone) and Redis-only counters (not durable/auditable).
- **Surfaces:** migration 000011, `src/models/usage.rs`, `src/actions/metering.rs`, API wiring in `projects.rs`, plan catalog in `src/support/billing.rs`.
- **Test strategy:** idempotency + per-tenant isolation (`tests/metering.rs`), limit 422 (`tests/organizations.rs`).
- **Known gap:** limit-check + insert are not atomic; serialized counter hardening is required before strict concurrent-quota claims (recorded in spec).
