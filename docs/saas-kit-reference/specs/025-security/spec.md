# SPEC-025: Security Hardening

- **ID / Status:** SPEC-025 / SPECIFIED
- **Milestone / Edition:** M5 / Community + Pro

## Context / Problem / Objectives
Before any commercial release, prove the security model end-to-end: full STRIDE per module, security test suites, dependency hygiene and release gates.

## Scope
Full threat model expansion (from the current summary), security headers/CSP/CORS review, rate limiting coverage, upload validation, secret rotation guidance, dependency + image scanning, SBOM, backup encryption guidance, cross-tenant/privilege-escalation/replay/concurrency test suites, chaos basics for auth/billing paths.

## Out of Scope
Penetration-test engagement (external), compliance certifications, automatic LGPD/GDPR compliance claims.

## Functional Requirements
- SEC-001: Any cross-tenant leak found at any gate MUST block the release.
- SEC-002: Critical/high vulnerabilities MUST be fixed or explicitly risk-accepted with owner sign-off recorded.
- SEC-003: Security tests MUST cover webhook replay/forgery, duplicate payment events, quota concurrency, session revocation and unauthorized file access (as those features land).

## Acceptance Criteria
- AC-001: Given the release checklist, when audited, then every gate has linked evidence (test run, scan report) — no checkbox without proof.

## Dependencies
All feature specs; gates feed SPEC-029. Detailed plan at M5 start.
