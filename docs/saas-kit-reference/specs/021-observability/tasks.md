# Tasks — SPEC-021: Observability

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Deep readiness (DB probe, degraded 503) | handlers/health.rs | tests/projects.rs readiness | VERIFIED |
| T-002 | OpenTelemetry feature enabled (env-configured OTLP) | Cargo.toml feature | full suite green | IMPLEMENTED |
| T-003 | Metrics endpoint (real aggregates) + Grafana dashboard examples | handlers/admin.rs metrics, docs/grafana/ | tests/admin.rs | IMPLEMENTED |
| T-004 | Request/correlation ID propagation outside audit | — | — | PLANNED |
