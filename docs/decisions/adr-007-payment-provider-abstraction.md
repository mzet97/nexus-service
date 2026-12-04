# ADR-007: Payment Provider Abstraction

- **Status:** Accepted (SPEC-007/008)

**Context.** Buyers sell globally (Stripe) and in Brazil (Asaas); embedding one provider's types across handlers would make the kit single-market and hard to test.

**Decision.** A narrow `PaymentProvider` boundary: Stripe first (hosted checkout; the app never touches card data), Asaas optional, and a fake provider for tests/demos that is hard-forbidden in production. Provider states map into the internal subscription state machine; provider ids persist for reconciliation; money is integer minor units with explicit currency.

**Alternatives.** Stripe-only concrete integration (rejected: Brazil market + testability); direct card capture (rejected: PCI scope); confirming payments from browser redirects (prohibited — webhook-driven).

**Consequences.** Billing handlers stay provider-agnostic; provider slices land behind the boundary as credentials/sandboxes become available, with contract tests per provider.
