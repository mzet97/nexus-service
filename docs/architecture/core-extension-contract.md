# Core-Extension Contract & Bounded Context Ownership

## 1. Regra de Dependência
- **Core (`src/support/{tenancy,authorization,billing,webhooks,ai}`, `src/actions/*`, `src/workflows/*`)** fornece infraestrutura genérica: identidade, sessão, tenancy, entitlements, auditoria, storage, webhooks e AI gateway.
- **Módulos Nexus (`customers`, `catalog`, `pipeline`, `quotes`, `contracts`, `scheduling`, `tickets`, `work_orders`, `service_templates`, `preventive`, `assets`, `portal`, `pwa` e módulos R5–R6)** dependem do Core por contratos públicos (`TenantContext`, `Role`, `Permission`, `audit::record`, `Money`, `db::transaction`), nunca o inverso.
- Nenhuma rotina do Core pode importar modelos do domínio Nexus (exceto pontos explícitos de composição como `dashboard.rs`, `console/mod.rs` ou `seeders/mod.rs`).

## 2. Ownership de Tabelas por Bounded Context

| Bounded Context | Tabelas Reais (Migradas) / Alvo | Status | Notas de Isolamento |
|---|---|---|---|
| **Identity & Tenancy (Core)** | `users`, `sessions`, `organizations`, `organization_memberships`, `organization_invitations`, `api_keys`, `audit_logs`, `user_preferences` | `VERIFIED` | Membership obrigatória; `active_for_write` proíbe fallback silencioso. |
| **Platform Billing (Core)** | `subscriptions`, `usage_counters`, `usage_records`, `incoming_webhook_events` (provider=`stripe`) | `VERIFIED` | **Nunca** misturar com cobranças das empresas contra seus clientes finais. |
| **Customer Management (CRM)** | `customers`, `customer_contacts`, `service_locations` | `VERIFIED` (R2) | Sempre `organization_id`; exclusão bloqueada quando há propostas/OS; arquivamento via `archived_at`. |
| **Sales & Catalog** | `catalog_items`, `sales_opportunities`, `quotes`, `quote_items` | `VERIFIED` (R2) | Inteiros em minor units + `currency` + conversão atômica `UNIQUE(quote_id)` e `UNIQUE(converted_quote_id)`. |
| **Field Operations & Scheduling** | `service_templates`, `work_orders`, `work_order_checklist_items`, `work_order_evidences` | `VERIFIED` (R3) | Máquina de estados tipada, `FOR UPDATE` contra conflito `409` de agenda, UTC+IANA, disco privado `laravel::storage`. |
| **Customer Experience (Portal)** | `portal_tokens`, `portal_sessions` | `VERIFIED` (R0–R2) | Sessão totalmente isolada de staff; magic link CSPRNG single-use 15m; PDF externo sem custos internos. |
| **Recurring Operations** | `customer_assets`, `service_contracts`, `service_tickets`, `preventive_plans` | `VERIFIED` (R4) | QR autorizado (`404` cross-tenant), MRR checked, escalonamento atômico `UNIQUE(work_order_id)`, preventiva idempotente `UNIQUE(preventive_plan_id, preventive_period_key)`. |
| **Supply Chain & Business Finance** | `warehouses`, `stock_balances`, `stock_movements`, `stock_reservations`, `receivables`, `payables` | `PLANNED` (R5) | Reservas concorrentes com `FOR UPDATE`; ledger append-only. |
| **Merchant Billing (Asaas)** | `merchant_payment_accounts`, `merchant_charges`, `merchant_webhook_events` | `PLANNED` (R5) | Credenciais, clientes de gateway, webhooks e reconciliação completamente isolados do Platform Billing. |
