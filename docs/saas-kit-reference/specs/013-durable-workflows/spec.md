# SPEC-013: Durable Workflows (M2 demo slice)

- **ID / Status:** SPEC-013 / IN_PROGRESS
- **Rule:** Native Laravel Rust workflows only (`laravel::workflow::tables!()`, `#[workflow]`, `Run::step/sleep`); no custom engine.

## Implemented in this slice
- Workflow tables migration (native macro) applied locally.
- `OnboardUser` workflow: provision initial organization (idempotent step) → sleep 3 days → count projects → flag getting-started tips when empty. Started uniquely per user at registration.
- Verified by `tests/workflows.rs`: steps run, run sleeps, time travel resumes it, tips step runs, run completes (memory store + sync queue in tests; database store in production).

## Remaining
Workflows 2–5 (Trial, Failed Payment Recovery, Data Export, Organization Deletion), worker-interruption chaos tests, admin visibility, versioning/compensation policies. No exactly-once claim for external effects without a demonstrated mechanism.
