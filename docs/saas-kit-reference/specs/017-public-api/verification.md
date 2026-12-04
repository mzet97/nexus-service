# Verification — SPEC-017

- **Date:** 2026-12-02 (full-suite run)
- **Commands:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked` (42 passed, 20 suites), `npm run types:check`, `npm run check`, `npm run build`
- **Result:** all gates green. API suites (projects/organizations/members/subscriptions/showcase); OpenAPI route-diff vs src/routes/api.rs: 11 paths match.
- **Residual gaps:** listed as PLANNED/BLOCKED tasks in `tasks.md`; nothing is marked VERIFIED without the evidence above.
