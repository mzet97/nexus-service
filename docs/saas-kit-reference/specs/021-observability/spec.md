# SPEC-021: Observability

- **ID / Status:** SPEC-021 / SPECIFIED
- **Milestone / Edition:** M4 / Pro

## Context / Problem / Objectives
Production debugging needs structured logs, traces, metrics and health signals without exposing secrets or exploding metric cardinality.

## Scope
OpenTelemetry (framework feature), structured logging, request/correlation IDs, HTTP/queue/workflow/DB/cache metrics, `/health/live` + `/health/ready` (exist today), Grafana example dashboards, protected sensitive endpoints.

## Out of Scope
Vendor-specific APM lock-in, per-tenant metric labels (cardinality), log-based alerting business rules.

## Functional Requirements
- FR-001: Critical operations MUST emit structured diagnostics with correlation IDs, redacting secrets and personal data.
- FR-002: Metrics MUST avoid high-cardinality labels (no raw user_id/tenant_id labels).
- NFR-001: Health endpoints MUST stay cheap and unauthenticated-safe (liveness) while readiness checks dependencies.

## Acceptance Criteria
- AC-001: Given a failing job, when investigated, then logs/traces identify it by correlation ID without secrets.
- AC-002: Given the dashboards, when loaded, then error rate, p50/p95/p99, queue backlog and failed workflows are visible.

## Dependencies
SPEC-001 health endpoints (done), SPEC-015 audit (IDs exist). OTel capability is Optional in the framework matrix until enabled deliberately.
