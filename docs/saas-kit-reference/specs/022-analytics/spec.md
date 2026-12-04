# SPEC-022: Analytics

- **ID / Status:** SPEC-022 / IN_PROGRESS (definitions + live aggregates; revenue metrics await real payments)
- **Milestone / Edition:** M4 / Pro

## Context / Problem / Objectives
Platform operators need honest commercial metrics (growth, trials, revenue proxies) with published definitions — never fabricated numbers.

## Scope
Admin analytics: organizations/users growth, active trials, trial conversion, subscription distribution, failed payments; definitions documented per metric; Pro gating for advanced analytics entitlement (`advanced_analytics.enabled`).

## Out of Scope
Product analytics SDK for buyers' end users, real revenue reporting before real payments exist (SPEC-007), data warehouse exports.

## Functional Requirements
- FR-001: Every metric MUST have a written definition (source tables, window, filters) next to its implementation.
- FR-002: Analytics MUST aggregate without exposing per-tenant data to non-admins; platform-admin only (SPEC-016).
- SEC-001: No production metric may be seeded with fictional values.

## Acceptance Criteria
- AC-001: Given demo data, when the admin opens analytics, then each number can be reproduced by a documented query.

## Dependencies
SPEC-016 admin, SPEC-008 subscriptions, SPEC-009 metering aggregates.
