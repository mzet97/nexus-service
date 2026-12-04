# Threat Model (STRIDE) — living document, detailed at M5

- **Spoofing:** session fixation, credential stuffing → native auth, throttled login, session regeneration on login, Secure/HttpOnly/SameSite cookies, CSRF protection.
- **Tampering:** webhook forgery/replay, mass assignment → signed webhooks + timestamp + idempotency keys, fill structs (`#[laravel::input(fills = …)]`), typed validation.
- **Repudiation:** sensitive actions without trail → append-only audit logs (actor, tenant, action, resource, correlation ID, outcome; never secrets).
- **Information Disclosure:** IDOR / cross-tenant access / error leakage → tenant-scoped queries, policies, 404-over-403, redacted logs, hashed API keys (full value shown once).
- **Denial of Service:** brute force, quota exhaustion → rate limiting per user/org/IP, concurrent-safe usage metering, upload size/type validation.
- **Elevation of Privilege:** role escalation, SSRF via webhook targets → backend RBAC enforcement, SSRF denylist (loopback, link-local, metadata endpoints, unsafe redirects), path-traversal-safe storage keys.

Controls map to OWASP categories (SQLi via bound typed queries, XSS via Inertia escaping + CSP/security headers, insecure deserialization avoided). LGPD/GDPR: technical controls documented; no automatic legal-compliance claim.

## Per-Module STRIDE (expanded)

| Module | Main threats | Controls in place today | Residual / planned |
|---|---|---|---|
| Identity (003) | Spoofing (credential stuffing, fixation), enumeration | Framework session regeneration, bcrypt, lowercase-unique e-mail, generic credential errors | Login throttling policy, MFA, verification/reset (SPEC-003 tasks) |
| Tenancy/Orgs (004/006) | Information disclosure (IDOR), elevation via role edits | Membership-resolved context, 404-hiding, last-owner invariant, hashed expiring invitations | Slug routing + RLS evaluation |
| Authorization (005) | Elevation of privilege | Backend permission matrix on every mutation, platform/org separation | Custom roles, per-resource policies |
| Billing (007/008/009) | Tampering (state forgery), repudiation, quota races | Explicit state machine, provider boundary, fake forbidden in prod, idempotent metering + audit | Signed webhooks, atomic quota hardening, reconciliation (SPEC-018/025) |
| API (017) | Spoofing (stolen tokens), DoS | SHA-256 token hashes, guard on all v1 routes, consistent errors | Key scopes/rotation, rate-limit headers |
| Admin/Audit (015/016) | Elevation, repudiation gaps | Global flag gate (404), append-only audit with actor/tenant | Auth-event coverage, retention, tamper-evidence |
| Jobs/Workflows (012/013) | Tampering via replay, stuck runs | Idempotent steps/jobs, unique workflow starts, persisted state | Outbox (ADR-012), interruption chaos tests |
| Storage/Search/Realtime (014/019/020) | Disclosure via paths/snippets/channels | Specified controls before implementation (private-by-default, filtered search, private channels) | Implemented with their milestones |
| Distribution (027) | Disclosure of Pro source/secrets | Denylist generator + secret scan, no git history in artifacts | Standalone-compile gate, CI enforcement |

Method: STRIDE per category (Spoofing, Tampering, Repudiation, Information Disclosure, Denial of Service, Elevation of Privilege), reviewed at each release gate (SPEC-025/029). No control is claimed before it exists in code and tests.
