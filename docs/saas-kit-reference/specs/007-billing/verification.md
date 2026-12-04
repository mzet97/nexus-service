# Verification — SPEC-007

- **Date:** 2026-12-02 (full-suite run)
- **Commands:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked` (42 passed, 20 suites), `npm run types:check`, `npm run check`, `npm run build`
- **Result:** all gates green. tests/billing.rs (4): money, state machine, entitlements, fake-provider production refusal.
- **Residual gaps:** listed as PLANNED/BLOCKED tasks in `tasks.md`; nothing is marked VERIFIED without the evidence above.

## Live Sandbox Validation (2026-12-02)

- Keys validated against the Stripe API (balance 200, test mode) with secrets only in the local .env (git-ignored, never printed).
- App-level: POST /api/v1/billing/subscribe (demo account) created a real Stripe customer and a hosted Checkout session (cs_test_..., status open/unpaid at capture) and persisted the local subscription as provider=stripe, trialing, with the customer attached.
- Finding fixed in-cycle: providers must read credentials through typed config sections (laravel::config().section), because the framework snapshots the environment and does not populate std::env from .env; the subscribe Stripe branch insertion was also completed.
- Not yet exercised: live webhook *delivery* into localhost (needs a public tunnel such as Stripe CLI forwarding with an interactive login). Signature verification, replay tolerance and dedupe are proven by tests/stripe.rs.

## Live Webhook Delivery (2026-12-02)

- Stripe CLI (v1.55.17, logged into the sandbox account) forwarded customer.subscription.*, checkout.session.completed and invoice.* to the local endpoint with the listen signing secret stored only in .env.
- A hosted Checkout session created by the app was paid with the 4242 test card; events arrived, verified, deduplicated and processed (all HTTP 200 in the listen log): customer.subscription.created, checkout.session.completed, invoice.paid.
- Resulting state: the local subscription became active with the Stripe subscription id attached — activation purely webhook-driven, as designed. Earlier trialing rows in the local DB are prior validation attempts in the same test account.
