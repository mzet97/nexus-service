# SPEC-009: Entitlements & Usage Metering (M2 slice)

- **ID / Status:** SPEC-009 / IN_PROGRESS
- RBAC answers "may this user act?"; entitlements answer "did the org contract it?"; metering answers "is capacity left?". All enforced in the backend.
- Plan catalog (Free/Starter/Professional/Business/Enterprise demo) with `users.max`, `projects.max`, `api.requests.monthly` and boolean switches. Effective plan comes from the persisted subscription (trialing/active/past_due/paused), else Free. Project creation enforces `projects.max` (422).
- Metering: `usage_records` (unique idempotency key) + `usage_counters` per org/metric/`YYYY-MM` period. `consume()` is idempotent per key and enforces defined limits; API project creation meters `api.requests.monthly` honoring the `Idempotency-Key` header. Verified by `tests/metering.rs` + `tests/organizations.rs`.
- Atomicity (closed): limit-check, record insert and counter update run in one transaction locking the counter row FOR UPDATE with deadlock retries, so concurrent requests cannot jointly exceed a defined limit — proven by a concurrent race test using `laravel::task::spawn` (raw tokio spawn loses application context).
