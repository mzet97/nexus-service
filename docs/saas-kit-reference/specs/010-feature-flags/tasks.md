# Tasks — SPEC-010: Feature Flags

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Features table + flag definitions | migration 000007, `src/features.rs` | suite | VERIFIED |
| T-002 | Live resolution on showcase | `showcase::features_page` | live smoke + showcase tests | IMPLEMENTED |
| T-003 | Organization-scoped flags + percentage rollout | — | — | PLANNED |
| T-004 | Admin flag management API (list/toggle per user, audited) | handlers/admin.rs user_flags/update_user_flag | tests/admin.rs | VERIFIED |
