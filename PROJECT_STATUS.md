# Nexus Service — Project Status

- **Milestone:** M0 — Product Research and Foundation (in progress)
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

## Next (M1 — Commercial MVP)

CRM contacts/locations/pipeline, proposals with idempotent
conversion, work orders + checklists (CCTV template first),
scheduling, technician PWA (online), basic customer portal, PDF
report, Nexus landing + labeled demo data for an electronic-security
company.

## Blockers / honesty

- Nothing VERIFIED beyond the CRM slice above; every other module is
  NOT_STARTED/SPECIFIED per its spec file.
- Carried-over kit limitations are listed in
  `specs/001-saas-kit-integration/spec.md`.
