# Architecture Decision Records

| ADR | Decision | Status |
|---|---|---|
| 001 | Modular Monolith | Accepted (Constitution III) |
| 002 | Laravel Rust First | Accepted (Constitution II) |
| 003 | Shared DB, Shared Schema, Tenant Discriminator | Accepted for Pro M2; Community stores nullable `organization_id` from day one |
| 004 | PostgreSQL primary | Accepted (skeleton default) |
| 005 | Redis for cache/queue coordination | Accepted (skeleton feature) |
| 006 | React + Inertia | Accepted (skeleton default) |
| 007 | PaymentProvider abstraction (Stripe first, Asaas optional, Fake test-only) | Planned M2/M4 |
| 008 | Native Durable Workflows (no custom engine) | Planned demo M2 |
| 009 | Community/Pro distribution by auditable allowlist; Cargo features are composition, not protection | Accepted |
| 010 | AI Provider Abstraction (optional AI Gateway) | Planned M4 |
| 011 | Tenant Context Propagation (never trust client tenant id) | Accepted (design), M2 implementation |
| 012 | Transactional Outbox for critical events | Planned M3 |

Full records: [ADR-001](adr-001-modular-monolith.md) · [ADR-002](adr-002-laravel-rust-first.md) · [ADR-003](adr-003-shared-schema-tenancy.md) · [ADR-004](adr-004-postgresql.md) · [ADR-005](adr-005-redis.md) · [ADR-006](adr-006-react-inertia.md) · [ADR-007](adr-007-payment-provider-abstraction.md) · [ADR-008](adr-008-durable-workflows.md) · [ADR-009](adr-009-community-pro-distribution.md) · [ADR-010](adr-010-ai-provider-abstraction.md) · [ADR-011](adr-011-tenant-context-propagation.md) · [ADR-012](adr-012-transactional-outbox.md)

- [ADR-013](adr-013-open-source-donation-model.md) — Open Source with Revenue Donation Clause (supersedes ADR-009's edition model)
