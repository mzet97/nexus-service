# Release Checklist (SPEC-029) — executed 2026-12-02

Every item links to evidence produced in this cycle. Anything without
evidence stays unchecked and blocks a Production Ready claim.

## Code & Tests
- [x] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (both editions)
- [x] `cargo test --locked` — 94 tests (Pro), `cargo test --no-default-features` — 22 tests (Community)
- [x] `npm run types:check`, `npm run check`, `npm run build`
- [x] Playwright E2E (2 flows: public pages; register → dashboard → project) — `npm run test:e2e`
- [x] CI covers Rust, frontend, both editions and E2E (`.github/workflows/ci.yml`)

## Security
- [x] Cross-tenant isolation suites (API, lists, members, files, search, channels, notifications)
- [x] Security headers (CSP, Referrer-Policy, Permissions-Policy + framework frame/nosniff)
- [x] `cargo audit` — 0 vulnerabilities (1 allowed yanked-crate warning, transitive)
- [x] `npm audit --omit=dev` — 0 vulnerabilities (unused vgpu deps removed)
- [x] Secret scan on the Community candidate (generator gate)
- [x] Chaos (application level): webhook transient-failure recovery with retry (`tests/chaos.rs`), failed metering consumption rolls back fully, workflow sleep/resume across time travel
- [x] Chaos drill (infra): Redis container stopped live — app stayed healthy (sessions/cache/queue are database-backed in the default config) and recovered on restart
- [x] Chaos drill (DB transient failure): Postgres stopped live — stateless `/api/health/ready` returned degraded 503 JSON, framework `/up` stayed 200, automatic recovery on restart. (Finding fixed in-cycle: the web-group readiness was unreachable behind the database session middleware, so readiness moved to stateless API routes and the Docker healthcheck to `/up`.)
- [x] Chaos drill (worker SIGKILL mid-delivery): queue worker killed during a 10s webhook delivery — delivery stayed pending with the job preserved, the restarted worker redelivered after reservation expiry (`delivered`, attempts recorded once). Drill rows/token removed afterwards
- [ ] Independent penetration review — external, owner decision

## Data & Operations
- [x] Backup/restore drill executed (pg_dump 60K → scratch DB, 27 tables, verified, dropped)
- [x] Migrations forward-only, applied locally (17 migrations)
- [x] k6 benchmarks: debug + release reports in `benchmarks/results/` (light endpoints only)
- [x] SBOM generator (CycloneDX, 729 components) — `scripts/generate-sbom.py`

## Distribution
- [x] Community/Pro separation (Cargo `pro` feature), both editions tested in CI
- [x] Generator candidate + leak scan green
- [x] Physical packaging: generated Community ships without Pro migrations and passes its 21 tests standalone after setup (SPEC-027 T-004)
- [x] Stripe sandbox validation: live hosted Checkout paid with a test card, CLI-forwarded signed webhooks verified/deduped/processed, subscription activated from invoice.paid (specs/007-billing/verification.md)
- [ ] External publication — owner authorization required

## Verdict
NOT Production Ready yet: external publication (owner destination + authorization),
physical packaging and publication remain open. Everything checked
above is reproducible from the linked commands.

## Licensing (fair-code model, ADR-013) — verified 2026-12-02
- [x] Clause consistency (US$10,000 threshold, 1% rate, 30-day window) identical across LICENSE, FAQ, README and ADR-013 — enforced by `scripts/check-licensing.sh` in CI, with a proven negative test.
- [x] No current-license claims from the old MIT/proprietary model in public surfaces (landing footer and Features subtitle corrected).
- [x] License map published in THIRD_PARTY_NOTICES.md (LICENSE = project code; LICENSE.md = upstream skeleton MIT retained; old drafts superseded history).
- [ ] Legal review of the donation clause (enforceability, tax treatment, donation channel + reporting format) — external counsel, owner decision. NOT verified by this checklist.
