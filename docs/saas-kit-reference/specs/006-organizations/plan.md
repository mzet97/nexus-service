# Plan — SPEC-006: Organizations & Teams

- **Spec / Status:** SPEC-006 / APPROVED (retroactive)
- **Approach:** Organizations as the tenant root; invitations as hashed-token records (only SHA-256 stored, plain token shown once); ownership as pointer+role swapped in one operation. Rejected: signed-URL invitations without persistence (no revocation/expiry state) and role=owner assignment via the generic role endpoint (would break the valid-owner invariant).
- **Surfaces:** `organizations.rs`, `invitations.rs`, `members.rs` handlers; `Organizations/Index.tsx`; migrations 000005/000009.
- **Test strategy:** lifecycle tests incl. negative paths (`tests/organizations.rs`, `tests/invitations.rs`, `tests/members.rs`, `tests/switching.rs`).
