# Core-Extension Contract & Bounded Context Ownership

## 1. Regra de Dependência
- **Core (`src/support/{tenancy,authorization,billing,webhooks,ai}`, `src/actions/*`, `src/workflows/*`)** fornece infraestrutura genérica: identidade, sessão, tenancy, entitlements, auditoria, storage, webhooks e AI gateway.
- **Módulos Nexus (`customers`, `quotes`, `work_orders`, `portal` e módulos R2–R6)** dependem do Core por contratos públicos (`TenantContext`, `Permission`, `audit::record`, `Money`, `db::transaction`), nunca o inverso.
- Nenhuma rotina do Core pode importar modelos do domínio Nexus (exceto pontos explícitos de composição como `dashboard.rs` ou `seeders/mod.rs`).

## 2. Ownership de Tabelas por Bounded Context

| Bounded Context | Tabelas (Atuais e Alvo) | Notas de Isolamento |
|---|---|---|
| **Identity & Tenancy (Core)** | `users`, `sessions`, `organizations`, `organization_memberships`, `organization_invitations`, `api_keys`, `audit_logs`, `user_preferences` | Membership obrigatória em toda operação; `active_for_write` proíbe fallback silencioso. |
| **Platform Billing (Core)** | `subscriptions`, `usage_counters`, `usage_records`, `incoming_webhook_events` (provider=`stripe`) | **Nunca** misturar com cobranças das empresas contra seus clientes finais. |
| **Customer Management (CRM)** | `customers`, `customer_contacts`, `service_locations` | Sempre `organization_id`; exclusão protegida por `ON DELETE RESTRICT` quando houver propostas/OS. |
| **Sales** | `quotes`, `quote_items` (+ R2: `leads`, `opportunities`, `catalog_items`, `quote_revisions`) | Moeda explícita + inteiros em minor units + conversão atômica `UNIQUE(quote_id)`. |
| **Field Operations & Scheduling** | `work_orders`, `work_order_checklist_items` (+ R3: `service_templates`, `work_order_evidences`) | Máquina de estados tipada + versionamento otimista + `scheduled_start_at/end_at` UTC + IANA timezone. |
| **Customer Experience (Portal)** | `portal_tokens`, `portal_sessions` (+ R3: `portal_users`) | Sessão totalmente separada da sessão de staff; DTOs externos explícitos sem dados internos/custos. |
| **Assets / Contracts / Maintenance (R4)** | `assets`, `contracts`, `maintenance_plans`, `tickets` | Workflows duráveis com chave de idempotência por ciclo. |
| **Supply Chain & Business Finance (R5)** | `warehouses`, `stock_balances`, `stock_movements`, `stock_reservations`, `receivables`, `payables` | Reservas concorrentes com `FOR UPDATE`; ledger append-only. |
| **Merchant Billing (R5)** | `merchant_payment_accounts`, `merchant_charges`, `merchant_webhook_events` | Credenciais, clientes de gateway, webhooks e reconciliação completamente isolados do Platform Billing. |
