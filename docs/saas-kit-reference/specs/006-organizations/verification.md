# Verification — SPEC-006

- **Date:** 2026-12-02 (full-suite run)
- **Commands:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked` (42 passed, 20 suites), `npm run types:check`, `npm run check`, `npm run build`
- **Result:** all gates green. tests/organizations.rs, tests/invitations.rs (3), tests/members.rs (5), tests/switching.rs.
- **Residual gaps:** listed as PLANNED/BLOCKED tasks in `tasks.md`; nothing is marked VERIFIED without the evidence above.
