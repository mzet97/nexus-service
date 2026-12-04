# SPEC-016: Admin Console (M2 slice)

- **ID / Status:** SPEC-016 / IN_PROGRESS
- `/admin` and `/admin/audit` require the explicit global `users.is_platform_admin` flag (platform admins are distinct from organization owners/admins). Everyone else receives 404; the surface is not disclosed.
- Overview shows real counts (organizations, users, active/trialing subscriptions) and recent audit activity — no fabricated financial metrics. Audit view lists the latest 100 append-only entries.
- Verified by `tests/admin.rs` (gate + audit-trail coverage). Remaining: tenant/user/plan management actions, jobs/workflows/webhook monitoring, defined MRR/ARR/churn metrics.
