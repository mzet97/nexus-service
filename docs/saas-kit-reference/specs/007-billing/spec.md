# SPEC-007: Billing & Payment Providers

- **ID / Status:** SPEC-007 / IN_PROGRESS (retro-spec from code, 2026-12-02)
- **Milestone / Edition:** M2 / Pro

## Context / Problem / Objectives
Buyers need monetization without card-data liability: a provider boundary, sound money handling and a typed plan catalog. Subscription persistence itself is SPEC-008; metering is SPEC-009.

## Scope
`PaymentProvider` boundary (Stripe planned first, Asaas optional, Fake for tests/demos), `Money` (integer minor units + explicit currency), demo plan catalog, production guard for the fake provider.

## Out of Scope (until sandbox credentials exist)
Hosted checkout sessions, payment webhooks, reconciliation jobs, invoices UI. The app MUST never capture or store card numbers.

## Actors / User Stories
Billing manager (subscribes/cancels), Platform operator (configures provider), Buyer developer (swaps provider).

## Functional Requirements
- FR-001: Money MUST be integer minor units with explicit currency; floats are forbidden for money.
- FR-002: The fake provider MUST be refused when `APP_ENV=production` (subscribe answers 503 until a real provider is configured).
- FR-003: Plan catalog MUST be typed and code-owned (Free/Starter/Professional/Business/Enterprise demos) until a plans UI exists.
- FR-004: Provider-specific states MUST map into the internal state machine (SPEC-008) without losing provider ids needed for reconciliation.
- SEC-001: No secrets in logs or repo; provider keys come from environment only.
- SEC-002: Payments MUST never be confirmed by browser redirect alone (webhook-driven, when implemented).

## Business Rules / Invariants
- BR-001: Yearly price = 10 × monthly (two months free) in the demo catalog until per-plan prices are modeled.

## Acceptance Criteria
- AC-001: Given the fake provider in production env, when subscribe is called, then it is refused. (`tests/billing.rs`, handler 503 path)
- AC-002: Given the catalog, when limits are checked, then Free allows 3 projects and Business is unlimited. (`tests/billing.rs`)

## Dependencies
SPEC-008 (subscriptions), SPEC-009 (entitlements/metering). Stripe/Asaas remain BLOCKED on owner sandbox credentials — recorded, not simulated as done.
