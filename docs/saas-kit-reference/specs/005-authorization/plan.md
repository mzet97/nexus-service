# Plan — SPEC-005: Authorization & RBAC

- **Spec / Status:** SPEC-005 / APPROVED (retroactive)
- **Approach:** A single role→permission matrix consulted by handlers via `TenantContext::can`, instead of scattered role string comparisons. Platform administration is a separate global flag, never an org role. Rejected: framework `#[policy]` classes per resource for now — the matrix is smaller, testable, and covers current resources; policies remain the migration path when resources multiply.
- **Surfaces:** `src/support/tenancy.rs` (`can`), permission checks in projects/members/invitations/billing/admin handlers.
- **Test strategy:** negative-first (viewer/member/non-admin denials) in `tests/organizations.rs`, `tests/members.rs`, `tests/admin.rs`.
