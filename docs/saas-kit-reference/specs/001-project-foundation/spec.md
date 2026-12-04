# SPEC-001: Project Foundation

- **ID / Status:** SPEC-001 / IN_PROGRESS
- **Milestone / Edition:** M0/M1 / Community + Pro

## Context / Problem / Objectives
Foundation on the official Laravel Rust skeleton (validated: Laravel CLI 0.3.0, `laravel-rust 0.1.4`, Rust 1.99, React 19 + Inertia 3 + Tailwind 4, PostgreSQL + Redis features). Preserve skeleton conventions (`src/app.rs`, `src/routes/`, `src/http/handlers/`, `src/models/`, `database/migrations/`); do not impose an incompatible tree.

## Functional Requirements
- FR-001: Bootstrap MUST use the official skeleton; package renamed to `laravel-rust-saas-kit`, `[lib] name = "app"` preserved.
- FR-002: Liveness/readiness endpoints MUST exist (`/up` native plus `/health/live`, `/health/ready`); sensitive observability endpoints MUST be protected.
- FR-003: Local infra MUST run via Docker Compose (app, queue worker, PostgreSQL, Redis, MinIO, Mailpit) with documented `distrobox-host-exec` usage; production image MUST be multi-stage, release build, non-root, with health checks and graceful shutdown.
- FR-004: Extension boundaries MUST separate SaaS Core, Community, Pro, Customer, Example (Projects), and Framework adapters; buyers extend via documented extension points without editing the core.
- FR-005 (Upgrade Path): Community single-tenant data MUST migrate to Pro via compatible forward migrations that create an initial organization/tenant and backfill ownership, with pre-upgrade backup, rollback-when-possible procedure, and automated Community→Pro migration tests. Migrations are forward-only (framework rule); undo means a new forward migration.
- FR-006 (CLI): A `saas-kit` CLI MUST provide `setup`, `doctor`, and `make:module` first; `new`, `make:crud`, `make:workflow`, `make:integration`, `upgrade` are conceptual requirements gated on verified framework capabilities. `doctor` checks dependencies, config, versions, database, Redis, storage, and services. Generators emit functional code + SDD spec + tests + docs.
- NFR-001: Lockfiles (`Cargo.lock`, `package-lock.json`) MUST be versioned; critical deps MUST NOT auto-upgrade without regression.
- SEC-001: Secrets MUST stay out of images, logs, and the Community distribution (no Pro code, secrets, private git history, or proprietary docs).

## Acceptance Criteria
- AC-001: Given a clean checkout, when the developer runs the documented setup, then `cargo check --locked` passes and the app serves `/` and `/health/live`.
- AC-002: Given Community data (users, projects), when the Pro upgrade migrations run, then all rows are preserved under the initial tenant and migration tests pass.
- AC-003: Given `saas-kit doctor` on a misconfigured machine, then it reports each failing check with an actionable fix and exits non-zero.

## Dependencies / Constraints
Laravel Rust 0.1.4 docs bundled in the crate (`docs-path.sh`); APIs verified by minimal compile proofs before definitive use. Docker via `distrobox-host-exec` in this environment; reproducible on Linux and macOS.
