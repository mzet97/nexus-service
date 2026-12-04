# Plan — SPEC-012: Queues

- **Spec / Status:** SPEC-012 / APPROVED (retroactive for slice 1)
- **Approach:** Native `#[job]` jobs on the framework's database/Redis drivers; scheduler dispatches, workers execute. First job chosen for real value + idempotency (expired-invitation pruning). Rejected: adding an external broker (constitution III) or cron-shell scripts outside the app.
- **Surfaces:** `src/jobs/prune_expired_invitations.rs`, schedule in `src/console/mod.rs`, jobs table from skeleton migration.
- **Test strategy:** direct `handle()` execution incl. no-op second run (`tests/jobs.rs`); queue-fake tests when handlers start dispatching.
