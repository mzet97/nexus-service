# Benchmark — 2026-12-02 (local, debug build)

- **Tool:** k6 (`benchmarks/load.js`), 10 VUs, 30s, against the locally running app.
- **Build:** debug profile (`cargo build`) — NOT release numbers; re-run with `cargo build --release` before publishing any performance claim.
- **Stack:** app on host loopback, PostgreSQL 17 + Redis via Compose (podman on host), distrobox environment.
- **Results:** 900 requests, 0 failures (0.00%), http_req_duration avg 5.18ms, p(90) 7.63ms, p(95) 8.38ms, max 93.95ms. Thresholds (p95 < 200ms, errors < 0.1%) passed for the health/landing/version mix.
- **Scope honesty:** only unauthenticated lightweight endpoints; authenticated CRUD, multi-tenant queries, jobs and workflows scenarios from the master prompt remain to be measured (SPEC-025).
