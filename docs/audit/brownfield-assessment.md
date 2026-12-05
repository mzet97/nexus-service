# Brownfield Assessment — Nexus Service (Baseline `27c24dd`)

- **Data da auditoria:** 2026-12-04
- **Commit baseline:** `27c24ddcbf25e0e56a8dc41886d45ab52723860f` (`main`)
- **Branch de recuperação:** `refactor/nexus-v2-recovery` (alterações locais preservadas em `73d5814`)
- **Framework resolvido (`Cargo.lock`):** `laravel-rust 0.1.4`, Rust Edition 2024 (`1.99.1`), Node 24
- **Upstream de referência:** `mzet97/laravel-rust-saas-kit` (HEAD inspecionado: `f7b41fa`, 2026-12-04)

## 1. Baseline de Compilação e Testes (Pré-R0)

| Verificação | Comando | Resultado no Baseline |
|---|---|---|
| Rust format | `cargo fmt --check` | PASS |
| Rust clippy | `cargo clippy --all-targets -- -D warnings` | PASS (0 errors) |
| Rust tests (Full/Pro) | `cargo test --locked` | **100 passed** (37 suites; 97 fundação Kit + 3 Nexus) |
| Rust tests (Community) | `cargo test --no-default-features --locked` | **22 passed** (37 suites) |
| Frontend types | `npm run types:check` | PASS |
| Frontend lint/format | `npm run check` | **FAIL (4 warnings)** — variáveis não usadas em `Dashboard.tsx` (edições locais preservadas) |
| E2E Playwright | `e2e/smoke.spec.ts` | **DESATUALIZADO** — busca copy antiga da landing do SaaS Kit (`Ship your SaaS in Rust`) |

## 2. Classificação Brownfield dos Componentes

| Componente | Escopo / Arquivos | Classificação | Observação |
|---|---|---|---|
| Bootstrap & Middleware | `src/app.rs`, `src/http/middleware/` | **REFACTOR** | `trust_proxies(["*"])` hardcoded; falta `Throttle` por superfície. |
| Auth & Sessions | `src/http/handlers/{auth,passwords,verification}.rs` | **KEEP / REFACTOR** | Funcional; adicionar rate limiting nativo (`Throttle`). |
| Multi-tenancy & RBAC | `src/support/tenancy.rs` | **REFACTOR** | Bom 404-over-403; RBAC stringly-typed (`crm.read/write` genérico) e fallback silencioso em escrita. |
| Metering & Billing Core | `src/actions/metering.rs`, `src/support/billing.rs` | **KEEP** | Padrão exemplar de `transaction_with_attempts` + `lock_for_update()` + `Money` + `SubscriptionStatus`. |
| Stripe Webhooks | `src/http/handlers/stripe_webhooks.rs` | **REFACTOR** | Race + perda de retry em falha após insert de `IncomingWebhookEvent`. |
| Outgoing Webhooks | `src/support/webhooks.rs` | **REFACTOR** | SSRF IPv6 incompleto (`ULA`, `link-local`, `::ffff:`). |
| API Keys & Guard | `src/http/guards.rs`, `src/http/handlers/api_keys.rs` | **REFACTOR** | Endpoints API resolvem `initial_for_user` ignorando `organization_id` da chave. |
| CRM Customers | `src/models/customer.rs`, `src/http/handlers/customers.rs` | **COMPLETE / REFACTOR** | Sem FKs, sem paginação, sem edição/arquivamento, sem página de detalhe. |
| Quotes | `src/models/nexus.rs`, `src/http/handlers/quotes.rs`, `Sales/Quotes.tsx` | **REFACTOR / COMPLETE** | Conversão não atômica, 1 item, centavos manuais, overflow `*`, sem moeda/PDF/versões. |
| Work Orders & Field | `src/http/handlers/work_orders.rs`, `Field/Index.tsx` | **REFACTOR / COMPLETE** | `field`/`report` sem RBAC/filtro técnico, `toggle_item` não idempotente, N+1 checklist, `scheduled_for` string, overwrite `report`, sem PWA real. |
| Customer Portal | `src/http/handlers/portal.rs`, `Portal/Show.tsx` | **REPLACE** | Token previsível (`timestamp-pid`), emissão via `GET` + query string. |
| Dashboard | `src/http/handlers/dashboard.rs`, `Dashboard.tsx` | **REFACTOR** | Checklist dev do kit, `approved_quotes_cents` ignora `converted` e soma em RAM, ~12 queries em série. |
| AppLayout & Navegação | `resources/js/layouts/AppLayout.tsx` | **REPLACE** | Menu plano com itens de desenvolvedor (`API Keys`, `Webhooks`, `AI Playground`, `Platform Admin`). |
| Projects (Exemplo Kit) | `src/models/project.rs`, `src/http/handlers/projects.rs` | **DEFER / ISOLATE** | Remover da navegação Nexus; manter rotas apenas enquanto exigido por testes de fundação do kit. |
| Seeders & Demo | `database/seeders/mod.rs` | **REPLACE** | `demo@example.com` com `is_platform_admin: true` e senha fixa. |
| Landing & HTML Root | `resources/js/pages/Welcome.tsx`, `resources/views/app.html` | **REFACTOR** | `app.html` com branding SaaS Kit; `Welcome.tsx` anuncia módulos não prontos nos planos. |
| CI / Security / Deploy | `.github/workflows/*`, `Dockerfile` | **REFACTOR** | `security.yml` atrasado vs. upstream; `deploy-google-cloud.yml` compartilha secrets GCP do kit; `Dockerfile` não distroless; falta ADR de filas Cloud Run. |
| Documentação & Specs | `README.md`, `PROJECT_STATUS.md`, `docs/known-limitations.md` | **REFACTOR** | Drift documental pós-cópia do kit. |

## 3. Catálogo de Achados Revalidados (`FIND-001` a `FIND-020`)

### FIND-001 — Tokens do Portal previsíveis e vazados em URL via GET (CRÍTICA)
- **Arquivo:** `src/http/handlers/portal.rs:20-26,30-65`, `src/routes/web.rs:66`
- **Evidência:** `random_token()` calcula `SHA256("{timestamp}-{pid}")[..40]`; rota de emissão é `GET /customers/{customer}/portal-token` e devolve `?portal_token={plain}` na URL.
- **Impacto:** Enumeração/força bruta de portais de clientes, CSRF/prefetch rotacionando tokens, vazamento de credencial em logs de proxy/Cloud Run e header `Referer`.
- **Correção (R0):** `laravel::str::random(48)` (CSPRNG SO), `POST` em transação, entrega única via flash/JSON `no-store`, magic link com `expires_at` + `used_at` trocado por `PortalSession` em cookie `HttpOnly`, rate limiting `Throttle`, `Referrer-Policy: no-referrer`, invalidação de tokens legados.
- **Teste de regressão:** `tests/portal_security.rs` (`AC-PORTAL-001`).

### FIND-002 — Falta de autorização e filtro por técnico em `/field` e `/work-orders/{id}/report` (ALTA)
- **Arquivo:** `src/http/handlers/work_orders.rs:71-79,257-260`
- **Evidência:** `field()` e `report()` não checam permissão RBAC e `field()` lista todas as OS do tenant sem filtrar por `assigned_user_id`.
- **Impacto:** Técnico visualiza/opera OS de colegas e usuários sem perfil operacional acessam relatórios técnicos.
- **Correção (R0):** Verificar `Permission::FieldOrdersReadAssigned` / `FieldOrdersReadAll`; restringir `Technician` às próprias OS atribuídas; bloquear alterações em OS concluídas sem `Permission::FieldOrdersReopen`.
- **Teste de regressão:** `tests/field_authorization.rs` (`AC-FIELD-001`, `AC-FIELD-002`, `AC-FIELD-003`).

### FIND-003 — Permissões genéricas (`crm.read`/`crm.write`) usadas em todo o domínio (ALTA)
- **Arquivo:** `src/support/tenancy.rs:67-87`, handlers `customers.rs`, `quotes.rs`, `work_orders.rs`, `portal.rs`
- **Evidência:** Todos os módulos Nexus verificam apenas `crm.read`/`crm.write` via strings soltas.
- **Correção (R0):** Introduzir `src/support/authorization.rs` com `enum Role` + `enum Permission` tipados e matriz explícita; impedir fallback silencioso de tenant em escritas.

### FIND-004 — Conversão `Quote -> WorkOrder` não atômica sob concorrência (ALTA)
- **Arquivo:** `src/http/handlers/quotes.rs:149-187`, `database/migrations/0001_01_01_000023_create_nexus_m1_tables.rs:64`
- **Evidência:** Check `converted_work_order_id.is_some()` fora de transação, sem `FOR UPDATE` e sem `UNIQUE` em `work_orders.quote_id`.
- **Correção (R0):** `db::transaction_with_attempts(3)` + `lock_for_update()` na `Quote` + `UNIQUE(quote_id)` em migration forward-only `000025`.
- **Teste de regressão:** `tests/concurrency_integrity.rs` com `tokio::join!` concorrente real (`AC-SALES-001`).

### FIND-005 — Ausência de Foreign Keys, constraints e checagem de órfãos nas tabelas M1 (ALTA)
- **Arquivo:** `database/migrations/0001_01_01_000022_create_customers_table.rs`, `000023_create_nexus_m1_tables.rs`
- **Evidência:** Apenas `big_integer(...).index()` sem FKs nem `CHECK` constraints; `customers::destroy` gera órfãos.
- **Correção (R0):** Migration forward-only `000025` com saneamento prévio de órfãos + FKs + `CHECK` (`total_cents >= 0`, `quantity >= 1`, `unit_price_cents >= 0`) + índices compostos por tenant.

### FIND-006 — `toggle_item` não idempotente e sem proteção concorrente na conclusão (MÉDIA/ALTA)
- **Arquivo:** `src/http/handlers/work_orders.rs:198-245`
- **Evidência:** `done = !item.done` sem versão/idempotência e `transition("completed")` conta pendentes fora de transação/lock.
- **Correção (R0):** Estado explícito (`completed: bool`, `expected_version`, `operation_id`) com lock no `WorkOrder`; bloquear modificação em OS `completed`/`canceled`; contagem + conclusão dentro da mesma transação com `lock_for_update()`.

### FIND-007 — Orçamento simplificado (1 item, input em centavos, overflow potencial) (MÉDIA)
- **Arquivo:** `src/http/handlers/quotes.rs:19-34,71-72`, `resources/js/pages/Sales/Quotes.tsx:73-96`
- **Evidência:** Multiplicação `quantity as i64 * unit_price_cents.max(0)` sem `checked_mul`; aceita negativos zerando silenciosamente; UI pede centavos.
- **Correção:** Hardening aritmético + rejeição de negativos + coluna `currency` + `MoneyInput` em BRL (R0/R1); editor multi-item com revisões e PDF real em R2.

### FIND-008 — Tela `/field` anunciada como PWA sem infraestrutura PWA (MÉDIA)
- **Arquivo:** `resources/js/layouts/AppLayout.tsx:11`, `public/` (sem `manifest.webmanifest`, sem `sw.js`, sem ícones)
- **Correção:** Remover claim enganosa "PWA" na navegação/landing em R0/R1; implementar Manifest + Service Worker + ícones reais em R3.

### FIND-009 — Conta demonstrativa `demo@example.com` com `is_platform_admin: true` (CRÍTICA)
- **Arquivo:** `database/seeders/mod.rs:85-94`
- **Evidência:** Cria `demo@example.com` com senha fixa e privilégio global `is_platform_admin: true`.
- **Correção (R0):** Definir `is_platform_admin: false`, restringir seeding demo a `APP_ENV != "production" || NEXUS_DEMO_MODE == "true"`, bloquear acesso `/admin` para conta demo (`AC-DEMO-001`).

### FIND-010 — Navegação herdada do SaaS Kit no menu principal (MÉDIA/ALTA)
- **Arquivo:** `resources/js/layouts/AppLayout.tsx:6-22`
- **Correção (R1):** Substituir por `BackofficeLayout` com navegação empresarial agrupada em PT-BR e 5 superfícies independentes.

### FIND-011 — `e2e/smoke.spec.ts` quebrado contra a landing do Nexus (ALTA — CI)
- **Arquivo:** `e2e/smoke.spec.ts:7-8`
- **Correção (R0):** Atualizar e expandir testes Playwright para jornadas reais do Nexus.

### FIND-012 — Documentação e metadados HTML com drift do SaaS Kit (MÉDIA)
- **Arquivo:** `resources/views/app.html:2-13`, `README.md:36-37`, `src/lib.rs:1-6`, `docs/known-limitations.md`, `PROJECT_STATUS.md`
- **Correção (R0):** Alinhar metadados HTML (`lang="pt-BR"`, título/OG Nexus), `README.md`, `src/lib.rs` e documentação de status mantendo a cláusula legal do kit em seção dedicada (passando `scripts/check-licensing.sh`).

### FIND-013 — Divergência de controles de segurança frente ao upstream SaaS Kit (ALTA)
- **Arquivo:** `.github/workflows/security.yml`, `.github/workflows/ci.yml`, `Dockerfile`
- **Evidência:** Upstream `mzet97/laravel-rust-saas-kit` (`f7b41fa`) possui Gitleaks, `cargo-deny`, Semgrep, Trivy, OSV, `actionlint`, `zizmor`, SBOM CycloneDX, SHA pinning e `Dockerfile` distroless (`6fa4bfb`), ausentes no Nexus.
- **Correção (R0):** Sincronizar pipeline de segurança, `deny.toml`, `scripts/check-security-exceptions.py`, `Dockerfile` distroless e rate limiting `Throttle`.

### FIND-014 — `scheduled_for` armazenado como string em `work_orders` (MÉDIA)
- **Arquivo:** `database/migrations/0001_01_01_000023_create_nexus_m1_tables.rs:69`
- **Correção:** Adicionar `scheduled_start_at` (UTC), `scheduled_end_at` (UTC) e `timezone` (IANA) em migration `000025` (R0), mantendo compatibilidade durante a transição para agenda completa (R3).

### FIND-015 — Relatório técnico usa apenas `window.print()` do navegador (MÉDIA)
- **Arquivo:** `src/http/handlers/work_orders.rs:255-282`
- **Correção:** Documentar honestamente como impressão/fallback em R0/R1; implementar geração real de PDF persistido em Rust em R2/R3.

### FIND-016 — Métrica de propostas aprovadas no Dashboard perde propostas convertidas e soma em RAM (MÉDIA)
- **Arquivo:** `src/http/handlers/dashboard.rs:60-64`
- **Evidência:** Filtra apenas `status == "approved"` (ao converter para OS o status vira `converted`, fazendo o valor comercial aprovado sumir do indicador) e traz todas as linhas com `.get()` para somar em Rust.
- **Correção (R0/R1):** Somar propostas `approved` + `converted` via agregação/query paralela (`tokio::try_join!`) e documentar a fórmula.

### FIND-017 (Novo) — Compartilhamento de secrets GCP e Service Account com SaaS Kit + ausência de worker Cloud Run (CRÍTICA)
- **Arquivo:** `.github/workflows/deploy-google-cloud.yml:63-87`
- **Evidência:** Usa `saas-kit-run`, `app-key:latest`, `database-url:latest`, `stripe-*` e `QUEUE_CONNECTION=database` com `min-instances 0`.
- **Correção (R0):** Isolar nomes de Service Account e secrets para `nexus-service-*` no workflow (sem deploy automático) + criar `docs/decisions/adr-014-cloud-run-async-execution.md`.

### FIND-018 (Novo / Kit) — Idempotência de webhooks Stripe perde eventos em falha pós-insert (ALTA)
- **Arquivo:** `src/http/handlers/stripe_webhooks.rs:45-83`
- **Correção (R0):** Deduplicar e processar sob transação com `lock_for_update()`, reprocessando quando `processed_at IS NULL`.

### FIND-019 (Novo / Kit) — SSRF IPv6 incompleto em webhooks de saída (ALTA)
- **Arquivo:** `src/support/webhooks.rs:46-60`
- **Correção (R0):** Bloquear ULA, link-local, multicast e `to_ipv4_mapped()` IPv6.

### FIND-020 (Novo / Nexus) — N+1 checklist em `work_orders_json` e sobrescrita de `WorkOrder.report` (MÉDIA/ALTA)
- **Arquivo:** `src/http/handlers/work_orders.rs:81-107,213-217`
- **Correção (R0):** Batch query + `HashMap` para checklists; preservar `order.report` quando `form.report` for `None`.
