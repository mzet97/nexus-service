# Plan — SPEC-004: Multi-Tenancy

- **Spec / Status:** SPEC-004 / APPROVED (retroactive)
- **Approach:** Shared DB/schema with tenant discriminator; `TenantContext` resolved only from membership (`for_user`), session-active tenant (`active_for_user`), provisioning fallback (`initial_for_user` → Community→Pro upgrade action). Rejected: DB-per-tenant (operational cost), trusting client tenant ids (prohibited by constitution), RLS-first (pool/transaction semantics unvalidated on 0.1.4 — remains an evaluated defense, not the control).
- **Surfaces:** `src/support/tenancy.rs`, `src/actions/tenancy.rs`, organizations/memberships models + migrations 000005, `projects.organization_id` (migration 000003).
- **Test strategy:** two-tenant isolation tests at API and context level (`tests/tenancy.rs`, `tests/organizations.rs`, `tests/switching.rs`).
