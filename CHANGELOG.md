# Changelog

All notable changes are documented here (Keep a Changelog format). Versions follow the kit's release policy; upgrade guides accompany breaking changes.

## [Unreleased]

### Added
- Identity: native e-mail verification (signed links, notice/resend), anti-enumeration password reset, profile and password change.
- Multi-tenancy: organizations, hashed expiring invitations, member management with last-owner invariant and ownership transfer, session organization switching.
- Billing domain: persisted subscriptions with an explicit state machine, per-plan entitlements and atomic, idempotent per-tenant usage metering; Asaas Pix behind the provider boundary (Stripe pending sandbox credentials).
- Durable workflows: onboarding, trial lifecycle, data export and organization deletion (7-day grace), all on the native engine.
- Queues: scheduled invitation pruning and orphan-file cleanup jobs with retry policies; failed-job inspection for platform admins.
- Storage: private tenant files with signed 5-minute downloads and plan byte limits; audit trail and platform admin with per-user feature-flag management.
- Public API: revocable scoped API keys, signed outgoing webhooks (SSRF-validated), tenant-filtered search, in-app notifications, optional AI gateway with pre-call token metering.
- Realtime: private organization/user channels authorized by membership (Reverb connection required for auth).
- Community/Pro separation via the Cargo `pro` feature: both editions CI-tested; the generated Community package passes its tests standalone.
- Capability showcase (`/features`, `/api/capabilities`) and a Next.js-style docs system (`/docs/{slug}`) generated from one honest catalog.
- Observability: OpenTelemetry feature enabled; deep readiness on stateless routes degrading to 503 JSON when the database is down.
- SDD completion: 30 specs with plans/tasks/acceptance/verification, 12 ADRs, formal data model, OpenAPI contract, structural audit script.
- Verification at scale: 82 Rust tests, Playwright E2E, k6 release benchmarks, backup/restore and chaos drills (Redis, database, worker SIGKILL recovery) recorded in docs/release-checklist.md.
- Official Laravel Rust 0.1.4 skeleton foundation (Laravel CLI 0.3.0) renamed to `laravel-rust-saas-kit`, `saas-kit` CLI (`setup`, `doctor`, `make:module`), Docker Compose local stack and multi-stage non-root Dockerfile.
