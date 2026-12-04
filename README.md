# Nexus Service

> Manage your service business. Automate your operations. Grow your recurring revenue.

A commercial Field Service Management & business automation platform —
CRM, proposals, contracts, work orders, preventive maintenance,
inventory, finance, customer portal, technician PWA and automations —
built on the [Laravel Rust SaaS Kit](https://github.com/mzet97/laravel-rust-saas-kit)
as its foundation (identity, tenancy, billing, workflows, audit, AI
gateway are reused, not reimplemented). Spec-Driven Development:
start at `.specify/memory/constitution.md`, `specs/` and
`PROJECT_STATUS.md` for what is actually implemented today.

## Editions

| | Community build | Full build |
|---|---|---|
| License | Open source with revenue donation clause (`LICENSE`) | Same license — no paid edition |
| Includes | Auth foundation, dashboard shell, React/Inertia/Tailwind, Projects example, Docker local stack, `saas-kit` CLI | Multi-tenancy, organizations, RBAC, Stripe billing, entitlements, durable workflows, admin, audit, API keys, webhooks |

The project is open source with one rule: in months where revenue from apps built with the kit exceeds US$10,000, you donate 1% of that month's gross revenue to the project (see `COMMERCIAL-LICENSE-FAQ.md`; draft license, legal review pending). No charges are made by this repository.

## Quick Start (Community)

Prerequisites: Rust 1.99+, Node 22/24, Docker.

```bash
# 1. Start local services (in this distrobox environment, prefix with distrobox-host-exec)
docker compose up -d postgres redis minio mailpit

# 2. Configure
cargo run --bin saas-kit -- setup     # creates .env from .env.example
cargo run --bin saas-kit -- doctor    # verifies toolchain, config, DB, Redis, storage

# 3. Migrate and run
cargo run --bin laravel-rust-saas-kit -- migrate
cargo run --bin laravel-rust-saas-kit          # http://127.0.0.1:8000
npm run build                                   # frontend assets (or npm run dev for Vite)
```

Demo: open `/` for the commercial landing page and `/projects` (login required) for the removable Projects example module. Health: `/health/live`, `/health/ready`, framework `/up`.

![Landing](docs/screenshots/landing.png)

![Dashboard with the guided tour](docs/screenshots/dashboard.png)

![Durable workflow runs](docs/screenshots/workflows.png)

## Install the `saas-kit` CLI

Prebuilt binaries for Linux (x86_64, ARM64), macOS (Intel, Apple Silicon) and Windows (x86_64) are attached to every [GitHub Release](https://github.com/mzet97/laravel-rust-saas-kit/releases).

**Linux / macOS (one command):**

```bash
curl -fsSL https://raw.githubusercontent.com/mzet97/laravel-rust-saas-kit/main/scripts/install.sh | sh
```

The installer detects your OS/architecture, downloads the matching `saas-kit-<version>-<target>.tar.gz`, and installs to `~/.local/bin` (override with `SAAS_KIT_INSTALL_DIR`, pin a version with `SAAS_KIT_VERSION=v0.1.0`).

**Windows:** download `saas-kit-<version>-x86_64-pc-windows-msvc.zip` from the release page, unzip, and add the folder to your `PATH`.

**From crates.io (any platform with Rust):**

```bash
cargo install laravel-rust-saas-kit   # installs `saas-kit` (and the app server binary)
```

**Verify:** `saas-kit doctor` inside your project checks the toolchain, config, database, Redis and storage.

## `saas-kit` CLI

- `saas-kit setup` — create `.env` from `.env.example` when missing.
- `saas-kit doctor` — check dependencies, versions, config, database, Redis, and storage; exits non-zero with actionable fixes.
- `saas-kit make:module <Name>` — generate model + handler + SDD spec + test (explicit wiring steps printed; the build never breaks silently).
- `new`, `make:crud`, `make:workflow`, `make:integration`, `upgrade` are specified requirements gated on verified framework capabilities and report their status honestly until implemented.

## Architecture

Modular monolith, single codebase and database. Boundaries: SaaS Core / Community modules / Pro modules / Customer modules / Example modules (Projects) / Framework adapters. Community data upgrades to Pro via forward migrations that create an initial tenant and backfill ownership (backup first; rollback = new forward migration, per framework rules), covered by automated migration tests.

See `docs/architecture/framework-capability-matrix.md`, `docs/security/threat-model.md`, `docs/requirements-traceability.md`, `PROJECT_STATUS.md`, and `ROADMAP.md`.

## Development

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --locked
npm run types:check && npm run check && npm run build
```

Spec-Driven Development: `.specify/memory/constitution.md` governs; specs in `specs/` are detailed Just-in-Time per milestone.

## License

One license for the whole codebase — see `LICENSE` and `COMMERCIAL-LICENSE-FAQ.md` (draft, requires legal review; strictly a fair-code/source-available model, not OSI-approved). Third-party notices: `THIRD_PARTY_NOTICES.md`.
