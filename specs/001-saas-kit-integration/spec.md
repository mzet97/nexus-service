# SPEC-001 — SaaS Kit Integration

Status: IN_PROGRESS (M0).

## Foundation (verified 2026-12-04)

This repository was created from the Laravel Rust SaaS Kit at its
current `main` (after release v0.1.0), copied file-by-file from tracked
sources (no secrets, no build artifacts). The kit itself is published:
GitHub `mzet97/laravel-rust-saas-kit`, crates.io `laravel-rust-saas-kit`
0.1.0, public demo on Cloud Run.

Reused, implemented and test-covered in the kit (do not reimplement):
Identity & sessions, Organizations/Tenancy (membership-proven, 404
hiding), RBAC (5 roles), Subscriptions & plans, Entitlements & usage
metering (idempotent), Feature Flags, Notifications, Queues, Durable
Workflows, File Storage (signed URLs), Audit Trail, Platform Admin,
Public API + API Keys (hashed, shown once), Outgoing Webhooks (HMAC,
SSRF-validated), Search + Ctrl+K, Realtime, Observability (OTel,
readiness), AI Gateway (BYOK encrypted, metered), i18n (en/pt-BR/es),
Design System tokens, `saas-kit` CLI, SDD skills in `.agents/skills/`.

## Integration rules

- This app is a modular monolith: kit modules and Nexus domain modules
  live in one binary and one database. No network calls to a separate
  kit backend.
- Generic improvements belong upstream in the kit (with the owner's
  authorization); field-service rules stay in Nexus modules
  (`src/modules/` as they are created).
- The two projects version independently. Nexus pins the kit baseline
  in this spec; upgrades are deliberate merges, recorded in CHANGELOG.
- The kit's own specs are archived under `docs/saas-kit-reference/`
  as the capability evidence base; Nexus specs live in `specs/`.

## Known gaps carried over (honest list)

- Upstream token-level AI streaming depends on the provider.
- Webhook DNS-rebinding after validation (kit known limitation).
- 10 RUSTSEC advisories pinned inside laravel-rust 0.1.4's own
  dependency stack, documented in the kit's `.cargo/audit.toml`.
- Broadcasting in production is provider-dependent (local Reverb).
