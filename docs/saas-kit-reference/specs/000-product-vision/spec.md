# SPEC-000: Product Vision

- **ID / Status:** SPEC-000 / SPECIFIED
- **Milestone / Edition:** M0 / Community + Pro

## Context / Problem / Objectives
Developers rebuilding SaaS foundations (auth, tenancy, billing, workflows) waste weeks before product work. Laravel Rust offers typed models, queues, durable workflows, auth, and Inertia in one Rust framework. Objective: a commercial, reusable SaaS foundation — "Build your next SaaS with Rust, without rebuilding the foundations." — comparable in developer experience to established SaaS starters, built natively on Rust, without copying proprietary code, interfaces, or protected assets.

## Scope
Commercial-first from M1: landing page, brand identity, Community vs Pro comparison, pricing page, functional demo, public docs, Early Access interest list, public roadmap, real screenshots, technical SEO/Open Graph. Two editions from one private source: Community (functional single-tenant starter, MIT for original code) and Pro (multi-tenancy, billing, workflows, admin, API, webhooks, audit, AI Gateway).

## Out of Scope
Official Laravel endorsement claims; real charges, external publication, or accepted commercial terms without explicit owner authorization; invasive DRM; mandatory remote license server; a full AI agent framework in v1; microservices.

## Actors
Independent developers, startups, software houses, platform operators (global admin), organization owners/admins/members/viewers, billing managers.

## Requirements
- FR-001: The kit MUST let a buyer start a SaaS without reimplementing auth, authorization, tenancy, billing, entitlements, flags, queues, workflows, notifications, storage, audit, observability, admin, API, webhooks, i18n, security, and infra foundations.
- FR-002: The Community edition MUST be useful without the Pro edition existing.
- FR-003: Community MUST upgrade to Pro without data loss (see SPEC-001 upgrade path).
- NFR-001: No feature may be announced as available before it is implemented and verified.
- SEC-001: No cross-tenant data disclosure; any leak blocks release.

## Acceptance Criteria
- AC-001: Given a new developer, when they follow the short local setup doc, then the Community edition runs locally with no commercial credentials.
- AC-002: Given the public site, when a visitor compares editions, then only VERIFIED features are presented as available; planned features are labeled as roadmap.

## Success Metrics
Time-to-first-screen locally; Early Access signups; Community installs; trial→paid conversion (defined in admin docs, never fabricated).
