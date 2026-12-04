# SPEC-018: Webhooks

- **ID / Status:** SPEC-018 / SPECIFIED
- **Milestone / Edition:** M3 / Pro

## Context / Problem / Objectives
Integrations need trustworthy event delivery both ways: provider webhooks in, product webhooks out, without replay or SSRF holes.

## Scope
Incoming: Stripe/Asaas (with SPEC-007/008) signature verification, dedupe, out-of-order handling. Outgoing: endpoint management, signed deliveries (timestamp + HMAC), replay protection, retries with backoff, delivery history, manual resend, secret rotation, contract versioning.

## Out of Scope
Webhook marketplace, per-event payload customization UI.

## Actors / User Stories
Org admin (manages endpoints), External system (receives events), Provider (sends payment events).

## Functional Requirements
- FR-001: Incoming webhooks MUST verify signatures before any state change and MUST be idempotent.
- FR-002: Outgoing deliveries MUST be signed, timestamped and retried with backoff; every attempt is recorded.
- SEC-001: Destinations MUST be SSRF-protected (no loopback/link-local/metadata targets, unsafe redirects rejected).
- SEC-002: Webhook secrets MUST be rotatable and never logged; payloads are redacted in logs.

## Acceptance Criteria
- AC-001: Given a forged or replayed provider webhook, when received, then it is rejected and no subscription state changes.
- AC-002: Given an org event, when delivered, then the receiver can verify the signature and duplicates are detectable.

## Dependencies
SPEC-007/008 payments, SPEC-012 jobs for delivery. Contract drafts land in `contracts/` at M3 start.
