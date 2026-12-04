# ADR-005: Redis for Cache, Queues and Coordination

- **Status:** Accepted

**Context.** Sessions/cache/queues can run on the database, but SaaS workloads need a low-latency shared store for cache, queue coordination and rate-limit-style counters.

**Decision.** Redis (framework `redis` feature, enabled in the skeleton) is the standard companion service in Compose and production guidance. Database drivers remain valid fallbacks for small installs (framework-supported), and tests may use memory/sync drivers via `src/testing.rs` overrides.

**Alternatives.** Database-only (kept as fallback, not the default recommendation); external brokers (rejected, Constitution III).

**Consequences.** Local stack includes Redis with healthchecks; `saas-kit doctor` probes it; queue/cache configuration follows framework env conventions.
