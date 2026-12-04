# SPEC-030 — Google Cloud Production Deployment (Demo/MVP)

Status: In progress. Owner decision (2026-12-04): publish the demo on
Google Cloud Run, project `rust-saas` (billing enabled, `us-central1`
pre-configured in gcloud), database on Neon free tier, target operating
cost R$ 0 inside permanent free tiers. No paid resource may be
provisioned without explicit owner authorization.

## Requirements

| ID | Requirement | Acceptance evidence |
|---|---|---|
| FR-GCP-001 | Production image builds backend + frontend assets, non-root, `--locked` | Local Docker build + boot log |
| FR-GCP-002 | Container listens on `0.0.0.0:$PORT` (fallback 8080), SIGTERM graceful | `docker run -e PORT=18080` + curl + stop test |
| FR-GCP-003 | App trusts the Cloud Run proxy (`trust_proxies(["*"])`, framework-documented) so generated URLs are https | Code + framework docs §middleware |
| FR-GCP-004 | Migrations run as a separate step/job, never concurrently at instance boot | Deploy workflow + Cloud Run Job |
| FR-GCP-005 | Secrets live in Secret Manager; none in image, repo or logs | `gcloud secrets list` + image scan |
| FR-GCP-006 | GitHub deploys via Workload Identity Federation (OIDC), no JSON keys | WIF provider bound to `mzet97/laravel-rust-saas-kit` |
| FR-GCP-007 | Cloud Run service: min 0, max 2, 1 CPU, 512Mi, concurrency 40, request-based, public | `gcloud run services describe` |
| FR-GCP-008 | Public HTTPS URL answers `/health/live` 200 and landing 200 | Smoke tests against `*.run.app` |
| FR-GCP-009 | Rollback = traffic shift to previous revision, documented and rehearsed | Rollback runbook + revision list |
| NFR-GCP-001 | Budget alerts at R$ 5/10/25/50 (alerts are not spending caps) | Budget created via API/console steps |
| NFR-GCP-002 | No persistent local filesystem dependency; sessions/cache/queue stay database-backed (already true) | Code audit in research.md |
| SEC-GCP-001 | Stripe stays in test mode in the demo; fake provider refused in production (already enforced) | Env audit before deploy |
| SEC-GCP-002 | Dedicated runtime service account, least privilege (Secret Accessor on app secrets only) | IAM policy listing |

## Architecture (summary)

GitHub Actions (OIDC) → Artifact Registry image → Cloud Run Job
(migrations against Neon) → Cloud Run service (public, scale-to-zero) →
Neon PostgreSQL (free) over TLS. Workers/scheduler classification and the
region/cost reasoning live in `research.md` and `cost-model.md` in this
directory; operational steps in `docs/deployment/` (PT-BR guide +
runbooks).

## Out of scope

Custom domain, Cloud SQL (paid), GKE, Redis/Memorystore, load balancer,
automatic production deploys on push (manual dispatch first), real Stripe
charges.
