# ADR-001: Modular Monolith

- **Status:** Accepted (Constitution III)

**Context.** A starter kit must be deployable by small teams on a VPS, yet structured enough to grow. Microservices would multiply operational cost for every buyer.

**Decision.** One codebase, one database, separate HTTP/queue/scheduler/worker processes from the same artifact. Modules communicate via application services and typed events; no service mesh, Kafka, RabbitMQ or Kubernetes requirement in v1.

**Alternatives.** Microservices (rejected: deployment/ops burden per buyer); layered "clean architecture" everywhere (rejected: speculative abstraction, Principle X).

**Consequences.** Simple deployment and transactions; scaling is vertical/process-level first. Module boundaries must be policed by tests and review instead of network boundaries.
