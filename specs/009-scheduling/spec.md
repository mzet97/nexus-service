# SPEC-009 — Scheduling & Dispatch with Conflict Detection

**Status:** VERIFIED (R3 — Field Operations, closes `FIND-014`)
**Depends on:** `SPEC-008` (Field Service), `SPEC-032` (Security & RBAC), `SPEC-035` (Transactional Integrity)

## 1. Objective

Provide a real operational dispatch calendar (`GET /scheduling`) and atomic dispatch/reschedule endpoint (`POST /scheduling/work-orders/{work_order}/dispatch`) backed by UTC timestamps (`scheduled_start_at`, `scheduled_end_at`) + IANA `timezone`, with server-side technician overlap conflict detection and audited override governance.

## 2. Requirements

- **FR-009-01:** Dispatch board (`GET /scheduling?date=YYYY-MM-DD&view=day|week`) displays the unassigned work-order queue and scheduled orders grouped by technician in the selected day or 7-day week window.
- **FR-009-02:** Dispatching or rescheduling a work order accepts `assigned_user_id`, `scheduled_start_at` (ISO-8601 / local datetime converted via IANA `timezone` to UTC `Timestamp`), `scheduled_end_at`, `timezone` (validated via Jiff IANA DB), and optional `priority`.
- **FR-009-03:** Server validates `scheduled_end_at > scheduled_start_at`, validates that `assigned_user_id` is a member of the active organization, and executes inside `db::transaction_with_attempts(3)` with row-level locks (`lock_for_update()`).
- **FR-009-04 (Conflict Detection — `FIND-014`):** Any non-terminal (`status NOT IN ('completed', 'canceled')`) work order for the same organization and `assigned_user_id` whose `[scheduled_start_at, scheduled_end_at)` overlaps (`existing.start < new_end && existing.end > new_start`) causes HTTP `409 Conflict` by default.
- **FR-009-05 (Audited Override):** A user holding `Permission::SchedulingReschedule` may explicitly pass `force_override = true` with a non-empty `override_reason` (min 5 chars). The reason is persisted on `work_orders.conflict_override_reason` and an audit event `work_order.dispatched_with_conflict_override` is recorded.
- **SEC-009-01:** Requires `Permission::SchedulingRead` to view `/scheduling`, `Permission::SchedulingAssign` to dispatch/assign, and `Permission::SchedulingReschedule` to reschedule an already scheduled order or override conflicts. Cross-tenant work orders return `404`.
- **INV-009-01:** `scheduled_end_at` is strictly greater than `scheduled_start_at` whenever both are set (enforced both in application validation and DB `CHECK`).

## 3. Acceptance Criteria (Given/When/Then)

- **AC-009-01 (Conflict 409):** Given Technician A has OS #1 scheduled `2026-12-10T09:00:00Z`–`11:00:00Z`, when a dispatcher assigns OS #2 to Technician A for `10:00:00Z`–`12:00:00Z` without override, then HTTP `409` is returned and OS #2 remains unchanged.
- **AC-009-02 (Adjacent Slot Allowed):** Given Technician A has OS #1 `09:00Z`–`11:00Z`, when OS #2 is scheduled `11:00Z`–`13:00Z`, then HTTP `302/303` succeeds because half-open intervals `[start, end)` do not overlap.
- **AC-009-03 (Audited Override):** Given a conflicting slot, when a user with `SchedulingReschedule` submits `force_override = true` and `override_reason = "Emergência contratual cliente VIP"`, then dispatch succeeds, `conflict_override_reason` is persisted, and an audit log entry is recorded; if `override_reason` is empty, HTTP `422` is returned.
- **AC-009-04 (Invalid Window / Timezone):** When `scheduled_end_at <= scheduled_start_at` or `timezone` is not a valid IANA zone, HTTP `422` is returned.
