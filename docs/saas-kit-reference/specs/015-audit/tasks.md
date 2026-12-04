# Tasks — SPEC-015: Audit

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | AuditLog model + record action | `models/audit_log.rs`, `actions/audit.rs` | suite | VERIFIED |
| T-002 | Producers: org/project/member/subscription events | handlers | `tests/admin.rs` | VERIFIED |
| T-003 | Admin read views | `/admin`, `/admin/audit` | gate tests | VERIFIED |
| T-004 | Auth-event coverage (login/failures) | — | — | PLANNED |
| T-005 | Retention policy + per-tenant audit UI | — | — | PLANNED |
