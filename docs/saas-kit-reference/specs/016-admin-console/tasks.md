# Tasks — SPEC-016: Admin Console

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Platform-admin flag + gate (404) | migration 000012, `admin.rs` | `tests/admin.rs` | VERIFIED |
| T-002 | Overview (real counts + recent audit) | `Admin/Index.tsx` | render test | IMPLEMENTED |
| T-003 | Audit viewer (latest 100) | `Admin/Audit.tsx` | render test | IMPLEMENTED |
| T-004 | Tenant/user/plan management actions | — | — | PLANNED |
| T-005 | Jobs/workflows/webhooks monitoring, flag UI | — | — | PLANNED |
| T-006 | Commercial metrics with definitions (MRR/ARR/churn) | — | — | PLANNED (SPEC-022) |
