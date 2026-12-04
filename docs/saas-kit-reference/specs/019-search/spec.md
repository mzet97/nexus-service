# SPEC-019: Global Search

- **ID / Status:** SPEC-019 / SPECIFIED
- **Milestone / Edition:** M3 / Pro

## Context / Problem / Objectives
Fast global search (with a command palette) that never leaks across tenants or roles.

## Scope
Native search over organizations, users, projects, files and notifications the actor may see; command palette in the frontend; tenant/RBAC-filtered results, snippets and counts.

## Out of Scope
External search engines, semantic/vector search (SPEC-023 territory), searching other tenants' metadata "for administration" outside /admin.

## Functional Requirements
- FR-001: Every result, snippet and count MUST be filtered by tenant membership and RBAC before ranking.
- FR-002: Search MUST NOT disclose existence of foreign resources through timing-unsafe shortcuts or error differences (documented residual risks accepted).
- NFR-001: Search responses SHOULD stay interactive (<300ms p95 on demo data) with pagination.

## Acceptance Criteria
- AC-001: Given org B data matching a query, when a member of org A searches, then zero B results, snippets or counts appear.

## Dependencies
SPEC-004/005 filtering, SPEC-014 files. Detailed plan/tasks at M3 start.
