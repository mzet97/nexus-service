# Tasks — SPEC-013: Durable Workflows

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Workflow tables + OnboardUser (provision, sleep, tips flag) | migration 000006, `workflows/onboard_user.rs` | `tests/workflows.rs` | VERIFIED |
| T-002 | Workflow 2 — Trial lifecycle | workflows/trial_lifecycle.rs, started at subscribe | tests/workflows2.rs | VERIFIED |
| T-003 | Workflow 3 — Failed Payment Recovery | — | — | PLANNED (needs SPEC-007 events) |
| T-004 | Workflow 4 — Data Export | workflows/export_organization_data.rs + /export endpoint | tests/workflows2.rs | VERIFIED |
| T-005 | Workflow 5 — Organization Deletion (7d grace, cancel subs, delete) | workflows/delete_organization.rs + /deletion endpoint | tests/workflows2.rs | VERIFIED |
| T-006 | Admin workflow visibility + interruption chaos tests | — | — | PLANNED (SPEC-016/025) |
