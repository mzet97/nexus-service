# ADR-004: PostgreSQL as Primary Database

- **Status:** Accepted

**Context.** The framework supports PostgreSQL/MySQL/SQLite from one schema API; the kit needs strong constraints, uniqueness and JSON-capable storage for SaaS data.

**Decision.** PostgreSQL is the primary and reference database (skeleton default `database-postgres`). Migrations stay portable where the schema builder allows; engine-specific SQL branches on `tx.driver()` when unavoidable.

**Alternatives.** MySQL/MariaDB (kept possible via framework portability, not the reference); SQLite for production multi-tenant (rejected: concurrency profile).

**Consequences.** Local/CI stacks run PostgreSQL (Compose + GitHub Actions service); framework tables (sessions/cache/jobs/workflows) live in the same database.
