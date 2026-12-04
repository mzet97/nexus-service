# ADR-003: Shared Database, Shared Schema, Tenant Discriminator

- **Status:** Accepted (SPEC-004)

**Context.** Multi-tenancy options range from DB-per-tenant to shared schema. Buyers start small and grow; isolation must be provable without operational sprawl.

**Decision.** Shared DB/schema with `organization_id` discriminator. Tenant context is resolved only from membership; client-supplied tenant ids are never trusted. PostgreSQL RLS is an evaluated defense-in-depth (SPEC-004 T-007), never the primary control. Community data uses the same tables with nullable `organization_id` backfilled at Pro upgrade.

**Alternatives.** DB-per-tenant (rejected for v1: provisioning/migration cost per tenant); schema-per-tenant (rejected: same class of cost); RLS-only isolation (rejected: pool/transaction semantics unvalidated on this framework version).

**Consequences.** Every query on tenant data must carry tenant scope — enforced by handler patterns and cross-tenant tests; any leak blocks release.
