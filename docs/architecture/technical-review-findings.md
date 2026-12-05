# Revisão Técnica — Separação de Achados (`laravel-rust-saas-kit` vs. `nexus-service`)

- **Data:** 2026-12-04
- **Escopo:** Auditoria arquitetural, de segurança, concorrência, modelagem de dados e performance sobre o estado atual do repositório `nexus-service` (M1 em progresso).
- **Regra de roteamento (Princípio IV — *SaaS Kit First* / `specs/001-saas-kit-integration/spec.md`):**
  - **Achados do Kit (Upstream):** devem ser corrigidos em `mzet97/laravel-rust-saas-kit` (com autorização do owner) e trazidos de volta em merge controlado.
  - **Achados do Nexus Service:** pertencem exclusivamente ao domínio de Field Service Management / M1 e devem ser corrigidos diretamente neste repositório.
  - **Achados de Fronteira:** tocam pontos compartilhados ou drift documental gerado pela cópia/evolução do Nexus sobre a base do kit.

---

## 1. Achados do `laravel-rust-saas-kit` (Upstream / Fundação Herdada)

### [KIT-01] Proteção SSRF incompleta para IPv6 em webhooks de saída
- **Severidade:** Alta (Segurança)
- **Onde:** `src/support/webhooks.rs:46-60`
- **Achado:** `validate_destination()` bloqueia apenas `is_loopback()` e `is_unspecified()` para `IpAddr::V6`. Não bloqueia endereços ULA (`fc00::/7`), link-local (`fe80::/10`) nem IPv4-mapped IPv6 (`::ffff:127.0.0.1`, `::ffff:169.254.169.254`). Além disso, permanece o risco já documentado de *DNS rebinding* após validação.
- **Recomendação:** Normalizar IPv4-mapped IPv6 (`to_ipv4_mapped()`) e aplicar as mesmas regras de bloqueio IPv4; bloquear ULA (`fc00::/7`), link-local (`fe80::/10`) e multicast. Como passo seguinte, resolver DNS antes da conexão e fixar o IP validado no cliente HTTP.

### [KIT-02] Idempotência frágil e perda silenciosa de eventos em webhooks da Stripe
- **Severidade:** Alta (Concorrência / Integridade Financeira)
- **Onde:** `src/http/handlers/stripe_webhooks.rs:45-83`
- **Achado:**
  1. O handler verifica `IncomingWebhookEvent::first_where(event_id)` e depois chama `create!(IncomingWebhookEvent { ... })` **fora de uma transação**. Duas entregas simultâneas do mesmo `event_id` podem correr em paralelo (uma delas batendo no índice `UNIQUE` de `incoming_webhook_events.event_id`, gerando 500 em vez de idempotência limpa).
  2. Como o `IncomingWebhookEvent` é persistido **antes** de `sync_subscription` / `set_status_by_provider_id`, qualquer falha transitória no meio do processamento deixa a linha gravada com `processed_at = NULL`. No retry da Stripe, o `first_where` encontra o registro e devolve `200 { "duplicate": true }`, descartando permanentemente o evento sem reprocessá-lo.
- **Recomendação:** Envolver registro + processamento de estado na mesma transação (ou usar `INSERT ... ON CONFLICT DO NOTHING` + reprocessar somente quando `processed_at IS NULL` sob `SELECT ... FOR UPDATE`).

### [KIT-03] 10 advisories `RUSTSEC` ignorados via pilha transitiva do `laravel-rust 0.1.4`
- **Severidade:** Média (Supply Chain / Dependências)
- **Onde:** `.cargo/audit.toml:1-22`
- **Achado:** 10 advisories (`RUSTSEC-2026-0002` a `RUSTSEC-2026-0441`) são ignorados porque `laravel-rust 0.1.4` puxa transitivamente `rustls 0.21` / `h2 0.3` / `lru 0.12` via `aws-config`. A exposição é mitigada parcialmente porque o TLS de entrada termina no Cloud Run, restando apenas chamadas TLS de saída.
- **Recomendação:** Rastrear atualização do `laravel-rust` no kit upstream e remover `.cargo/audit.toml` assim que `cargo tree -i rustls@0.21.12` estiver vazio.

### [KIT-04] Queries sequenciais no checklist do Dashboard (parte herdada do Kit)
- **Severidade:** Baixa/Média (Performance)
- **Onde:** `src/http/handlers/dashboard.rs:19-44`
- **Achado:** O bloco de *guided checklist* executa 6 `COUNT(*)` sequenciais no banco a cada carregamento de `/dashboard`.
- **Recomendação:** Paralelizar com `tokio::try_join!` ou consolidar em consulta única (`SELECT EXISTS(...)`).

### [KIT-05] Endpoints `/api/v1/*` resolvem sempre `initial_for_user` em vez de escopo de tenant da API Key
- **Severidade:** Média (Multi-tenancy / API)
- **Onde:** `src/http/guards.rs:28-35`, `src/http/handlers/api_keys.rs:31-32,47,88`
- **Achado:** O guard `ApiTokens` autentica uma `ApiKey` (que possui `organization_id`), mas devolve apenas `User`. Handlers da API como `api_keys::index/store/destroy` resolvem `TenantContext::initial_for_user(&user)`, ignorando a organização à qual a chave pertence quando o usuário é membro de múltiplas organizações.
- **Recomendação:** Propagar o `organization_id` vinculado à `ApiKey` autenticada (ou validá-lo explicitamente contra o membership do usuário) no contexto da requisição `/api/v1/*`.

### [KIT-06] `trust_proxies(["*"])` amplo na configuração de middleware
- **Severidade:** Baixa/Média (Segurança de Infra)
- **Onde:** `src/app.rs:24-28`
- **Achado:** Necessário para o Cloud Run, mas aceita `X-Forwarded-*` de qualquer origem. Se o binário for implantado fora de um proxy confiável (ex.: VM/bare-metal exposta), permite spoofing de IP e esquema HTTPS.
- **Recomendação:** Tornar `TRUSTED_PROXIES` configurável por variável de ambiente no kit, com padrão seguro fora de ambientes gerenciados.

---

## 2. Achados do Nexus Service (Projeto Atual / Domínio M1)

### [NX-01] Token do Portal do Cliente gerado sem CSPRNG (previsível)
- **Severidade:** Crítica (Segurança)
- **Onde:** `src/http/handlers/portal.rs:20-26`
- **Achado:** `random_token()` gera o segredo como `SHA256("{timestamp}-{pid}")[..40]`. Timestamp em segundos + PID do processo têm entropia extremamente baixa e são suscetíveis a força bruta por qualquer atacante que estime a janela de emissão do link. O framework já oferece `laravel::str::random(40)` (usado pelo próprio kit em `src/http/handlers/api_keys.rs:52`).
- **Recomendação:** Substituir imediatamente por gerador criptograficamente seguro (`laravel::str::random(48)` ou `getrandom`/CSPRNG com mínimo de 256 bits de entropia) e invalidar/rotacionar tokens já emitidos.

### [NX-02] Emissão/rotação de token do Portal via `GET` com segredo na query string
- **Severidade:** Crítica/Alta (Segurança)
- **Onde:** `src/routes/web.rs:66` e `src/http/handlers/portal.rs:30-65`
- **Achado:**
  1. `GET /customers/{customer}/portal-token` executa mutação destrutiva (deleta tokens existentes e emite um novo), violando idempotência HTTP e ficando exposto a CSRF e pré-carregamento do navegador.
  2. O token em texto puro é retornado via redirect `GET /customers?portal_token={plain}`, vazando em logs do Cloud Run/proxies, histórico do navegador e header `Referer`.
- **Recomendação:** Alterar a rota para `POST /customers/{customer}/portal-token` e entregar o token único via flash de sessão (prop Inertia de leitura única) ou resposta JSON sobre HTTPS com `Cache-Control: no-store`.

### [NX-03] Race condition na conversão `Quote -> WorkOrder` (idempotência não garantida sob concorrência)
- **Severidade:** Alta (Concorrência / Integridade de Negócio)
- **Onde:** `src/http/handlers/quotes.rs:149-187` e `database/migrations/0001_01_01_000023_create_nexus_m1_tables.rs:64`
- **Achado:** O check `if quote.converted_work_order_id.is_some()` ocorre fora de transação, sem `SELECT ... FOR UPDATE` e sem constraint `UNIQUE` em `work_orders.quote_id`. Requisições concorrentes (ex.: duplo clique) podem passar simultaneamente pelo check e criar duas OS para a mesma proposta.
- **Recomendação:** Replicar o padrão de `src/actions/metering.rs:42-97` (`db::transaction_with_attempts` + `lock_for_update()` na linha da `Quote`) e adicionar migration *forward-only* com índice único parcial em `work_orders(quote_id) WHERE quote_id IS NOT NULL`.

### [NX-04] Operações multi-write sem transação nos módulos M1
- **Severidade:** Média/Alta (Consistência de Dados)
- **Onde:**
  - `src/http/handlers/quotes.rs:74-90` (`Quote` + `QuoteItem`)
  - `src/http/handlers/work_orders.rs:121-140` (`WorkOrder` + N `WorkOrderChecklistItem`)
  - `src/http/handlers/portal.rs:40-54` (delete dos tokens antigos + insert do novo; se o insert falhar, o cliente perde acesso)
- **Achado:** Falha intermediária deixa o banco em estado parcialmente gravado.
- **Recomendação:** Envolver cada operação composta em `db::transaction(...)`.

### [NX-05] Ausência de Foreign Keys nas tabelas Nexus M1 (registros órfãos)
- **Severidade:** Média/Alta (Integridade Referencial)
- **Onde:** `database/migrations/0001_01_01_000022_create_customers_table.rs` e `database/migrations/0001_01_01_000023_create_nexus_m1_tables.rs`
- **Achado:** Todas as chaves relacionais (`organization_id`, `customer_id`, `service_location_id`, `quote_id`, `work_order_id`, `assigned_user_id`) são apenas `big_integer(...).index()` sem constraint `FOREIGN KEY`. Excluir um `Customer` (`src/http/handlers/customers.rs:106`) deixa `customer_contacts`, `service_locations`, `quotes`, `work_orders` e `portal_tokens` órfãos.
- **Recomendação:** Adicionar migration *forward-only* com chaves estrangeiras e política explícita (`ON DELETE RESTRICT` para entidades com histórico financeiro/operacional como `quotes`/`work_orders`, e `CASCADE` ou soft-delete onde aplicável).

### [NX-06] Autorização ausente em `/field` e `/work-orders/{id}/report`
- **Severidade:** Média/Alta (Segurança / RBAC)
- **Onde:** `src/http/handlers/work_orders.rs:71-79` (`field`) e `src/http/handlers/work_orders.rs:257-260` (`report`)
- **Achado:** Diferente de `work_orders::index`, os handlers `field` e `report` não checam `tenant.can(...)` — um usuário com papel restrito (ex.: `billing`) consegue visualizar OS e relatórios técnicos.
- **Recomendação:** Exigir verificação explícita de permissão (`tenant.can("work_orders.read")` ou equivalente) em ambos os handlers e cobrir com teste de autorização por papel.

### [NX-07] Overflow aritmético potencial e moeda implícita em `Quote`
- **Severidade:** Média (Integridade Financeira / Rust Safety)
- **Onde:** `src/http/handlers/quotes.rs:71-72` e `src/models/nexus.rs:63-88`
- **Achado:** `quantity as i64 * input.unit_price_cents.max(0)` usa multiplicação não verificada (`*`): causa *panic* em debug e *wrap-around* silencioso em release para entradas extremas. Além disso, `Quote` não persiste `currency` explícita (violando o princípio de moeda explícita seguido em `src/support/billing.rs`).
- **Recomendação:** Usar `checked_mul`, validar teto/piso de `quantity` e `unit_price_cents` no `#[laravel::input]`, e adicionar coluna `currency` (ex.: default `"BRL"` ou configurada pela organização).

### [NX-08] Sobrescrita acidental de `WorkOrder.report` em transições de status
- **Severidade:** Média (Bug Funcional)
- **Onde:** `src/http/handlers/work_orders.rs:213-217`
- **Achado:** `update!(order { status: next, report: form.report.clone() })` sobrescreve `report` em toda transição. Se `form.report` vier `None`, um relatório técnico previamente salvo é apagado.
- **Recomendação:** Preservar `order.report` quando `form.report` for `None` (ex.: `form.report.clone().or_else(|| order.report.clone())`).

### [NX-09] Queries N+1 em `work_orders_json` e listagens sem paginação
- **Severidade:** Média (Performance / Escalabilidade)
- **Onde:** `src/http/handlers/work_orders.rs:81-107`, `src/http/handlers/customers.rs:37-49`, `src/http/handlers/quotes.rs:42-51`
- **Achado:**
  1. `work_orders_json` faz `1` query para todas as OS do tenant + `N` queries (uma por OS) para carregar checklists.
  2. `customers::index`, `quotes::index` e `work_orders::index` executam `.get()` sem paginação/limite.
- **Recomendação:** Carregar checklists em lote por `work_order_id` (ou `organization_id` filtrado pelos IDs da página) e agrupar em `HashMap<i64, Vec<_>>`; introduzir paginação nas listagens.

### [NX-10] Agregação de receita de propostas em memória no Dashboard
- **Severidade:** Baixa/Média (Performance)
- **Onde:** `src/http/handlers/dashboard.rs:60-64`
- **Achado:** `approved_quotes_cents` busca **todas** as linhas de `Quote` aprovadas do tenant com `.get()` e soma `total_cents` em Rust, em vez de delegar `SUM(total_cents)` ao PostgreSQL.
- **Recomendação:** Usar agregação SQL (`SUM`) ou query paralela dedicada.

### [NX-11] Estados de domínio *stringly-typed* em `Quote` e `WorkOrder`
- **Severidade:** Baixa/Média (Manutenibilidade / Rust Idiomático)
- **Onde:** `src/models/nexus.rs:74,134`, `src/http/handlers/quotes.rs:116-123`, `src/http/handlers/work_orders.rs:178-196`
- **Achado:** Ao contrário de `SubscriptionStatus` em `src/support/billing.rs`, as máquinas de estado de `Quote` e `WorkOrder` usam strings literais diretamente nos handlers.
- **Recomendação:** Extrair enums tipados (`QuoteStatus`, `WorkOrderStatus`) com `can_transition_to()` e `TryFrom<&str>` em um módulo de domínio dedicado (ex.: `src/support/` ou `src/domain/`), mantendo os handlers enxutos.

---

## 3. Achados de Fronteira / Compartilhados (Kit ↔ Nexus)

### [SHR-01] Matriz RBAC do Kit reutilizada com `crm.read`/`crm.write` para todo o domínio Nexus
- **Severidade:** Média (Arquitetura / Segurança)
- **Onde:** `src/support/tenancy.rs:67-87`
- **Achado:** `TenantContext::can()` veio do kit com 5 papéis genéricos (`owner`, `admin`, `billing`, `member`, `viewer`) e recebeu `crm.read` / `crm.write` para o M1. Hoje clientes, propostas, OS, checklists e emissão de token do portal usam a mesma permissão `crm.write` — impedindo separar, por exemplo, um **técnico de campo** (que executa OS e checklists) de um **comercial** ou **administrador**.
- **Recomendação:** Manter no kit a abstração extensível de permissões/papéis e definir no Nexus permissões granulares de domínio (`crm.*`, `quotes.*`, `work_orders.*`, `portal.manage`) + papel `technician`.

### [SHR-02] Drift documental pós-cópia do Kit
- **Severidade:** Baixa (Documentação / DX)
- **Onde:** `README.md:36-37`, `docs/known-limitations.md:8-9`, `src/lib.rs:1-6`
- **Achado:**
  - `README.md` ainda instrui `cargo run --bin laravel-rust-saas-kit`, embora o pacote tenha sido renomeado para `nexus-service` em `Cargo.toml`.
  - `docs/known-limitations.md` afirma que Stripe webhooks, AI Gateway, Admin, API keys UI, search e realtime ainda não existem, quando já estão implementados no código herdado.
  - `src/lib.rs` ainda tem doc-comment do SaaS Kit em vez do Nexus Service.
- **Recomendação:** Atualizar `README.md`, `src/lib.rs` e reconciliar `docs/known-limitations.md` com `specs/001-saas-kit-integration/spec.md` (princípio XII: documentação alinhada à evidência real).

---

## 4. Resumo Executivo de Priorização

| Prioridade | ID | Origem | Tema | Ação Principal |
|---|---|---|---|---|
| **P0** | `NX-01` | Nexus | Token do Portal previsível | Trocar por CSPRNG (`laravel::str::random`) e rotacionar |
| **P0** | `NX-02` | Nexus | Mutação via `GET` + token na URL | Mudar para `POST` + flash/JSON `no-store` |
| **P0** | `KIT-02` | Kit (upstream) | Perda/race em Stripe webhooks | Transação + reprocessar se `processed_at IS NULL` |
| **P1** | `NX-03` | Nexus | Race em `Quote -> WorkOrder` | Transação + `FOR UPDATE` + `UNIQUE` parcial |
| **P1** | `KIT-01` | Kit (upstream) | SSRF IPv6 incompleto | Bloquear ULA, link-local e IPv4-mapped IPv6 |
| **P1** | `NX-05` | Nexus | Sem Foreign Keys nas tabelas M1 | Migration forward-only com FKs explícitas |
| **P1** | `NX-06` | Nexus | Falta de RBAC em `/field` e `/report` | Checar permissão + testes por papel |
| **P1** | `NX-04` | Nexus | Multi-writes sem transação | Envolver em `db::transaction` |
| **P1** | `KIT-05` | Kit (upstream) | API Key vs. `initial_for_user` | Respeitar `organization_id` da `ApiKey` |
| **P2** | `NX-07` | Nexus | Overflow + moeda implícita em `Quote` | `checked_mul` + coluna `currency` |
| **P2** | `NX-08` | Nexus | Sobrescrita de `WorkOrder.report` | Preservar valor existente quando `None` |
| **P2** | `NX-09` | Nexus | N+1 e listagens sem paginação | Batch load de checklists + paginação |
| **P2** | `NX-10` / `KIT-04` | Fronteira | Dashboard sequencial + soma em RAM | `try_join!` + `SUM` no SQL |
| **P2** | `SHR-01` | Fronteira | Granularidade RBAC (`technician`, etc.) | Separar permissões por módulo Nexus |
| **P2** | `NX-11` | Nexus | Estados em `String` | Enums tipados de máquina de estados |
| **P2** | `KIT-03` / `KIT-06` / `SHR-02` | Kit / Docs | `audit.toml`, `trust_proxies`, docs drift | Rastrear upgrade framework + alinhar docs |
