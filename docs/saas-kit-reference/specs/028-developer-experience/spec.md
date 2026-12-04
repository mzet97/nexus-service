# SPEC-028: Developer Experience

- **ID / Status:** SPEC-028 / IN_PROGRESS (CLI + docs slices implemented)
- **Milestone / Edition:** M1+ / Community + Pro

## Context / Problem / Objectives
The buyer's first hour decides the product: scripted setup, honest errors, module generators and AI-agent skills that follow the architecture.

## Scope
`saas-kit` CLI (setup/doctor/make:module implemented; new/make:crud/make:workflow/make:integration/upgrade specified), bootstrap/seed/demo data, troubleshooting guides, `.agents/skills` for architecture/Laravel Rust/modules/billing/frontend/testing/security/deployment/SDD, prompt templates for common agent tasks.

## Out of Scope (deferred)
Interactive installers, hosted sandboxes, video material.

## Functional Requirements
- FR-001: A developer MUST run the Community edition locally from a short doc with no commercial credentials.
- FR-002: Generators MUST emit working code + spec + tests + docs and print explicit wiring steps.
- FR-003: Agent skills MUST encode the constitution rules (tenant safety, money, framework-first) with validation criteria and prohibited patterns.
- NFR-001: Demo credentials MUST be clearly local-only and disabled in production builds.

## Acceptance Criteria
- AC-001: Given a clean machine, when the short guide is followed, then the app runs and `saas-kit doctor` passes. (verified locally this project)
- AC-002: Given `saas-kit make:module Widget`, then model/handler/spec/test are generated and the build stays green after printed wiring.

## Dependencies
SPEC-001 foundation. Skills expansion continues per milestone; upgrade command lands with SPEC-027.
