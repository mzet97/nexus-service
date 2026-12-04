# SPEC-030 — Validation Report (2026-12-04)

| Requirement | Verdict | Evidence |
|---|---|---|
| FR-GCP-001 image builds (backend+frontend, non-root, --locked) | PASS | `podman build` on host (docker build blocked by host crun perms); glibc mismatch caught and fixed (trixie runtime) |
| FR-GCP-002 `0.0.0.0:$PORT`, SIGTERM graceful | PASS | Container on PORT=18080: `Server running at http://0.0.0.0:18080`; stop log "Stopping. Waiting up to 20s for the work in progress." |
| FR-GCP-003 trust_proxies | PASS | `src/app.rs` + framework docs (middleware.md) |
| FR-GCP-004 migrations as job, not at boot | PASS | Cloud Run Job executed in pipeline: "22 migrations ran." (first attempt caught the production `--force` requirement, fixed) |
| FR-GCP-005 secrets in Secret Manager | PASS | `gcloud secrets list`: app-key, database-url (empty), stripe-secret-key, stripe-webhook-secret (test values, never printed) |
| FR-GCP-006 WIF/OIDC, no JSON keys | PASS | Pool/provider created, attribute condition on repo; GitHub variables set |
| FR-GCP-007 Cloud Run shape (0–2, 1CPU/512Mi, conc 40) | PASS | Applied by the deploy workflow; service described live in `us-central1` |
| FR-GCP-008 public URL smoke tests | PASS | https://laravel-rust-saas-kit-owd2wt6pnq-uc.a.run.app — /health/live 200, /api/health/ready `{"status":"ok","database":"up"}`, /, /features, /docs, /login all 200 (verified independently of the pipeline) |
| FR-GCP-009 rollback rehearsed | PASS (mechanism) | Traffic shifted 100% to revision 00002 and back to latest; note revision 00002 predates the APP_URL fix and answers 400 by TrustHosts design — rollback targets must be post-fix revisions |
| NFR-GCP-001 budget alerts R$5/10/25/50 | PASS | Budget R$50 created (10/20/50/100% thresholds) |
| NFR-GCP-002 no local-fs dependency | PASS | DB-backed sessions/cache/queue audit (research.md) |
| SEC-GCP-001 Stripe test-only | PASS | Test keys in Secret Manager; fake provider refused in production (existing boot check) |
| SEC-GCP-002 runtime SA least privilege | PASS | `saas-kit-run` has secretAccessor only on the 4 app secrets (setup.sh) |
| Security workflow (cargo/npm audit) | PASS with documented exceptions | Dependabot PR #1 merged (aws-sdk-s3 1.112); remaining 10 RUSTSEC IDs are pinned inside laravel-rust 0.1.4's own stack — ignored in `.cargo/audit.toml` with justification, `cargo audit` rc=0 |
| App test suite | PASS | 97 Rust tests green locally (explicit DATABASE_URL; local env drift documented, CI unaffected) |

## Deployment record (2026-12-04)

Neon connection string provided by the owner, stored as Secret Manager
`database-url` v1 (never printed). Three pipeline runs: (1) migrations
job cancelled on production confirmation → `--force` fix; (2) service up
but 400s → TrustHosts requires `APP_URL`, pipeline now sets it from
`status.url` before smoke tests; (3) **success** — public URL above,
Neon seeded with the demo account (platform admin, 3 projects).
Deploy again any time: GitHub Actions → Deploy to Google Cloud Run.
