# Plan — SPEC-015: Audit Trail

- **Spec / Status:** SPEC-015 / APPROVED (retroactive)
- **Approach:** One `record()` action called explicitly at each sensitive mutation — visible at the call site, no magic model observers. Append-only by absence of update/delete surfaces. Rejected: automatic event-sourcing of everything (constitution: no global event sourcing).
- **Surfaces:** `audit_logs` table (in initial schema set), `src/models/audit_log.rs`, `src/actions/audit.rs`, producers in organizations/projects/members/billing handlers, readers in admin.
- **Test strategy:** producer coverage test (`tests/admin.rs` audit trail) + gate test for readers.
