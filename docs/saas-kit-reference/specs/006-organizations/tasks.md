# Tasks — SPEC-006: Organizations

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Create/list own organizations + page | `organizations.rs` | membership-only listing test | VERIFIED |
| T-002 | Invitations (hash, expiry, single-use, e-mail match) | migration 000009, `invitations.rs` | `tests/invitations.rs` (3) | VERIFIED |
| T-003 | Role change/removal with last-owner guard | `members.rs` | `tests/members.rs` (5) | VERIFIED |
| T-004 | Ownership transfer (atomic role+pointer swap) | `members.rs` | transfer test | VERIFIED |
| T-005 | Invitation e-mail delivery | jobs/send_invitation_email.rs, mail/member_invited.rs | tests/notifications.rs (2) | VERIFIED |
| T-006 | Org settings/logo, member-limit UX, deletion workflow | — | — | PLANNED (SPEC-013) |
