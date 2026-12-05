# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.

## This Product: Nexus Service (built on Laravel Rust SaaS Kit)

- Governed by `.specify/memory/constitution.md` (15 principles, Brownfield SDD v2); specs in `specs/` (`000`–`037`, Progressive SDD); recovery tracking in `docs/audit/brownfield-assessment.md` and `docs/audit/recovery-matrix.md`. Never announce unverified features as available.
- Product-first, not a starter-kit demo: never expose developer navigation (`Projects`, `API Keys`, `Webhooks`, `AI Playground`, `Platform Admin`) in the business backoffice primary menu, and never conflate the kit's fair-code license with Nexus Service customer subscription plans.
- Boundaries: SaaS Core (reused from `laravel-rust-saas-kit`, tracked in `docs/architecture/upstream-baseline.md`) vs. Nexus Domain Modules (`docs/architecture/core-extension-contract.md`). Platform Billing (Stripe) and Merchant Billing (Asaas) are strictly isolated contexts.
- Security & Tenancy: typed `Role`/`Permission` in `src/support/authorization.rs`; never trust a client-supplied tenant id; prefer 404 over 403 for cross-tenant existence; use `TenantContext::active_for_write` on writes (no silent tenant fallback); CSPRNG (`laravel::str::random(48)`) for secrets; never emit secrets via `GET` or query strings; demo accounts must never have `is_platform_admin = true`.
- Transactional Integrity & Money: integer minor units (`i64`) + explicit `currency` + `checked_mul`/`checked_add` — never `f64` or silent negative clamping. Critical transitions (`quotes::convert`, `work_orders::transition`, checklist updates, webhook deduplication) must run inside `db::transaction` + `lock_for_update()` with database constraints (FKs, `UNIQUE`, `CHECK`).
- Nexus skills: also load `.agents/skills/nexus-brownfield-sdd`, `nexus-security`, `nexus-domain`, and `nexus-ui-ux` when working on Nexus modules.
- CLI: `cargo run --bin saas-kit -- setup|doctor|make:module <Name>`. Docker in this environment: `distrobox-host-exec docker compose ...`.
