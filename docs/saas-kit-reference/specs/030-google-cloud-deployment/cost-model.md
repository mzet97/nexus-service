# SPEC-030 — Cost Model (FinOps)

Verified 2026-12-04 against the owner's account state (billing enabled,
project `rust-saas`). Prices below are the published Cloud Run/Artifact
Registry/Secret Manager list prices for `us-central1`; re-check at
https://cloud.google.com/run/pricing before quoting commercially.
Permanent free tiers are separated from promotional credits — this model
uses **no** promotional credits.

## Free tiers used (permanent, per billing account/month)

- Cloud Run: 180,000 vCPU-seconds, 360,000 GiB-seconds, 2M requests.
- Artifact Registry: 0.5 GB storage.
- Secret Manager: 6 secret versions / 10k access operations.
- Cloud Logging: 50 GiB ingestion.
- Neon PostgreSQL free tier: 0.5 GB storage, compute autosuspend.

## Configuration guardrails

`min-instances 0` (scale to zero), `max-instances 2`, 1 vCPU / 512Mi,
concurrency 40, request-based billing, budget alerts at R$ 5/10/25/50
(budget R$ 50, thresholds 10/20/50/100% — alerts notify; they do **not**
cap or stop billing, which Google does not offer as an automatic hard
stop on this account type).

## Estimates (assumptions: 300 ms average request at 512Mi/1 vCPU)

| Monthly requests | Cloud Run compute | Requests | DB (Neon) | Registry/logs | Estimated total |
|---|---|---|---|---|---|
| 1,000 | inside free tier | inside free tier | free tier | < US$ 0.10 | ~R$ 0 |
| 10,000 | inside free tier | inside free tier | free tier | < US$ 0.25 | ~R$ 0 |
| 100,000 | inside free tier | inside free tier | free tier (watch 0.5 GB) | < US$ 1 | ~R$ 0–5 |
| 1,000,000 | ~90k vCPU-s above free tier ≈ US$ 2–4 | inside free tier | free tier likely exceeded → Neon paid tier decision | US$ 1–3 | ~R$ 15–40 |
| 2,000,000 | ≈ US$ 6–10 | at free-tier edge | paid DB tier | US$ 2–5 | ~R$ 40–80 |
| 10,000,000 | ≈ US$ 45–70 | ≈ US$ 3 above 2M free | paid DB tier mandatory | US$ 5–15 | ~R$ 280–470 |

Numbers are order-of-magnitude planning figures under the stated
assumptions (request duration dominates); they are not a quote. The
first real invoice data point replaces this table's assumptions.

## Cost risks and controls

- A runaway retry loop or bot traffic is the main bill risk at this
  scale: max-instances 2 caps compute blast radius; budget alerts fire
  at R$ 5.
- Image accumulation in Artifact Registry: keep the last 5 tags
  (cleanup documented in the deployment guide).
- Log volume: default retention, no paid observability add-ons.
- Neon autosuspend keeps the demo database at R$ 0 while idle; the
  first request after idle pays a cold-start of a few seconds.
