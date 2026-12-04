# SPEC-006: Organizations & Teams

- **ID / Status:** SPEC-006 / IMPLEMENTED (retro-spec from code, 2026-12-02)
- **Milestone / Edition:** M2 / Pro

## Context / Problem / Objectives
Users work in organizations: creation, membership, invitations, switching and safe ownership lifecycle.

## Scope
Organization CRUD (create/list own), memberships, hashed expiring single-use invitations, session switching, role changes, removal, ownership transfer.

## Out of Scope (deferred)
Organization settings/logo UI, member limits enforcement UI, organization deletion workflow (SPEC-013 Workflow 5).

## Actors / User Stories
Owner (creates, invites, transfers), Admin (manages members), Member/Viewer (switch context, leave).

## Functional Requirements
- FR-001: A user MUST only ever list organizations they belong to.
- FR-002: Invitations MUST store only the SHA-256 token hash, expire in 7 days, be single-use, and require the invited e-mail at acceptance.
- FR-003: Role changes/removals MUST require `members.manage`; the owner role MUST only change via transfer.
- FR-004: Ownership transfer MUST swap roles and `organizations.owner_id` together; the target MUST already be a member.
- FR-005: Switching MUST store the active org in session and re-validate membership on every resolution.
- SEC-001: Unknown/reused/expired invitation tokens MUST return 404 without disclosing state.

## Business Rules / Invariants
- BR-001: An organization MUST never be left without exactly one valid owner (last owner cannot be demoted or removed — 422).
- BR-002: Unique slug per organization; unique (organization, user) membership; unique invitation token hash.

## Acceptance Criteria
- AC-001: Given an invitation, when the invited user accepts, then a membership exists and re-acceptance returns 404. (`tests/invitations.rs`)
- AC-002: Given the last owner, when demotion or removal is attempted, then the response is 422 and the owner remains. (`tests/members.rs`)
- AC-003: Given a transfer by a non-owner, then 403; by the owner, then roles and owner_id swap atomically. (`tests/members.rs`)
- AC-004: Given a session pointing at a foreign org, when the tenant resolves, then it falls back to the user's initial organization. (`tests/switching.rs`)

## Dependencies
SPEC-004 (tenancy), SPEC-005 (RBAC), SPEC-015 (audit events for all member operations).
