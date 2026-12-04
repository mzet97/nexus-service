# Tasks — SPEC-005: Authorization

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Role matrix (owner/admin/billing/member/viewer) | `TenantContext::can` | role tests across suites | VERIFIED |
| T-002 | Backend enforcement on all mutations | handlers (projects/members/billing) | 403 tests | VERIFIED |
| T-003 | Platform vs org privilege separation | `is_platform_admin` + admin gate | `tests/admin.rs` | VERIFIED |
| T-004 | Custom roles (Pro) | — | — | DEFERRED |
| T-005 | Per-resource policy classes if resources multiply | — | — | PLANNED |
