# Plan — SPEC-016: Admin Console

- **Spec / Status:** SPEC-016 / APPROVED (retroactive for slice)
- **Approach:** Inertia pages under `/admin`, gated by a global flag checked in every handler (404, not 403, to avoid disclosing the surface). Counts queried live from models — no cached/fabricated metrics. Rejected: a separate admin app (same artifact rule) and org-role-based access (privilege confusion).
- **Surfaces:** `src/http/handlers/admin.rs`, `Admin/Index.tsx`, `Admin/Audit.tsx`, `users.is_platform_admin` (migration 000012).
- **Test strategy:** gate + content tests (`tests/admin.rs`).
