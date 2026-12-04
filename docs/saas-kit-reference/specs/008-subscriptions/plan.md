# Plan — SPEC-008: Subscriptions

- **Spec / Status:** SPEC-008 / APPROVED (retroactive)
- **Approach:** Persist subscriptions with provider ids, drive everything through one explicit state machine (`SubscriptionStatus::can_transition_to`), and resolve the effective plan in one place (`plan_for_organization`). Rejected: storing provider status strings directly (leaks provider semantics into entitlements).
- **Surfaces:** migration 000010, `src/models/subscription.rs`, `src/actions/billing.rs`, `src/http/handlers/billing.rs`.
- **Test strategy:** lifecycle + illegal-transition + upgrade-lifts-limit tests (`tests/subscriptions.rs`, `tests/billing.rs`).
