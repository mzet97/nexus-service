# SPEC-005: Authorization & RBAC

- **ID / Status:** SPEC-005 / IMPLEMENTED (retro-spec from code, 2026-12-02)
- **Milestone / Edition:** M2 / Pro

## Context / Problem / Objectives
Authentication says who you are; authorization decides what you may do — per organization, enforced in the backend.

## Scope
Role matrix in `TenantContext::can` (owner, admin, billing, member, viewer), permission checks in handlers, platform-admin distinction (SPEC-016).

## Out of Scope (deferred)
Custom roles (Pro future), fine-grained policy classes per resource, permission UI.

## Actors / User Stories
Owner/Admin (manage everything in the org), Billing (billing only + read), Member (work), Viewer (read-only).

## Functional Requirements
- FR-001: Every mutating handler MUST check a named permission via `TenantContext::can` before acting (projects.write, members.manage, members.invite, billing.manage).
- FR-002: Denied role checks MUST return 403; hidden-resource checks MUST return 404 (see SPEC-004).
- FR-003: Platform administration MUST require the global `is_platform_admin` flag, never an organization role.
- SEC-001: Hiding UI controls MUST never be the only control; all checks live in handlers.
- SEC-002: Cross-tenant resource addressing MUST NOT disclose existence (404 over 403).

## Business Rules / Invariants
- BR-001: Owner and admin hold all current organization permissions; billing holds billing.* + organization.read; member holds read/write work permissions; viewer is read-only.

## Acceptance Criteria
- AC-001: Given a viewer, when they create a project via API, then the response is 403. (`tests/organizations.rs`)
- AC-002: Given a plain member, when they change another member's role, then the response is 403. (`tests/members.rs`)
- AC-003: Given a non-platform-admin, when they open `/admin`, then the response is 404. (`tests/admin.rs`)

## Dependencies
SPEC-004 (TenantContext), SPEC-003 (identity). Custom roles remain DEFERRED.
