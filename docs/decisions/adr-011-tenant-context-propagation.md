# ADR-011: Tenant Context Propagation

- **Status:** Accepted (SPEC-004)

**Context.** Cross-tenant leaks usually come from implicit context: a stray id, a global, or a job that forgot its tenant. The context must be explicit and provable at every boundary.

**Decision.** `TenantContext` (organization + role) is resolved from membership and passed explicitly through handlers, actions, jobs and workflows. Session-stored active tenant is re-validated against membership on every resolution. Jobs/workflows receive tenant identity as data (ids), never ambient globals. Cache keys, storage paths and channels are tenant-namespaced when those features land.

**Alternatives.** Trusting a client-sent tenant header/id (prohibited); global mutable tenant state (rejected: concurrency hazards); ORM-level automatic scoping without explicit context (rejected for now: hidden behavior, harder to audit).

**Consequences.** Slightly more verbose handlers in exchange for auditable isolation; cross-tenant tests exercise API, lists and member routes today, expanding per feature (SPEC-025).
