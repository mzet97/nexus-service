# SPEC-005 — Catálogo, Pipeline Comercial e Orçamentos Multi-Item (R2)

Status: `VERIFIED` (R2).

## Requisitos
- **FR-005-01 (Catálogo):** CRUD de `CatalogItem` (`product` / `service`, `sku`, `name`, `description`, `unit`, `cost_cents`, `price_cents`, `currency`, `estimated_minutes`, `track_inventory`, `active`) com cálculo de margem no servidor.
- **FR-005-02 (Pipeline):** CRUD de `SalesOpportunity` (`lead`, `qualified`, `proposal`, `negotiation`, `won`, `lost`) em Kanban, motivo obrigatório ao mover para `lost`, métricas reais de pipeline (valor em aberto, taxa de conversão `won / (won + lost)`), conversão atômica Lead → Cliente e Oportunidade → Orçamento rascunho.
- **FR-005-03 (Orçamento Multi-Item):** Numeração sequencial por organização (`ORC-0001`), cliente, local de atendimento, múltiplos itens (do catálogo ou personalizados), quantidade, unidade, custo, preço, desconto por item e desconto global, subtotal, total, margem interna, validade, condições de pagamento, prazo de execução, observações e termos.
- **INV-005-01:** Proposta fora de `draft` é imutável (adicionar/remover item ou alterar termos retorna `422`). Alterações posteriores exigem `POST /quotes/{quote}/revise`, gerando nova revisão `draft` com `revision = prev + 1` e `parent_quote_id`.
- **INV-005-02:** Desconto nunca pode exceder o subtotal (`422`); toda aritmética usa `checked_mul` / `checked_add` em centavos inteiros.
- **FR-005-04 (PDF):** Geração real de documento PDF 1.4 em Rust puro (`GET /quotes/{quote}/pdf` interno e `GET /portal/quotes/{quote}/pdf` para o cliente externo — este último sem custos/margens internas e nunca para `draft`).

## Critérios de Aceitação
- **AC-SALES-002:** Given uma proposta `sent` ou `approved`, When tentar adicionar/remover item ou editar condições, Then retorna `422`; When acionar `revise`, Then cria revisão `N+1` em `draft` com cópia integral dos itens mantendo a versão original intacta.
- **AC-SALES-003:** Given uma oportunidade no pipeline, When converter em orçamento duas vezes concorrentemente, Then exatamente 1 orçamento é criado (idempotente).
