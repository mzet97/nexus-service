# Benchmark — 2026-12-02 (local, RELEASE build)

- **Tool:** k6 (`benchmarks/load.js`), 10 VUs, 30s, app served by `target/release/laravel-rust-saas-kit`.
- **Stack:** host loopback, PostgreSQL 17 + Redis via Compose (podman on host), distrobox environment, debug-symbol-free release profile.
- **Results:** 900 requests, 0 failures (0.00%). http_req_duration avg 3.17ms, med 3.55ms, p(90) 5.14ms, p(95) 5.99ms, max 23.61ms. Thresholds (p95 < 200ms, errors < 0.1%) passed.
- **Scope honesty:** unauthenticated lightweight endpoints only (health, landing, version). Authenticated CRUD, multi-tenant queries, jobs/workflows and long-duration memory checks remain for the full SPEC-025 benchmark suite; do not quote these as full-app performance.
