# SPEC-007 — Service Desk Tickets & SLA Tracking

**Status:** VERIFIED (R4 — Recurring Operations)
**Depends on:** `SPEC-004` (CRM), `SPEC-006` (Contracts), `SPEC-008` (Field Service), `SPEC-010` (Assets)

## 1. Objective

Centralize customer support incidents (`service_tickets`) with automatic SLA deadlines derived from active contracts (or priority defaults), status workflow, and atomic idempotent escalation into field Work Orders.

## 2. Requirements

- **FR-007-01:** Users with `Permission::ServiceDeskManage` can open tickets (`CHM-0001`) linked to a customer, optional location, optional asset, and optional contract.
- **FR-007-02:** On creation, server computes `sla_response_due_at` and `sla_resolution_due_at` in UTC from the linked active contract's SLA hours, or priority defaults (`urgent: 2h/8h`, `high: 4h/16h`, `normal: 8h/48h`, `low: 24h/72h`).
- **FR-007-03 (Atomic Escalation):** `POST /tickets/{id}/escalate` runs inside `db::transaction_with_attempts(3)` + `lock_for_update()` to create at most ONE `WorkOrder` (inheriting `customer_id`, `service_location_id`, `asset_id`, `contract_id`, `priority`, `order_number`), links `ticket.work_order_id`, transitions ticket to `in_progress`, and replays idempotently if invoked twice.
- **FR-007-04:** Ticket transitions (`open -> triaged | in_progress | waiting_customer | resolved | canceled`, etc.) record `first_responded_at` on first staff progression and `resolved_at` on `resolved`.
- **SEC-007-01:** Tenant-scoped (`404` cross-tenant); requires `Permission::ServiceDeskRead` / `ServiceDeskManage`.

## 3. Acceptance Criteria (Given/When/Then)

- **AC-007-01:** Given an active contract with `sla_response_hours = 2` and `sla_resolution_hours = 6`, opening a ticket linked to that contract sets UTC SLA deadlines exactly +2h and +6h from creation.
- **AC-007-02:** Calling `POST /tickets/{id}/escalate` twice creates strictly ONE `WorkOrder` and leaves `ticket.work_order_id` stable.
