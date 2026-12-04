# Requirements Traceability

Every functional/security requirement cluster maps to its spec, task,
implementation and proving test. States follow the project status model;
VERIFIED requires the linked evidence in the spec's verification.md.

| Req cluster | Spec | Task(s) | Implementation | Test | State |
|---|---|---|---|---|---|
| Product foundations & vision | SPEC-000 | 001/T-001 | Skeleton bootstrap, landing + showcase | cargo test (full suite) | IN_PROGRESS |
| Foundation, health, CLI, upgrade path | SPEC-001 | 001/T-001..T-005 | health.rs, saas-kit, scripts | health + doctor + generator smoke | IMPLEMENTED |
| Design system, landing, docs | SPEC-002 | 002/T-001..T-003 | Welcome/Features/Docs pages, catalog | tests/showcase.rs, tests/welcome.rs | IMPLEMENTED |
| Identity & sessions | SPEC-003 | 003/T-001..T-002 | handlers/auth.rs, guards | tests/auth.rs (4) | VERIFIED |
| Tenant isolation (SEC) | SPEC-004 | 004/T-001..T-005 | TenantContext, tenant handlers | tests/tenancy.rs, organizations, switching | VERIFIED |
| RBAC enforcement (SEC) | SPEC-005 | 005/T-001..T-003 | TenantContext::can, admin gate | 403/404 suites | VERIFIED |
| Organizations, invitations, members | SPEC-006 | 006/T-001..T-004 | organizations/invitations/members handlers | tests/organizations, invitations (3), members (5) | VERIFIED |
| Money & provider boundary | SPEC-007 | 007/T-001..T-002 | support/billing.rs | tests/billing.rs (4) | VERIFIED |
| Subscription lifecycle | SPEC-008 | 008/T-001..T-003 | actions/billing, handlers/billing | tests/subscriptions.rs (3) | VERIFIED |
| Entitlements & metering | SPEC-009 | 009/T-001..T-004 | actions/metering, usage tables | tests/metering.rs (2) + limit tests | VERIFIED |
| Feature flags | SPEC-010 | 010/T-001..T-002 | src/features.rs, showcase | tests/showcase.rs | IMPLEMENTED |
| Notifications | SPEC-011 | — | — | — | SPECIFIED |
| Queue jobs | SPEC-012 | 012/T-001 | jobs/prune_expired_invitations | tests/jobs.rs | VERIFIED |
| Durable workflows | SPEC-013 | 013/T-001 | workflows/onboard_user | tests/workflows.rs | VERIFIED |
| Storage | SPEC-014 | — | — | — | SPECIFIED |
| Audit trail | SPEC-015 | 015/T-001..T-003 | actions/audit, admin views | tests/admin.rs | VERIFIED |
| Admin console | SPEC-016 | 016/T-001..T-003 | handlers/admin, Admin pages | tests/admin.rs | IMPLEMENTED |
| Public API contract | SPEC-017 | 017/T-001..T-003 | routes/api.rs, guards, contracts/openapi.yaml | API suites + route diff | IMPLEMENTED |
| Webhooks | SPEC-018 | — | — | — | SPECIFIED |
| Search | SPEC-019 | — | — | — | SPECIFIED |
| Realtime | SPEC-020 | — | — | — | SPECIFIED |
| Observability | SPEC-021 | — | — | — | SPECIFIED |
| Analytics | SPEC-022 | — | — | — | SPECIFIED |
| AI gateway | SPEC-023 | — | — | — | SPECIFIED |
| Internationalization | SPEC-024 | — | — | — | SPECIFIED |
| Security hardening gates | SPEC-025 | — | — | — | SPECIFIED |
| Deployment & recovery | SPEC-026 | — | — | — | SPECIFIED |
| Commercial distribution | SPEC-027 | — | generator exists (001/T-005) | leak scan | SPECIFIED |
| Developer experience | SPEC-028 | 028/T-001..T-003 | saas-kit CLI, docs registry | doctor + generator smoke | IMPLEMENTED |
| Release readiness | SPEC-029 | — | — | — | SPECIFIED |

Blocked-on-owner items (Stripe/Asaas credentials, external publication)
are recorded in PROJECT_STATUS.md and the owning spec's tasks.
