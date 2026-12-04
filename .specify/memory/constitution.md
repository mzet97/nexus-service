# Nexus Service — Constitution (SDD)

Nexus Service is a commercial Field Service Management & business
automation platform built on the Laravel Rust SaaS Kit. This constitution
governs every spec, task and commit in this repository.

## Principles

I. **Commercial First** — prioritize features that deliver operational
value and can drive acquisition and retention.
II. **Rust First** — backend, business rules, workflows and async
processing in Rust.
III. **Modular Monolith** — one backend application, independent domain
modules, one shared primary database. No microservices in v1.
IV. **SaaS Kit First** — reuse verified generic capabilities of the
Laravel Rust SaaS Kit before building our own. Generic improvements go
back to the kit (with authorization); field-service rules stay here.
V. **Framework First** — prefer native Laravel Rust resources; validate
every API against the installed framework's bundled docs. Never invent
framework APIs.
VI. **Tenant Isolation** — no customer may ever access another
organization's data. Membership-proven tenancy, 404-over-403 hiding,
cross-tenant tests for every new entity.
VII. **Automation First** — recurring processes are evaluated for safe
automation (durable workflows, idempotency, no exactly-once claims
without evidence).
VIII. **Mobile Field Operations** — technicians work from phones and
tablets; the field experience is mobile-first.
IX. **Financial Integrity** — money in integer minor units, traceable,
idempotent, reconciled. Platform Billing (we charge companies) and
Merchant Billing (companies charge their customers) are rigorously
separate contexts: credentials, webhooks, invoices, authorization.
X. **Offline Resilience** — essential field operations are designed for
limited connectivity: controlled outbox, idempotent sync, conflict
detection. Sensitive actions require online.
XI. **AI With Authorization** — AI obeys the same permissions, plan
limits and tenant isolation as users. AI writes start as drafts;
financial/contractual changes require human confirmation.
XII. **Evidence-Based Engineering** — nothing is VERIFIED without
verifiable evidence: spec, acceptance criteria, compiling code, passing
tests, docs. States: NOT_STARTED, SPECIFIED, PLANNED, IN_PROGRESS,
IMPLEMENTED, VERIFIED, BLOCKED, DEFERRED.

## Process

CONSTITUTION → SPECIFY → RESEARCH → CLARIFY → PLAN → CONTRACTS →
TASKS → TEST → IMPLEMENT → VERIFY → DOCUMENT → RELEASE, with
Progressive SDD: the current milestone is specified in full; future
milestones stay at scope level until they approach.

## Commercial honesty

No fabricated customers, testimonials, interviews or metrics. Demo data
is always labeled as demo data. Prices and plan limits are configuration,
never hard-coded commercial hypotheses. Real charges never happen
without explicit authorization; providers run in sandbox in development.
