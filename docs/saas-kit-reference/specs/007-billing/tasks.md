# Tasks — SPEC-007: Billing

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Money type + plan catalog | `src/support/billing.rs` | `tests/billing.rs` | VERIFIED |
| T-002 | PaymentProvider boundary + fake production guard | `billing.rs` support/handlers | fake-forbidden test + 503 path | VERIFIED |
| T-003 | Stripe hosted checkout + customer portal | support/stripe.rs, billing::subscribe/portal | tests/stripe.rs checkout contract | IMPLEMENTED (live sandbox run awaits key location) |
| T-004 | Stripe webhooks: signature verify, dedupe, status sync, recovery trigger | handlers/stripe_webhooks.rs, incoming_webhook_events | tests/stripe.rs (4) | IMPLEMENTED (live sandbox run awaits key location) |
| T-005 | Asaas provider (Pix charge via API, config-gated) | support/asaas.rs, billing::asaas_pix | tests/asaas.rs (3) | IMPLEMENTED |
| T-006 | Invoices UI | — | — | PLANNED |
