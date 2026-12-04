# SPEC-015: Audit Trail

- **ID / Status:** SPEC-015 / IMPLEMENTED (retro-spec from code, 2026-12-02)
- **Milestone / Edition:** M2 / Pro

## Context / Problem / Objectives
Sensitive operations need an append-only, reviewable trail without leaking secrets.

## Scope
`audit_logs` (organization, user, action, resource type/id, timestamps), `actions::audit::record`, recording for organization/project/member/subscription events, admin read views (`/admin`, `/admin/audit`).

## Out of Scope (deferred)
Retention policies and exports, login/auth event coverage, tamper-evidence chaining, per-tenant audit UI for org admins.

## Functional Requirements
- FR-001: Member, organization, project and subscription mutations MUST append an audit entry with actor, tenant and resource.
- FR-002: Entries MUST be append-only for application users (no update/delete handlers exist).
- FR-003: Audit content MUST never contain passwords, tokens, secrets or card data.
- SEC-001: Reading the audit trail MUST require platform-admin (global), see SPEC-016.

## Acceptance Criteria
- AC-001: Given an owner creating a project via API, when the audit log is queried, then exactly one `project.created` entry exists with tenant and actor set. (`tests/admin.rs`)
- AC-002: Given a non-admin, when they open `/admin/audit`, then 404. (`tests/admin.rs`)

## Dependencies
SPEC-016 (read surface), SPEC-006/008 (event producers). Retention is DEFERRED to SPEC-025/029 hardening.
