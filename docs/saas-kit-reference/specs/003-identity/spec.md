# SPEC-003: Identity

- **ID / Status:** SPEC-003 / IMPLEMENTED (retro-spec from code, 2026-12-02)
- **Milestone / Edition:** M1–M2 / Community + Pro

## Context / Problem / Objectives
Every SaaS needs accounts before anything else. Implement registration, session authentication and account entry points natively, without inventing framework APIs.

## Scope
Register, login, logout, dashboard entry, session guard, bcrypt password hashing, lower-cased unique e-mails, `api_token` hash column (used by SPEC-017), platform-admin flag column (used by SPEC-016).

## Out of Scope (deferred)
E-mail verification *enforcement* (RequireVerifiedEmail gate), MFA TOTP, OAuth social login, session-device management UI, account deletion/data export — specified as future work in this spec's tasks, not implemented. Verification links, password reset and profile/password change are implemented below.

## Actors / User Stories
Guest (registers, logs in), User (reaches dashboard, logs out), API client (bearer token, SPEC-017).

## Functional Requirements
- FR-001: Registration MUST create the user via `create!(User)` (bcrypt), log them in, start the onboarding workflow exactly once, and redirect to the dashboard.
- FR-002: Login MUST use `Auth::attempt` with intended redirect; wrong credentials MUST return to the form as guest with a validation error.
- FR-003: Logout MUST invalidate the session and clear Inertia history.
- FR-004: Guests hitting protected pages MUST be redirected to `/login`; JSON clients receive 401.
- NFR-001: Plain-text passwords MUST never be persisted or logged (`Password`/`PasswordHash` types, `#[serde(skip)]`).
- SEC-001: E-mails MUST be normalized lowercase before uniqueness checks (PostgreSQL case sensitivity).

## Business Rules / Invariants
- BR-001: One account per normalized e-mail (`unique(User::email)` validation).
- BR-002: Session regeneration on login is provided by the framework's `attempt`.

## Acceptance Criteria
- AC-001: Given valid registration data, when the guest registers, then they are authenticated and reach `/dashboard`. (TEST in `tests/auth.rs`)
- AC-002: Given a wrong password, when login is attempted, then the request redirects back and the visitor remains a guest.
- AC-003: Given a guest, when they open `/dashboard`, then they are redirected to `/login`.

## Dependencies / Constraints / Success Metrics
Depends on SPEC-001 foundation (session guard registered in `src/app.rs`). Verified by `tests/auth.rs` (4 tests).
