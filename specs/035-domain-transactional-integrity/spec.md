# SPEC-035 — Domain Transactional Integrity (R0)

Status: `IN_PROGRESS` (R0).

## Requisitos
- **INV-035-01 (`FIND-004`):** Conversão `Quote -> WorkOrder` ocorre dentro de `db::transaction_with_attempts` com `lock_for_update()` na linha da `Quote` e constraint `UNIQUE(quote_id)` em `work_orders`.
- **INV-035-02 (`FIND-005`):** Todas as tabelas Nexus M1 possuem Foreign Keys explícitas (`RESTRICT` para entidades com histórico comercial/operacional), `CHECK` constraints (`total_cents >= 0`, `quantity >= 1`, `unit_price_cents >= 0`) e índices compostos por `organization_id`.
- **INV-035-03 (`FIND-006`):** Atualização de checklist suporta estado explícito idempotente (`completed`, `expected_version`, `operation_id`) sob lock da `WorkOrder`; conclusão da OS verifica itens obrigatórios pendentes na mesma transação com `lock_for_update()`.
- **INV-035-04 (`FIND-007`):** Cálculos monetários usam `checked_mul`/`checked_add`, rejeitam negativos/overflow com `422` e persistem moeda explícita (`currency`, default `"BRL"`).
- **INV-035-05 (`FIND-014` / `FIND-020`):** `WorkOrder` armazena `scheduled_start_at`/`scheduled_end_at` (UTC) + `timezone` (IANA), preserva `report` quando `None` na transição e carrega checklists sem N+1.

## Critérios de Aceitação
- **AC-SALES-001:** Given uma proposta aprovada, When N requisições concorrentes (`tokio::join!`) solicitam conversão, Then exatamente 1 OS é persistida.
- **AC-FIELD-002:** Given uma OS com item obrigatório pendente, When um usuário tenta concluí-la, Then a operação é rejeitada (422).
