# Nexus Service — Project Status

- **Programa ativo:** Nexus Service V2 — Brownfield SDD Recovery (`refactor/nexus-v2-recovery`)
- **Milestone atual:** **R0 VERIFIED** · **R1 VERIFIED** · **R2 VERIFIED** · **R3 VERIFIED** · **R4 (Recurring Operations) VERIFIED** · Próximo: **R5 (Financial & Inventory)**
- **Fundação:** Laravel Rust SaaS Kit (upstream sincronizado `f7b41fa`, 2026-12-04), `laravel-rust 0.1.4`, Rust 1.99.1, Node 24
- **Repositório:** `mzet97/nexus-service` (local: `Nexus Service/`)
- **Deploy público ativo:** `https://nexus-service-owd2wt6pnq-uc.a.run.app` · Revisão **`nexus-service-00006-65c`** · Run GitHub Actions `47489673177` (`success`, `nexus-service-run@rust-saas.iam.gserviceaccount.com`, `nexus-*` secrets dedicados, `demo_mode=false`)

## Evidências Verificadas (2026-12-05)

### Separação Honesta da Cobertura de Testes
- **Foundation tests (herdados do Kit):** 97 passando (Pro) / 22 passando (Community)
- **Nexus domain, security, concurrency, field & recurring tests:** 33 testes dedicados (`tests/recurring_operations.rs`, `tests/field_operations.rs`, `tests/commercial_core.rs`, `tests/portal_security.rs`, `tests/field_authorization.rs`, `tests/concurrency_integrity.rs`, `tests/quotes_work_orders.rs`, `tests/customers.rs`, + unitários de `authorization`, `nexus_domain`, `pdf`, `qr`, `webhooks` IPv6)
- **Total Rust:** **130 passed** (Pro, 43 suites) + **22 passed** (Community, 43 suites), `cargo clippy --all-targets -- -D warnings` limpo, 100% rustdoc em ambas edições (`142 files documented`)
- **Frontend:** `tsc --noEmit` limpo, `vp check` (0 errors, 0 warnings), `vp build` limpo
- **E2E Playwright:** **6/6 jornadas reais passando** (landing B2B PT-BR, fluxo R0/R1, isolamento de navegação + `/admin` 404, jornada R2, jornada R3 e jornada R4 Ativo + QR → Contrato MRR → Chamado SLA + Escalonamento → Preventiva)
- **Validação Visual:** 5 viewports R1 + telas R2 + telas R3 + telas R4 (`Assets/Show`, `Contracts`, `Tickets`, `Preventive`), zero overflow horizontal e zero erros de console, screenshots em `docs/screenshots/`

### Entregas R0 (`VERIFIED`)
- `FIND-001`: Portal com CSPRNG `laravel::str::random(48)`, `POST` transacional, flash de leitura única sem query string, magic link de uso único (15 min) trocado por `PortalSession` (`HttpOnly` cookie), `Throttle` + `Referrer-Policy: no-referrer`.
- `FIND-002` & `FIND-003`: RBAC tipado (`Role`/`Permission` em `src/support/authorization.rs`), `TenantContext::active_for_write`, filtro estrito por técnico atribuído em `/field`, `/report`, `transition` e checklist, bloqueio em OS concluída sem `FieldOrdersReopen`.
- `FIND-004`, `FIND-005`, `FIND-006`, `FIND-014`, `FIND-020`: Migrations *forward-only* `000024` e `000025` (FKs, `UNIQUE(quote_id)`, `CHECK`, `currency`, `version`, `scheduled_start_at`/`scheduled_end_at` UTC + `timezone` IANA); conversão atômica com `lock_for_update()`; checklist idempotente (`completed`, `expected_version`, `operation_id`); eliminação de N+1; preservação de `report`; `checked_mul`.
- `FIND-009` & `FIND-017`: `demo@example.com` sem `is_platform_admin`, guarda `APP_ENV`/`NEXUS_DEMO_MODE`, `deploy-google-cloud.yml` isolado para secrets/SA `nexus-service-*`, ADR-014 de execução assíncrona no Cloud Run.
- `FIND-013`, `FIND-018`, `FIND-019`: Sync upstream (`security.yml` completo, `deny.toml`, `check-security-exceptions.py`, `.security-advisories.toml`, `gitleaks-fixture.sh`, `Dockerfile` distroless, SHA pinning), SSRF IPv6 fechado, Stripe webhook retry transacional, `TRUSTED_PROXIES` configurável, `Throttle` nas rotas sensíveis.

### Entregas R1 (`VERIFIED`)
- `design-system/nexus-service/{MASTER,tokens,components,patterns,accessibility,pages}.md`
- 5 superfícies independentes (`Welcome`, `BackofficeLayout`, `TechnicianLayout`, `PortalLayout`, `PlatformConsoleLayout`)
- Navegação empresarial em PT-BR sem itens de dev no menu principal (`FIND-010`)
- Dashboard operacional com `approved + converted`, `tokio::try_join!` e Onboarding Empresarial (`FIND-016`)
- `MoneyInput` em R$ (`FIND-007` parcial R1) e landing comercial 100% honesta sem promessas falsas (`FIND-008`, Princípio XV)

### Entregas R2 (`VERIFIED`)
- **CRM Completo (`SPEC-004`):** edição, arquivamento/restauração (`archived_at`), validação de dígitos verificadores CPF/CNPJ, busca + filtro por status + paginação server-side, página de detalhes em abas (`/customers/{id}`) e exportação CSV com proteção anti-formula-injection (`GET /customers/export`).
- **Catálogo (`SPEC-005`):** CRUD de produtos/serviços (`/catalog`) com SKU único por organização, custo, preço em R$ (`MoneyInput`), unidade e margem calculada no servidor.
- **Pipeline Comercial (`SPEC-005`):** Kanban de 6 etapas (`/pipeline`), motivo obrigatório de perda, métricas honestas (valor estimado aberto e taxa de conversão), conversão atômica Lead → Cliente e Oportunidade → Orçamento rascunho sob `FOR UPDATE`.
- **Orçamentos Multi-Item, Revisões Imutáveis & PDF Real em Rust (`FIND-007`, `FIND-015`):** numeração sequencial `ORC-0001`, editor multi-item (`/quotes/{id}`) com seleção do catálogo, descontos por item/global com aritmética checked, imutabilidade pós-envio (`422`), revisão versionada (`POST /quotes/{id}/revise`), e geração pura em Rust de PDF 1.4 (`GET /quotes/{id}/pdf`, `GET /portal/quotes/{id}/pdf` sem custos internos/rascunhos, e `GET /work-orders/{id}/pdf`).

### Entregas R3 (`VERIFIED`)
- **Agenda & Despacho com Conflitos (`SPEC-009`, `FIND-014`):** quadro diário/semanal por técnico (`/scheduling`), fila de OS sem agendamento, janelas UTC (`scheduled_start_at`/`scheduled_end_at`) + validação IANA Jiff, detecção transacional sob `FOR UPDATE` retornando `409 Conflict` para intervalos sobrepostos `[start, end)`, permissão de slots adjacentes e override auditado (`conflict_override_reason` + `AuditLog` exigindo `SchedulingReschedule`).
- **Templates Versionados & Evidências Privadas (`SPEC-008`):** migration *forward-only* `000027` (`service_templates`, `work_order_evidences`, `work_orders.{order_number,priority,service_template_id,conflict_override_reason,started_at}`); numeração sequencial `OS-0001`; publicação de `v2` sem mutação retroativa de OS existentes; upload/download privado em `laravel::storage` com allowlist MIME (`JPEG`/`PNG`/`WEBP`/`PDF`), limite 5 MiB, bloqueio de path traversal, `Cache-Control: private, no-store`, RBAC de técnico (`403`) e isolamento cross-tenant (`404`); ciclo móvel completo (`en_route → on_site → in_progress → paused → completed`).
- **PWA Instalável Seguro (`SPEC-017`, `FIND-008`):** `public/manifest.webmanifest` (`application/manifest+json`, `start_url: /field`), ícones PNG reais `192×192` e `512×512`, Service Worker `/sw.js` com `Cache-Control: no-cache` cacheando exclusivamente assets estáticos públicos (jamais HTML/Inertia/API/evidências), registro em `app.tsx` e CSP atualizada (`worker-src 'self'; manifest-src 'self'`).

### Entregas R4 (`VERIFIED`)
- **Equipamentos / Ativos & Etiqueta QR Autorizada (`SPEC-010`):** migration `000028` (`customer_assets`), tags sequenciais `ATV-0001`, códigos QR CSPRNG, gerador ISO/IEC 18004 QR SVG puro em Rust (`src/support/qr.rs`, `/assets/{id}/qr.svg`), resolução autenticada e isolada por tenant (`GET /assets/qr/{code}` → `/login` se anônimo, `404` se cross-tenant, redirect `/assets/{id}` se autorizado).
- **Contratos Recorrentes & SLA (`SPEC-006`):** `service_contracts` (`CTR-0001`), cálculo exato de MRR ativo com `checked_add`, validação `sla_resolution_hours >= sla_response_hours` e transições auditadas.
- **Service Desk / Chamados & Escalonamento Atômico (`SPEC-007`):** `service_tickets` (`CHM-0001`), prazos UTC de SLA herdados do contrato ativo (ou prioridade), e escalonamento atômico/idempotente para Ordem de Serviço (`POST /tickets/{id}/escalate` sob `FOR UPDATE` + `UNIQUE(work_order_id)`).
- **Manutenção Preventiva Idempotente (`SPEC-011`):** `preventive_plans`, geração por ciclo em transação com `UNIQUE(preventive_plan_id, preventive_period_key)`, cópia do checklist do `ServiceTemplate`, avanço automático de `next_run_on` e agendamento diário em `src/console/mod.rs`.

## Próximo Marco (R5 — Financial & Inventory Operations)
- Estoque operacional com ledger e reservas concorrentes (`FOR UPDATE`), Compras e Financeiro operacional.
- Separação estrita Platform Billing (Stripe) vs. Merchant Billing (Asaas sandbox: Pix/Boleto/Webhooks/Reconciliação).

## Limitações Honestas / Pendentes
- Consulte `docs/known-limitations.md` e `docs/audit/recovery-matrix.md` (**20/20 findings `FIND-001`..`FIND-020` em `VERIFIED`**).
- Nota operacional: os segredos dedicados `nexus-database-url`, `nexus-stripe-secret-key` e `nexus-stripe-webhook-secret` já estão em slots isolados no Secret Manager (`nexus-app-key` já é exclusivo); recomenda-se rotacionar o banco Neon para um projeto/database separado do `laravel-rust-saas-kit` antes de receber clientes pagantes.
