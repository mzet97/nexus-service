# Plan — SPEC-007: Billing & Payment Providers

- **Spec / Status:** SPEC-007 / APPROVED (retroactive for boundary; Stripe slice pending credentials)
- **Approach:** A narrow `PaymentProvider` trait with Stripe first (hosted checkout only), Asaas optional, and a fake provider that self-destructs in production. Money as integer minor units. Rejected: direct card capture (PCI scope), float money, provider types leaking into domain handlers.
- **Surfaces:** `src/support/billing.rs` (Money, catalog, providers), `src/http/handlers/billing.rs` (fake-provider guard), Stripe services under `src/services/` when credentials exist.
- **Test strategy:** domain unit tests (`tests/billing.rs`) + handler-level refusal tests; Stripe contract tests in sandbox at integration time.
- **Blocker:** owner sandbox credentials for Stripe (and Asaas later) — recorded in PROJECT_STATUS, not worked around with invented APIs.
