# Analytics Definitions (SPEC-022)

Every number on the admin surface is computed live from source tables
by `GET /api/v1/admin/metrics` (platform-admin only). Definitions:

| Metric | Definition | Source |
|---|---|---|
| organizations | Total rows in `organizations` (deleted orgs are gone by design) | `organizations` |
| users | Total rows in `users` | `users` |
| subscriptions_by_status | Count of `subscriptions` grouped by internal status (trialing/active/past_due/paused/canceled/expired); latest subscription per org is the effective one for plan resolution | `subscriptions` |
| queue.queued | Rows currently in the framework `jobs` table (pending + reserved) | `jobs` |
| queue.failed | Rows in `failed_jobs` (permanently failed, payloads never exposed via API) | `failed_jobs` |
| workflow_runs | Total rows in `workflow_runs` (all states; inspect states in the DB/admin tooling) | `workflow_runs` |

Not yet defined (needs real payment data, SPEC-007/008): MRR, ARR,
churn, trial conversion, revenue by plan. They must not be displayed
until their definitions are written here and the underlying payment
events exist. No metric uses user_id/tenant_id as a label.
