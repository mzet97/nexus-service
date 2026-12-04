# Data Model (ER) — as migrated

Source of truth: `database/migrations/` (forward-only). IDs are `i64` identity keys; timestamps are UTC `Timestamp`. Money is integer minor units (never stored as float).

## Entities & Relationships

- **users** (id, name, email UNIQUE, email_verified_at?, password hash, remember_token?, api_token? [hash only, indexed], is_platform_admin bool default false, timestamps)
  - 1—N **projects** (owner), 1—N **organizations** (owner_id), N—N organizations via **organization_memberships**.
- **organizations** (id, owner_id FK→users CASCADE, name, slug UNIQUE, timestamps)
  - 1—N memberships, invitations, subscriptions, usage_records, usage_counters, projects (nullable FK by value).
- **organization_memberships** (id, organization_id FK CASCADE, user_id FK CASCADE, role default `member`, UNIQUE(organization_id, user_id))
- **organization_invitations** (id, organization_id FK CASCADE, email, role default `member`, token_hash UNIQUE [SHA-256 only], expires_at, accepted_at?, INDEX(organization_id, email))
- **projects** (id, user_id FK→users CASCADE, organization_id? indexed [nullable for Community→Pro backfill], name, description?, status default `active`)
- **subscriptions** (id, organization_id FK CASCADE, plan_slug indexed, status default `trialing`, provider default `fake`, provider_customer_id?, provider_subscription_id? UNIQUE, current_period_end?)
- **usage_records** (id, organization_id FK CASCADE, metric indexed, amount default 1, period `YYYY-MM` indexed, idempotency_key UNIQUE)
- **usage_counters** (id, organization_id FK CASCADE, metric, period, used default 0, UNIQUE(organization_id, metric, period))
- **audit_logs** (id, organization_id? indexed, user_id? indexed, action, resource_type, resource_id?) — append-only by design.
- **features** (framework table: name, scope, value, UNIQUE(name, scope))

Framework-owned: **sessions**, **cache/cache_locks**, **jobs/failed_jobs** (queue), and the five workflow tables created by `laravel::workflow::tables!()` (runs, steps, waits, resumes, inbox) — never hand-edited.

## Tenancy & Uniqueness Rules

- Every tenant-owned row carries `organization_id` (projects keep it nullable only to support the Community upgrade backfill; all Pro writes set it).
- Uniqueness is enforced where duplicates would corrupt state: e-mail, org slug, membership pair, invitation token hash, provider subscription id, usage idempotency key, usage counter triple, feature (name, scope).
- Personal data: users (name/e-mail), audit actor ids. Retention: audit and usage history are retained until SPEC-015/025 retention policies land; invitation rows are pruned by job when expired/unaccepted.
- Concurrency notes: last-owner invariant enforced in application logic (SPEC-006); usage limit check + insert is not one atomic statement (hardening tracked in SPEC-009/025).
