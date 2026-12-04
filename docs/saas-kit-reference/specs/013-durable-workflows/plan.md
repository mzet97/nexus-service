# Plan — SPEC-013: Durable Workflows

- **Spec / Status:** SPEC-013 / APPROVED (retroactive for Workflow 1)
- **Approach:** Native workflow engine only (`laravel::workflow::tables!()`, `#[workflow]`, persisted steps/sleeps); each workflow's external effects are idempotent actions reused from the domain (e.g. `ensure_initial_organization`). Rejected: hand-rolled job chaining with status columns (exactly what the framework engine replaces).
- **Surfaces:** migration 000006, `src/workflows/onboard_user.rs`, registration hook, workflow store config (memory in tests, database in production).
- **Test strategy:** `app.workflow(...)` + time travel + step assertions (`tests/workflows.rs`); worker-interruption chaos deferred to SPEC-025.
