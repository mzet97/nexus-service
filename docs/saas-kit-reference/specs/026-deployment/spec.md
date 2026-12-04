# SPEC-026: Deployment

- **ID / Status:** SPEC-026 / SPECIFIED
- **Milestone / Edition:** M5 / Community + Pro

## Context / Problem / Objectives
Buyers must deploy the same artifact anywhere containers run, with safe upgrades and tested recovery.

## Scope
Multi-stage Dockerfile (exists), Compose for development (exists), VPS-with-Docker guide, generic container platforms, Laravel Cloud compatibility check, backup/restore procedures (tested), migration safety on deploy, graceful shutdown, environment/secret management guidance.

## Out of Scope
Kubernetes manifests, vendor-specific IaC, managed-database provisioning.

## Functional Requirements
- FR-001: Production images MUST run non-root with healthchecks and reproducible, locked dependencies.
- FR-002: Backup and restore MUST be executed and timed in a drill before Production Ready claims.
- FR-003: Deploy docs MUST include rollback via forward migrations (framework rule) and pre-upgrade backups.

## Acceptance Criteria
- AC-001: Given a fresh VPS following the guide, when deployed, then the app serves with passing health checks.
- AC-002: Given a backup, when restored into a clean database, then migrations and smoke tests pass.

## Dependencies
SPEC-001 foundation (Dockerfile/Compose exist), SPEC-025 drills.
