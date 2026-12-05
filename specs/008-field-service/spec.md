# SPEC-008 — Field Service, Versioned Templates & Private Evidences

**Status:** VERIFIED (R3 — Field Operations)
**Depends on:** `SPEC-004` (CRM), `SPEC-005` (Commercial Core), `SPEC-032` (Security & RBAC), `SPEC-035` (Transactional Integrity)

## 1. Objective

Deliver production-grade Field Service execution for Brazilian field service SMBs (CFTV, electronic security, networks, IT support, maintenance):

- Sequential work-order numbering (`OS-0001`, `OS-0002`, ...) per tenant alongside legacy IDs.
- Priority levels (`low`, `normal`, `high`, `urgent`) and execution start timestamp (`started_at`).
- Versioned `service_templates` (`version = 1, 2, ...`) whose checklist snapshot is copied into `work_order_checklist_items` upon work-order creation so creating `v2` never mutates historical or in-flight work orders.
- Full technician field execution lifecycle (`scheduled → assigned → en_route → on_site → in_progress → paused / awaiting_parts / awaiting_approval → completed | canceled`).
- Private work-order evidence attachments (`work_order_evidences`) stored on the private `laravel::storage` disk with strict MIME allowlist, size limit, tenant isolation (`404`), and technician object-level authorization (`403`).

## 2. Requirements

- **FR-008-01:** Users with `Permission::FieldOrdersCreate` can create versioned `ServiceTemplate` definitions (`code`, `name`, `estimated_minutes >= 5`, `checklist_json`) and publish new versions (`POST /service-templates/{id}/version`) that increment `version + 1` and deactivate the prior version without altering existing work orders.
- **FR-008-02:** Creating a work order supports either a tenant `service_template_id` (copying its snapshot into `work_order_checklist_items`) or the built-in default templates (`cctv_install`, `cctv_maintenance`, `network_install`, `generic`), assigning sequential `order_number` (`OS-0001`) atomically inside a transaction.
- **FR-008-03:** Field technicians and operations staff can upload private work-order evidences (`POST /work-orders/{work_order}/evidences`, supporting `image/jpeg`, `image/png`, `image/webp`, `application/pdf` up to 5 MiB) and download them via authenticated tenant-scoped route (`GET /work-orders/{work_order}/evidences/{work_order_evidence}`).
- **FR-008-04:** Field view (`/field`) exposes explicit mobile-first status controls (`Em deslocamento`, `Cheguei ao local`, `Iniciar atendimento`, `Pausar`, `Concluir OS`), idempotent checklist toggling, technical report input, and private photo/file evidence upload.
- **SEC-008-01:** Evidence filenames are rejected on `/`, `\`, or `..` (path traversal). Storage keys are server-generated under `tenants/{org_id}/work-orders/{wo_id}/evidences/...` on the private disk. Downloads return `Cache-Control: private, no-store` and `X-Content-Type-Options: nosniff`.
- **SEC-008-02:** A technician without `FieldOrdersReadAll` receives `403` when attempting to upload or download evidence for an unassigned work order, and any cross-tenant user receives `404`.
- **INV-008-01:** Creating `v2` of a `ServiceTemplate` NEVER alters `work_order_checklist_items` already created from `v1`.
- **NFR-008-01:** Listing work orders batches checklists and evidences in constant query count (zero N+1).

## 3. Acceptance Criteria (Given/When/Then)

- **AC-008-01 (Template Non-Retroactivity):** Given a work order created from template `CFTV-INST` `v1` with 2 checklist items, when a manager publishes `v2` with 4 items, then the existing work order retains its exact 2 checklist items while newly created work orders from `v2` receive all 4 items.
- **AC-008-02 (Private Evidence Authorization):** Given an evidence attached to Technician A's work order in Org 1, when Technician A downloads it, then HTTP `200` streams the bytes with `Cache-Control: private, no-store`; when Technician B in Org 1 requests it, HTTP `403` is returned; when a user in Org 2 requests it, HTTP `404` is returned.
- **AC-008-03 (Evidence Validation):** Given a file with disallowed MIME type (`text/html`, `application/x-executable`) or path traversal filename (`../evil.png`), when uploaded to `/work-orders/{id}/evidences`, then HTTP `422` is returned and nothing is persisted to storage or DB.
