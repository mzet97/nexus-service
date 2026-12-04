# SPEC-027: Commercial Distribution

- **ID / Status:** SPEC-027 / IN_PROGRESS (model changed by ADR-013)
- **Milestone / Edition:** M6 / Community + Pro

## Context / Problem / Objectives
Ship two editions from one private source without leaking Pro code, secrets or private history — and without invasive DRM.

## Scope
Auditable Community generation (generator + denylist + secret scan exist), physical Pro module separation so Community compiles standalone, license models (Developer/Team/Agency/Enterprise + annual renewal), external checkout/delivery via a chosen platform, release packaging and notes.

## Out of Scope
Building a marketplace or license server (explicitly rejected), real charges without owner authorization, publishing without owner authorization.

## Functional Requirements
- FR-001: The Community artifact MUST NOT contain Pro source (even disabled), secrets, private git history or proprietary docs — verified by automated checks in CI.
- FR-002: The Community edition MUST compile and pass its tests standalone before any release.
- FR-003: Buyer applications MUST NOT depend on a vendor license server at runtime.
- SEC-001: Any leak-scan failure MUST block packaging.

## Acceptance Criteria
- AC-001: Given the generated Community artifact, when built in isolation, then it compiles, tests pass and the leak scan reports clean.

## Dependencies
SPEC-001 upgrade path, SPEC-025 gates, SPEC-029 release readiness. External publication remains owner-gated.

## Model Change (ADR-013, 2026-12-02)
The Community/Pro edition split is superseded: one public codebase under
the open-source-with-donation-clause LICENSE. The Cargo `pro` feature
remains only as a composition switch for minimal builds. Distribution
requirements FR-001/FR-002 (no secrets, standalone Community tests) still
apply to the generated artifacts; the license-file requirement is now
the unified LICENSE + COMMERCIAL-LICENSE-FAQ.md in both artifacts.
