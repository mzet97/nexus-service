# Plan — SPEC-018: Webhooks

- **Spec / Status:** SPEC-018 / APPROVED (outgoing slice)
- **Approach:** Endpoints validated by an SSRF denylist before persistence; deliveries recorded first, then sent by a retried job with HMAC-SHA256 signatures over `{timestamp}.{payload}`. Incoming provider webhooks land with the Stripe slice (SPEC-007). Rejected: unsigned deliveries, user URLs without SSRF checks, synchronous delivery in the request path.
- **Surfaces:** migration 000016, `src/models/webhook.rs`, `src/support/webhooks.rs`, `src/actions/webhooks.rs`, `src/jobs/deliver_webhook.rs`, handlers + project.created emission.
- **Test strategy:** SSRF/signature unit tests + fake-HTTP end-to-end delivery (`tests/webhooks.rs`).
- **Residual risk:** DNS rebinding after validation (documented in support module) until resolution pinning exists.
