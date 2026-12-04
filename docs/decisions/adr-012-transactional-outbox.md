# ADR-012: Transactional Outbox for Critical Events

- **Status:** Accepted as direction (applied when event publication lands with SPEC-011/018)

**Context.** Events that must not be lost (billing, webhooks, notifications) cannot rely on "write row, then publish" — a crash between the two loses or duplicates the event.

**Decision.** Critical cross-module events are written in the same transaction as their state change (outbox rows) and published by workers with idempotent consumers. No global event sourcing; CQRS only selectively with justification.

**Current state.** Audit recording and metering already write atomically with their mutations in-request; the outbox table and publisher land with notifications/webhooks (M3), tracked in SPEC-011/018 tasks.

**Alternatives.** Publish-then-write (rejected: loss window); full event sourcing (rejected: constitution — complexity without a buyer-facing need).

**Consequences.** M3 event features must add the outbox before claiming delivery guarantees; consumers dedupe by event id.
