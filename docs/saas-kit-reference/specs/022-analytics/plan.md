# Plan — SPEC-022: Analytics

- **Spec / Status:** SPEC-022 / APPROVED
- **Approach:** Definitions first (`docs/analytics-definitions.md`), then live-computed aggregates on the platform-admin surface. Revenue metrics (MRR/ARR/churn/conversion) are explicitly undefined until real payment events exist. Rejected: seeded/demo numbers (prohibited by spec) and per-tenant labels.
- **Surfaces:** `GET /api/v1/admin/metrics`, Grafana examples in `docs/grafana/`.
- **Test strategy:** gate + real-count assertions (`tests/admin.rs`).
