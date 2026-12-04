# Tasks — SPEC-018: Webhooks

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Endpoint CRUD with SSRF validation + one-time secret | handlers/webhooks.rs | creation rejection test | VERIFIED |
| T-002 | Signed delivery job (HMAC, timestamp, retries, records) | jobs/deliver_webhook.rs | fake-HTTP delivery test | VERIFIED |
| T-003 | Event fan-out (project.created) | actions/webhooks.rs | delivery count/status test | VERIFIED |
| T-004 | Incoming Stripe webhooks (verify, dedupe, replay tolerance) | handlers/stripe_webhooks.rs | tests/stripe.rs | IMPLEMENTED (Asaas incoming with its keys) |
| T-005 | Manual resend + secret rotation UI/API | — | — | PLANNED |
| T-006 | Outbox-backed emission (ADR-012) | — | — | PLANNED |
