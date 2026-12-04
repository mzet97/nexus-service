# SPEC-017: Public API

- **ID / Status:** SPEC-017 / IMPLEMENTED (retro-spec from code, 2026-12-02)
- **Milestone / Edition:** M2–M3 / Pro (capabilities/version endpoints also serve Community)

## Context / Problem / Objectives
A versioned, token-authenticated REST API that buyers can build on, with consistent errors and no tenant leakage.

## Scope
`/api/version`, `/api/capabilities` (public), and the guarded `/api/v1/*` surface: projects, invitations, members, ownership transfer, billing. Bearer-token request guard (`ApiTokens`), consistent status semantics, `Idempotency-Key` support on project creation.

## Out of Scope (deferred)
API key management UI (create/rotate/revoke), scopes per key, rate-limit headers, OpenAPI interactive reference (contract file exists under `contracts/`).

## Functional Requirements
- FR-001: Every `/api/v1` route MUST sit behind `Authenticate::via::<ApiTokens>`; guests receive 401.
- FR-002: Only token hashes are stored; full tokens are shown once at creation (creation UI deferred).
- FR-003: Errors MUST follow: 401 guest, 403 forbidden role, 404 hidden tenant/unknown, 422 invalid input/state/limit.
- FR-004: Project creation MUST honor `Idempotency-Key` for metering (SPEC-009) so retries do not double-count.
- FR-005: Responses MUST never include password hashes, remember tokens or API token hashes (`#[serde(skip)]`).
- SEC-001: No endpoint may return another tenant's data (tenant resolution via membership only, SPEC-004).

## Acceptance Criteria
- AC-001: Given a guest, when they call `GET /api/v1/projects`, then 401. (`tests/projects.rs`)
- AC-002: Given two tenants, when each lists projects, then each sees only their own. (`tests/organizations.rs`)
- AC-003: Given the capabilities endpoint, when called, then every capability carries an honest status. (`tests/showcase.rs`)

## Dependencies
Contract: `contracts/openapi.yaml` (validated route-by-route against `src/routes/api.rs`). SPEC-004/005/009 foundations.
