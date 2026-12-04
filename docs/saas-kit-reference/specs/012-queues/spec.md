# SPEC-012: Queues (M3 slice 1)

- **ID / Status:** SPEC-012 / IN_PROGRESS
- Native queue only (`#[job]` + `Queueable`, database/Redis drivers from the framework). First real job: `PruneExpiredInvitations` deletes expired, never-accepted invitations; dispatched daily by the scheduler (`schedule.call(...).daily()` in `src/console/mod.rs`), executed by queue workers.
- Idempotent by construction and tested directly via `handle()` (`tests/jobs.rs`), including a second no-op run.
- Remaining: e-mail/webhook/export/reconciliation jobs with retry/backoff/timeout policy, failed-job inspection and redrive in admin.
