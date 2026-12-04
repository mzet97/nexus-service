# Plan — SPEC-021: Observability

- **Spec / Status:** SPEC-021 / APPROVED (slice 1)
- **Approach:** Deep readiness first (real DB probe with degraded 503), correlation via audit IDs today; OpenTelemetry stays an opt-in Cargo feature enabled deliberately per deployment, never silently. Rejected: claiming tracing/metrics before the feature is enabled and dashboards exist.
- **Surfaces:** `src/http/handlers/health.rs` (`/health/live`, `/health/ready`), Docker healthcheck.
- **Test strategy:** readiness reports database up in-suite; degraded path is code-reviewed (cannot kill the test DB safely mid-suite).
