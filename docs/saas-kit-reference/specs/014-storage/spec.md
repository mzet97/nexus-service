# SPEC-014: Storage & Files

- **ID / Status:** SPEC-014 / SPECIFIED
- **Milestone / Edition:** M3 / Pro

## Context / Problem / Objectives
SaaS products store user files; doing it safely per tenant (authorization, limits, private-by-default) is foundational and error-prone.

## Scope
Native storage (local + S3-compatible/MinIO), upload/download/delete, metadata, per-plan limits (SPEC-009 `storage.max_bytes`), signed temporary URLs, tenant namespaces, content/size validation, orphan cleanup job.

## Out of Scope
Image processing pipelines, public file sharing, antivirus scanning (documented extension point).

## Actors / User Stories
Member (uploads/downloads own org files), Viewer (read-only), System (cleanup).

## Functional Requirements
- FR-001: Files MUST be private by default; downloads MUST authorize tenant + RBAC, never rely on path secrecy.
- FR-002: Storage keys MUST be tenant-namespaced and immune to path traversal.
- FR-003: Uploads MUST enforce plan byte limits and type/size validation before persistence.
- SEC-001: Signed URLs MUST expire and MUST NOT be mintable for foreign tenants (403/404 semantics per SPEC-005).

## Acceptance Criteria
- AC-001: Given a file in org A, when a member of org B requests it or a signed URL, then access is denied without disclosure.
- AC-002: Given a plan byte limit, when an upload would exceed it, then it is rejected 422 and nothing is stored.

## Dependencies
SPEC-009 limits, SPEC-012 cleanup job, MinIO already in Compose. Detailed plan/tasks at M3 start.
