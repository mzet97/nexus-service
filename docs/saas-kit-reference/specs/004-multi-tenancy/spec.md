# SPEC-004: Multi-Tenancy (M2 slice 1)

- **ID / Status:** SPEC-004 / IN_PROGRESS
- **Model:** Shared Database, Shared Schema, Tenant Discriminator.

## Implemented in this slice
- `organizations` (owner FK, unique slug) and `organization_memberships` (unique org+user, role) with factories.
- `TenantContext::for_user` resolves tenant only via membership; outsiders get `None` (handlers must answer 404, never disclose existence).
- `ensure_initial_organization` Community→Pro upgrade: creates initial org + owner membership and backfills Community projects (`organization_id`), idempotently. Verified by `tests/tenancy.rs` (backfill + cross-tenant hiding).

## Remaining (next slices)
Tenant middleware + slug routing, scoped Projects queries by organization, cache/storage/websocket namespacing, rate limits per org, RLS evaluation, full cross-tenant matrix (API/CRUD/search/files/cache/jobs/workflows/exports/notifications/audit). Any leak blocks release.
