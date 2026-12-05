# Nexus Service — Constitution (Brownfield SDD v2)

Nexus Service is a commercial Field Service Management (FSM), CRM, and
business automation platform built on the Laravel Rust SaaS Kit. This
constitution governs every specification, architecture decision, task,
review, and commit in this repository.

## Principles

I. **Product First** — every feature must solve verifiable operational
   problems for real service businesses. Never build starter-kit
   demonstrations disguised as business software.
II. **Rust First** — backend, domain rules, state machines, workflows,
    and async processing stay in expressive, safe, idiomatic Rust.
III. **Laravel Rust First** — prioritize native `laravel-rust`
     capabilities (`#[model]`, `Valid<T>`, `Throttle`, `#[workflow]`,
     `db::transaction`, `schema()`, `laravel::str::random`). Always
     validate APIs against the installed framework's bundled docs; never
     invent framework APIs.
IV. **SaaS Kit Reuse** — reuse verified generic infrastructure from
    `laravel-rust-saas-kit` (identity, tenancy, platform billing,
    entitlements, workflows, audit, storage, AI gateway). Do not
    maintain unrecorded divergent forks; generic improvements return
    upstream with owner authorization, while field-service rules stay in
    Nexus.
V. **Modular Monolith** — one backend application, one primary
   PostgreSQL database, explicit module boundaries and table ownership.
   No microservices, Kubernetes, Kafka, or RabbitMQ in v1/v2.
VI. **Security by Design** — authentication, typed RBAC + object-level
    authorization, strict tenant isolation (membership-proven,
    404-over-403 hiding, no silent tenant fallback on writes), CSPRNG
    credentials, rate limiting, and secret isolation are mandatory.
VII. **Transactional Integrity** — critical business transitions and
     multi-write operations must preserve invariants under concurrency,
     retries, and partial failures using database transactions, row
     locks (`FOR UPDATE`) or optimistic versioning, foreign keys, check
     constraints, and idempotency keys.
VIII. **Workflow-Oriented Product** — build end-to-end business
      processes (Lead → Quote → Work Order → Execution → Report →
      Billing), not disconnected CRUD tables.
IX. **Professional UX** — build dedicated surfaces for each user profile
    (Marketing Website, Business Backoffice, Technician PWA, Customer
    Portal, Platform Console) governed by a shared design system.
X. **Mobile Field Operations** — field technicians operate on phones and
   tablets in sunlight and variable connectivity; the field surface is
   mobile-first with large touch targets and clear offline/online
   boundaries.
XI. **Evidence-Based Development** — nothing is `VERIFIED` without
    verifiable evidence: spec, acceptance criteria, compiling code in
    both editions, passing automated tests (positive, negative,
    authorization, cross-tenant, concurrency where relevant), visual
    inspection for UI, and updated docs. States: `NOT_STARTED`,
    `SPECIFIED`, `PLANNED`, `IN_PROGRESS`, `IMPLEMENTED`, `VERIFIED`,
    `BLOCKED`, `DEFERRED`.
XII. **Commercial Readiness** — installation, configuration, operations,
     backup/restore, security gates, support, and cost model must be
     documented and reproducible.
XIII. **Cost Awareness** — avoid unnecessary paid infrastructure; prefer
      low-cost Cloud Run + Neon + S3-compatible storage and pure-Rust
      tooling where viable. Never provision paid cloud resources without
      owner authorization.
XIV. **Safe Evolution** — preserve existing data, forward-only
     migrations, backwards compatibility where required, and recovery
     paths. Never rewrite applied migrations or discard owner work.
XV. **No Fake Features** — never ship fabricated metrics, fake buttons,
    mocked production pages, unimplemented features advertised as active
    in pricing plans, or responsive pages falsely claimed as installable
    PWAs or browser print dialogs claimed as persisted PDFs.

## Brownfield SDD Process

`AUDIT → BASELINE → CONSTITUTION → SPECIFY → RESEARCH → PLAN → CONTRACTS → TASKS → TEST → IMPLEMENT → VERIFY → DOCUMENT → RELEASE`

Progressive SDD applies: detail the active release (`R0`–`R7`) in full
before implementation, keeping distant releases at scope level until
they open.

## Commercial & Licensing Boundaries

- **Laravel Rust SaaS Kit** (foundation) and **Nexus Service** (commercial
  SaaS product) are distinct products. Never conflate the kit's
  fair-code/revenue-donation license with Nexus customer subscription
  plans.
- **Platform Billing** (Nexus billing tenant companies) and **Merchant
  Billing** (tenant companies billing their customers) are strictly
  separated in credentials, webhooks, provider customers, invoices, and
  reconciliation.
- Real charges, production deploys, secret rotation, and remote pushes
  never happen without explicit owner authorization.
