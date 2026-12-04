# Plan — SPEC-003: Identity

- **Spec / Status:** SPEC-003 / APPROVED (retroactive)
- **Approach:** Native session auth exactly as the 0.1.4 docs prescribe (`Auth::attempt`, marked login/home pages, `Authenticated<User>`), registration via `create!(User)` + `auth.login`. Rejected: custom password/session handling (framework already does fixation protection and rehashing).
- **Surfaces:** `src/http/handlers/auth.rs`, `dashboard.rs`, `auth/Login.tsx`, `auth/Register.tsx`, `Dashboard.tsx`, `users.api_token`/`is_platform_admin` migrations.
- **Test strategy:** full HTTP flows in `tests/auth.rs` (register, login, wrong password, guest redirect) with cookies carried between requests.
