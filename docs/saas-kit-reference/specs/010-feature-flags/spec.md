# SPEC-010: Feature Flags

- **ID / Status:** SPEC-010 / IMPLEMENTED (retro-spec from code, 2026-12-02)
- **Milestone / Edition:** M2 / Pro

## Context / Problem / Objectives
Operational rollout control, distinct from commercial entitlements: flags decide availability, entitlements decide rights.

## Scope
Native Laravel Rust flags (`#[flag]` in `src/features.rs`, database `features` table): `early_access`, `beta_workflows`, resolved per user and demonstrated live on `/features`.

## Out of Scope (deferred)
Organization-scoped flags, percentage rollouts via Lottery, admin flag UI, emergency kill-switch runbook.

## Functional Requirements
- FR-001: Flags MUST default to off and resolve through the framework store (persisted per scope).
- FR-002: Flag checks MUST happen in handlers/routes, never only by hiding UI.
- FR-003: Flags MUST NOT be used as a substitute for entitlements (SPEC-009) or RBAC (SPEC-005).
- NFR-001: Flag resolution MUST be observable (showcase shows live values for signed-in users).

## Acceptance Criteria
- AC-001: Given a signed-in user, when they open `/features`, then their flag values are resolved from the native store and displayed. (`src/http/handlers/showcase.rs`, suite green)
- AC-002: Given the catalog API, when flags are listed, then status is `available` only because the flags exist and are checked in code. (`tests/showcase.rs`)

## Dependencies
SPEC-001 (features table migration), SPEC-016 (future admin UI).
