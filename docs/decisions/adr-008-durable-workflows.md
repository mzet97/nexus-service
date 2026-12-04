# ADR-008: Native Durable Workflows

- **Status:** Accepted (SPEC-013)

**Context.** Onboarding, trials, dunning and deletions span days and restarts. Chaining delayed jobs with status columns re-implements a workflow engine badly — and durable workflows are a headline native capability of Laravel Rust.

**Decision.** All long-lived processes use the framework's native workflow engine (`#[workflow]`, persisted steps/sleeps/waits). Steps call idempotent domain actions; exactly-once is never claimed for external effects without a demonstrated mechanism.

**Alternatives.** Job chaining + status columns (rejected: the anti-pattern the engine replaces); external engines such as Temporal (rejected for v1: infrastructure burden per buyer).

**Consequences.** Workflow tables ship in migrations; definitions are versioned carefully once runs exist in production (documented per workflow); interruption behavior is chaos-tested at hardening (SPEC-025).
