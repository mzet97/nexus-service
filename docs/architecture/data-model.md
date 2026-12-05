# Data Model (ER) — as migrated (`000000`–`000028`)

Source of truth: `database/migrations/` (strictly forward-only). IDs are `i64` identity keys; timestamps are UTC `Timestamp`; monetary values are integer minor units (`i64`) paired with ISO 4217 `currency` (never stored as floats).

## 1. SaaS Core Entities (Inherited from Laravel Rust SaaS Kit)

- **users** (`id`, `name`, `email` UNIQUE, `email_verified_at?`, `password` hash, `remember_token?`, `api_token?` [SHA-256 hash], `is_platform_admin` bool default `false`, timestamps)
- **organizations** (`id`, `owner_id` FK→`users` CASCADE, `name`, `slug` UNIQUE, timestamps)
- **organization_memberships** (`id`, `organization_id` FK CASCADE, `user_id` FK CASCADE, `role`, `UNIQUE(organization_id, user_id)`)
- **organization_invitations** (`id`, `organization_id` FK CASCADE, `email`, `role`, `token_hash` UNIQUE, `expires_at`, `accepted_at?`)
- **api_keys**, **stored_files**, **app_notifications**, **notification_preferences**, **webhook_endpoints**, **webhook_deliveries**, **ai_provider_configs**, **ai_conversations**, **ai_messages**
- **subscriptions**, **usage_records**, **usage_counters**, **incoming_webhook_events** (Platform Billing — Stripe, strictly isolated from Merchant Billing)
- **audit_logs** (`id`, `organization_id?`, `user_id?`, `action`, `resource_type`, `resource_id?`, timestamps) — append-only.
- **Framework-owned:** `sessions`, `cache`, `cache_locks`, `jobs`, `failed_jobs`, `features`, and the 5 durable workflow tables (`laravel::workflow::tables!()`).

## 2. Nexus Domain Entities (`000022`–`000028`)

### CRM & Commercial Core (`000022`, `000025`, `000026`)
- **customers** (`id`, `organization_id` FK RESTRICT, `name`, `legal_name?`, `kind`, `document?`, `email?`, `phone?`, `status` default `active`, `archived_at?`, `tags?`, `notes?`, timestamps)
- **customer_contacts** (`id`, `organization_id` FK, `customer_id` FK CASCADE, `name`, `email?`, `phone?`, `role?`, timestamps)
- **service_locations** (`id`, `organization_id` FK, `customer_id` FK CASCADE, `label`, `address`, `city?`, timestamps)
- **catalog_items** (`id`, `organization_id` FK RESTRICT, `kind`, `sku?`, `name`, `description?`, `unit`, `cost_cents >= 0`, `price_cents >= 0`, `currency`, `estimated_minutes?`, `track_inventory`, `active`, `UNIQUE(organization_id, sku)`)
- **sales_opportunities** (`id`, `organization_id` FK RESTRICT, `customer_id?` FK, `owner_user_id?` FK, `title`, `lead_name/email/phone?`, `source`, `stage`, `estimated_cents >= 0`, `currency`, `expected_close_date?`, `lost_reason?`, `converted_quote_id?` UNIQUE)
- **quotes** (`id`, `organization_id` FK RESTRICT, `customer_id` FK RESTRICT, `quote_number?`, `service_location_id?` FK, `owner_user_id?` FK, `revision >= 1`, `parent_quote_id?` FK, `title`, `status`, `currency`, `subtotal_cents >= 0`, `discount_cents >= 0`, `cost_total_cents >= 0`, `total_cents >= 0`, `version`, `converted_work_order_id?`, `approved_at?`, `approved_by_user_id?`, `approval_channel?`, `valid_until?`, `payment_terms?`, `execution_deadline?`, `notes?`, `terms?`)
- **quote_items** (`id`, `organization_id` FK, `quote_id` FK CASCADE, `catalog_item_id?` FK, `kind`, `description`, `unit`, `quantity >= 1`, `unit_cost_cents >= 0`, `unit_price_cents >= 0`, `discount_cents >= 0`, `sort_order`)

### Field Service, Scheduling & Portal (`000024`, `000025`, `000027`)
- **service_templates** (`id`, `organization_id` FK RESTRICT, `code`, `name`, `version >= 1`, `estimated_minutes >= 5`, `checklist_json`, `active`, `UNIQUE(organization_id, code, version)`)
- **work_orders** (`id`, `organization_id` FK RESTRICT, `customer_id` FK RESTRICT, `service_location_id?` FK, `quote_id?` FK `UNIQUE(quote_id)`, `service_template_id?` FK, `asset_id?` FK, `contract_id?` FK, `preventive_plan_id?` FK, `preventive_period_key?`, `order_number?`, `priority`, `title`, `status`, `version`, `scheduled_for?`, `scheduled_start_at?` UTC, `scheduled_end_at?` UTC, `timezone` IANA, `conflict_override_reason?`, `assigned_user_id?` FK, `report?`, `started_at?`, `completed_at?`, `UNIQUE(preventive_plan_id, preventive_period_key)`)
- **work_order_checklist_items** (`id`, `organization_id` FK, `work_order_id` FK CASCADE, `label`, `required`, `done`, `version`, `last_operation_id?`)
- **work_order_evidences** (`id`, `organization_id` FK RESTRICT, `work_order_id` FK CASCADE, `uploaded_by_user_id?` FK, `kind`, `caption?`, `filename`, `mime_type`, `size_bytes >= 0`, `storage_key`)
- **portal_tokens** (`id`, `organization_id` FK, `customer_id` FK CASCADE, `token_hash` UNIQUE [SHA-256], `expires_at`, `used_at?`, `revoked_at?`, `scope`, `created_by_user_id?`)
- **portal_sessions** (`id`, `organization_id` FK, `customer_id` FK CASCADE, `token_hash` UNIQUE [SHA-256], `scope`, `expires_at`, `revoked_at?`, `last_seen_at?`)

### Recurring Operations (`000028`)
- **customer_assets** (`id`, `organization_id` FK RESTRICT, `customer_id` FK RESTRICT, `service_location_id?` FK, `asset_tag`, `qr_code` UNIQUE, `category`, `name`, `manufacturer?`, `model?`, `serial_number?`, `installed_at?`, `warranty_until?`, `status`, `notes?`, `UNIQUE(organization_id, asset_tag)`)
- **service_contracts** (`id`, `organization_id` FK RESTRICT, `customer_id` FK RESTRICT, `contract_number`, `title`, `status`, `billing_cycle`, `monthly_value_cents >= 0`, `currency`, `sla_response_hours >= 1`, `sla_resolution_hours >= 1`, `included_visits_per_month >= 0`, `starts_on`, `ends_on?`, `auto_renew`, `notes?`, `UNIQUE(organization_id, contract_number)`)
- **service_tickets** (`id`, `organization_id` FK RESTRICT, `customer_id` FK RESTRICT, `service_location_id?`, `asset_id?`, `contract_id?`, `opened_by_user_id?`, `assigned_user_id?`, `work_order_id?` UNIQUE, `ticket_number`, `title`, `description?`, `priority`, `status`, `sla_response_due_at?`, `sla_resolution_due_at?`, `first_responded_at?`, `resolved_at?`, `version`, `UNIQUE(organization_id, ticket_number)`)
- **preventive_plans** (`id`, `organization_id` FK RESTRICT, `customer_id` FK RESTRICT, `service_location_id?`, `asset_id?`, `contract_id?`, `service_template_id?`, `assigned_user_id?`, `title`, `frequency_days >= 7`, `next_run_on`, `last_generated_on?`, `last_work_order_id?`, `active`)

## 3. Tenancy & Concurrency Invariants

- Every tenant-owned record carries `organization_id`; cross-tenant lookups fail closed with HTTP `404`.
- Critical state mutations (`quotes::convert`, `pipeline::convert_quote`, `scheduling::dispatch`, `work_orders::transition`, `work_orders::toggle_item`, `tickets::escalate`, `preventive::generate_for_plan`, `portal::redeem`, `stripe_webhooks::receive`) run inside `db::transaction_with_attempts(3)` with `lock_for_update()` plus database `UNIQUE`/`CHECK`/FK constraints.
