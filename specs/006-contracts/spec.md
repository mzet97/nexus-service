# SPEC-006 — Recurring Service Contracts & SLA

**Status:** VERIFIED (R4 — Recurring Operations)
**Depends on:** `SPEC-004` (CRM), `SPEC-032` (Security & RBAC), `SPEC-035` (Transactional Integrity)

## 1. Objective

Manage recurring maintenance/support contracts per customer with integer-cent MRR tracking, explicit SLA response/resolution targets, included monthly visits, and controlled lifecycle states.

## 2. Requirements

- **FR-006-01:** Users with `Permission::ContractsManage` can create contracts (`service_contracts`) with sequential `contract_number` (`CTR-0001`), `billing_cycle` (`monthly|quarterly|semiannual|annual`), `monthly_value_cents >= 0`, `currency` (`BRL`), `sla_response_hours >= 1`, `sla_resolution_hours >= sla_response_hours`, and `included_visits_per_month >= 0`.
- **FR-006-02:** Contract lifecycle transitions (`draft -> active | canceled`, `active -> paused | expired | canceled`, `paused -> active | canceled`) are validated server-side and audited.
- **FR-006-03:** `GET /contracts` computes real active MRR using checked integer arithmetic (`checked_add`, zero floats) across `active` contracts of the active tenant.
- **SEC-006-01:** Requires `Permission::ContractsRead` to view and `Permission::ContractsManage` to create/transition. Cross-tenant contracts return `404`.

## 3. Acceptance Criteria (Given/When/Then)

- **AC-006-01:** Given two active contracts of R$ 1.200,00 and R$ 800,00 plus one draft of R$ 500,00, `GET /contracts` reports `active_mrr_cents == 200_000`.
- **AC-006-02:** Submitting `sla_resolution_hours < sla_response_hours` or negative `monthly_value_cents` returns HTTP `422`.
