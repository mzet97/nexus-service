---
name: nexus-domain
description: Guides Nexus Service FSM/CRM domain modeling in Rust: typed state machines, checked money arithmetic, transactions with row locks, foreign keys, and idempotent operations.
---

# Nexus Domain

## Objetivo
Manter invariantes de negócio em Rust puro, com máquinas de estado tipadas e integridade transacional no PostgreSQL.

## Invariantes
- Dinheiro sempre em minor units (`i64`) + `currency` explícita (default `"BRL"`), usando `checked_mul` / `checked_add`; nunca `f64` nem `.max(0)` silencioso em entrada negativa.
- Máquinas de estado (`QuoteStatus`, `WorkOrderStatus`) vivem em `src/support/nexus_domain.rs` como enums tipados com `can_transition_to`.
- Operações críticas multi-write (`quotes::store`, `quotes::convert`, `work_orders::store`, `work_orders::transition`, `set_checklist_item`) executam dentro de `db::transaction` / `db::transaction_with_attempts` + `lock_for_update()`.
- Evitar N+1: carregar relacionamentos em lote (`HashMap`) ou `.with(...)`, sempre com paginação nas listagens.
- Platform Billing (Stripe — Nexus cobra empresas) e Merchant Billing (Asaas — empresas cobram clientes) nunca compartilham credenciais, webhooks ou ledgers.

## Padrões Proibidos
- `toggle` booleano cego sem versão/idempotência em checklists.
- `scheduled_for` como string solta em novos recursos (usar `Timestamp` UTC + timezone IANA).
- Sobrescrever campos opcionais (`report`) com `None` em transições de status.
