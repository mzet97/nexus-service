# Plan — SPEC-019: Global Search

- **Spec / Status:** SPEC-019 / APPROVED (API slice)
- **Approach:** Tenant-filtered queries with escaped substring matching (`contains`, which escapes %/_/\\) applied in SQL before any ranking — results, snippets and counts are structurally incapable of including foreign tenants. The native full-text/semantic engine (`#[model(searchable)]`) is evaluated separately; substring search ships first because its isolation story is trivially auditable. Rejected: search-then-filter in memory (count/snippet leaks).
- **Surfaces:** `src/http/handlers/search.rs`, `GET /api/v1/search`.
- **Test strategy:** owner finds own project+file; outsider finds zero of everything; empty query no-op; guest 401 (`tests/search.rs`).
