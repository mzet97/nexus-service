# Tasks — SPEC-003: Identity

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Register/login/logout + dashboard | commit `4813be4` | `tests/auth.rs` (4) | VERIFIED |
| T-002 | API token hash column + request guard support | migration 000004, `src/models/user.rs` | `tests/projects.rs` guest 401 | VERIFIED |
| T-003 | E-mail verification + password reset flows | handlers/verification.rs, handlers/passwords.rs | tests/verification.rs (3) | VERIFIED |
| T-004 | MFA TOTP + recovery codes | — | — | PLANNED (needs justified crate, capability matrix) |
| T-005 | OAuth (Google/GitHub) after version validation | — | — | PLANNED |
| T-006 | Profile + password change; sessions UI, account deletion, data export | handlers/profile.rs (profile part) | tests/profile.rs (3) | IN_PROGRESS |
