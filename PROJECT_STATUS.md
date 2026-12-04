# Nexus Service — Project Status

- **Milestone:** M1 — Commercial MVP (in progress; M0 gate passed: compilable increment, CI green)
- **Foundation:** Laravel Rust SaaS Kit (own repo, release v0.1.0+),
  `laravel-rust 0.1.4`, Rust 1.99.1, Node 24
- **This repo:** `mzet97/nexus-service` (local: `Nexus Service/`)

## Verified today (2026-12-04)

- Repository created from the kit's tracked sources; package renamed
  `nexus-service`; lockfile regenerated.
- Constitution (12 principles), product vision, SaaS Kit integration
  spec (with the honest carried-over gaps), design system spec from the
  approved reference images, 30 spec directories (scope level beyond
  the current milestone, per Progressive SDD).
- Design tokens from SPEC-002 applied (violet accent, Nexus branding in the shell).
- First vertical slice: **CRM Customers** — migration 000022, typed
  model, tenant-scoped handler with RBAC + audit, React page in the app
  shell, cross-tenant test green. Full suite: **98 tests passing**
  (97 kit + 1 CRM), frontend build and lint/types clean.

## M1 progress (2026-12-04)

- Quotes with explicit state machine, server-computed totals in cents,
  and **idempotent conversion** to work orders (tested: converting
  twice yields exactly one work order).
- Work orders with checklist templates (CCTV install/maintenance,
  network, generic); **completion is blocked while required checklist
  items are pending** (tested end-to-end).
- Technician field view `/field`: light, mobile-first, deliberately
  unlike the dark admin (SPEC-002), with checklist toggles and gated
  completion. Online only — offline sync is SPEC-018.
- Customer portal `/portal/<token>`: hashed single-customer token
  (shown once, rotatable), customers approve/reject sent quotes and
  track work orders. Wrong tokens are 404 (tested).
- Suite: **100 tests passing**; screens verified in a real browser.

## Next (M1 remainder)

CRM contacts/locations UI, pipeline, PDF technical report, Nexus
landing + labeled demo data for an electronic-security company,
independent Cloud Run deployment, then the main site's demo redirect.

## Blockers / honesty

- Nothing VERIFIED beyond the CRM slice above; every other module is
  NOT_STARTED/SPECIFIED per its spec file.
- Carried-over kit limitations are listed in
  `specs/001-saas-kit-integration/spec.md`.
