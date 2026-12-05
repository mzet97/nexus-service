# SPEC-011 — Preventive Maintenance Plans & Idempotent Generation

**Status:** VERIFIED (R4 — Recurring Operations)
**Depends on:** `SPEC-006` (Contracts), `SPEC-008` (Field Service), `SPEC-010` (Assets), `SPEC-035` (Transactional Integrity)

## 1. Objective

Automate recurring preventive maintenance schedules per customer/asset/contract with versioned service templates and guaranteed idempotent work-order generation.

## 2. Requirements

- **FR-011-01:** Users with `Permission::PreventiveManage` can create `preventive_plans` (`frequency_days >= 7`, `next_run_on`, optional `asset_id`, `contract_id`, `service_template_id`, `assigned_user_id`).
- **FR-011-02 (Idempotent Generation — `INV-011-01`):** Generating a preventive work order (`POST /preventive/{id}/generate`, `POST /preventive/run-due`, or daily scheduler) runs inside `db::transaction_with_attempts(3)` + `lock_for_update()`, writes `preventive_plan_id` and `preventive_period_key` (the due `YYYY-MM-DD` cycle date) protected by `UNIQUE(preventive_plan_id, preventive_period_key)` in PostgreSQL, copies the linked `ServiceTemplate` checklist snapshot when present, and advances `next_run_on` by `frequency_days`.
- **FR-011-03:** Re-running generation for the same `period_key` NEVER creates a duplicate work order.
- **FR-011-04:** Daily scheduled task in `src/console/mod.rs` invokes due preventive generation across active plans.

## 3. Acceptance Criteria (Given/When/Then)

- **AC-011-01:** Given an active preventive plan due today with a linked `ServiceTemplate`, running generation creates `OS-0001` with the template's checklist items, records `last_generated_on`, and advances `next_run_on` by `frequency_days`.
- **AC-011-02:** Running `run-due` twice in a row creates strictly ONE work order for that cycle (zero duplicates).
