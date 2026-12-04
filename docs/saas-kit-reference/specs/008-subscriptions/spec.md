# SPEC-008: Subscriptions (M2 slice)

- **ID / Status:** SPEC-008 / IN_PROGRESS
- Persisted `subscriptions` (organization FK, plan_slug, status, provider, provider ids unique, period end) with the explicit state machine `trialing → active/past_due/paused/canceled/expired` (+ grace reactivation). Illegal transitions return 422; unknown plans 422.
- API: `GET /v1/billing/subscription`, `POST /v1/billing/subscribe`, `POST /v1/billing/cancel` (requires `billing.manage`). Only the Fake provider runs until Stripe sandbox credentials exist; it is hard-forbidden in production (`APP_ENV=production` → 503). No card data ever touches the app.
- Verified by `tests/subscriptions.rs` (lifecycle, illegal re-cancel, unknown plan, upgrade lifting project limits). Remaining: Stripe hosted checkout/webhooks/reconciliation, trials/dunning workflows.
