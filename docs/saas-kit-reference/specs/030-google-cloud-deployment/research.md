# SPEC-030 — Research & Decisions

## Framework contract (proven from the installed laravel-rust 0.1.4 docs)

- `docs/deployment.md`: server listens on `127.0.0.1:8000` by default;
  containers set `SERVER_HOST=0.0.0.0` and `SERVER_PORT`. The framework
  does **not** read Cloud Run's `PORT` itself (that behavior is documented
  only for Laravel Cloud), so the container entrypoint maps
  `SERVER_PORT=${PORT:-8080}` and `SERVER_HOST=0.0.0.0`.
- Graceful shutdown is native: SIGTERM stops accepting connections,
  in-flight requests finish, `SERVER_SHUTDOWN_TIMEOUT` defaults to 20s —
  shorter than Cloud Run's termination grace.
- `docs/middleware.md`: `middleware.trust_proxies(["*"])` is the
  documented choice when the load balancer address is unknown (Cloud Run
  terminates TLS and forwards `X-Forwarded-*`); without it generated URLs
  are http and `request.ip()` is the proxy.
- Health: framework `/up` plus this app's `/health/live` (liveness) and
  `/api/health/ready` (readiness, degrades to 503 JSON when the DB is
  unreachable).

## Current-state audit (2026-12-04)

- Sessions, cache, queue: database-backed (`SESSION_DRIVER=database`,
  `CACHE_STORE=database`, `QUEUE_CONNECTION=database`) — multi-instance
  safe by construction, no Redis required. Storage: S3-compatible disk
  (MinIO local; GCS/S3 by configuration). Files never depend on the local
  filesystem in production paths.
- Workers: `queue:work` processes database-queue jobs (invitation mail,
  webhook delivery, prunes) and durable workflows sleep in
  `workflow_runs`. On Cloud Run request-based billing there is no
  permanent worker: classification — (a) request-path jobs stay queued in
  the database and are drained by a scheduled Cloud Run Job running
  `queue:work --stop-when-empty`-style batches (SPEC-012 semantics are
  idempotent); (b) durable workflow sleeps wake via the same job on a
  Cloud Scheduler tick; (c) nothing in the demo is long-running or
  streaming-critical. Broadcasting (Reverb) stays local-only; production
  broadcasting was already documented as provider-dependent.
- Integrations: Stripe test-mode only for the demo; providers read typed
  config sections; the fake payment provider is refused at boot when
  `APP_ENV=production` (existing enforcement, re-verified at deploy).

## GCP account facts (verified with gcloud)

- Authenticated account with project `rust-saas`, billing enabled,
  `run/artifactregistry/secretmanager/logging/storage` APIs enabled,
  region pre-set to `us-central1`. No Cloud Run services, Artifact
  Registry repositories or secrets exist yet.

## Decisions

- **ADR-GCP-1 Region `us-central1`**: matches the owner's gcloud
  configuration, has the broadest Cloud Run free-tier coverage and the
  lowest latency among free-tier-strong regions for a demo whose first
  audience arrives via the US-hosted Neon free region. `southamerica-east1`
  (São Paulo) would cut Brazilian latency but its Cloud Run pricing/free
  allocation differs; revisit when real Brazilian traffic exists. DB and
  service stay in the same continental region to keep query latency low.
- **ADR-GCP-2 Database Neon free**: Cloud SQL has no permanent free tier
  adequate for an always-available demo; the owner chose Neon. TLS
  (`sslmode=require`), pooled connection string, connection ceiling sized
  for `max_instances: 2`.
- **ADR-GCP-3 Migrations as Cloud Run Job**: never at instance boot
  (concurrent instances would race); the deploy pipeline runs the job to
  completion before shifting traffic.
- **ADR-GCP-4 Manual deploy first**: `workflow_dispatch` until the full
  pipeline (build → migrate → deploy → smoke) is proven; automatic
  main-branch deploys are a later, separate opt-in.
