# Nexus Service — Project Status

- **Programa ativo:** Nexus Service V2 — Brownfield SDD Recovery (`refactor/nexus-v2-recovery`)
- **Milestone atual:** **R0 VERIFIED** · **R1 VERIFIED** · **R2 VERIFIED** · **R3 (Field Operations) VERIFIED** · Próximo: **R4 (Recurring Operations)**
- **Fundação:** Laravel Rust SaaS Kit (upstream sincronizado `f7b41fa`, 2026-12-04), `laravel-rust 0.1.4`, Rust 1.99.1, Node 24
- **Repositório:** `mzet97/nexus-service` (local: `Nexus Service/`)
- **Deploy público anterior:** `https://nexus-service-owd2wt6pnq-uc.a.run.app` (pendente de rotação de segredos dedicados `nexus-service-*` e aprovação explícita do proprietário antes de novo deploy)

## Evidências Verificadas (2026-12-05)

### Separação Honesta da Cobertura de Testes
- **Foundation tests (herdados do Kit):** 97 passando (Pro) / 22 passando (Community)
- **Nexus domain, security, concurrency & field tests:** 29 testes dedicados (`tests/field_operations.rs`, `tests/commercial_core.rs`, `tests/portal_security.rs`, `tests/field_authorization.rs`, `tests/concurrency_integrity.rs`, `tests/quotes_work_orders.rs`, `tests/customers.rs`, + unitários de `authorization`, `nexus_domain`, `pdf`, `webhooks` IPv6)
- **Total Rust:** **126 passed** (Pro, 42 suites) + **22 passed** (Community, 42 suites), `cargo clippy --all-targets -- -D warnings` limpo, 100% rustdoc em ambas edições (`136 files documented`)
- **Frontend:** `tsc --noEmit` limpo, `vp check` (0 errors, 0 warnings), `vp build` limpo
- **E2E Playwright:** **5/5 jornadas reais passando** (landing B2B PT-BR, fluxo completo R0/R1, isolamento de navegação + `/admin` 404, jornada R2 Catálogo → Pipeline → Editor multi-item → PDF → Revisão 2, e jornada R3 Template versionado → OS → Agenda & Despacho → Ciclo móvel em campo → PWA manifest/SW/ícones)
- **Validação Visual:** 5 viewports R1 + telas R2 + telas R3 (`Scheduling`, `ServiceTemplates`, `WorkOrders`, mobile `Field/Index` 390×844), zero overflow horizontal e zero erros de console, screenshots em `docs/screenshots/`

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

## Próximo Marco (R4 — Recurring Operations)
- Equipamentos/Ativos instalados por cliente/local + etiqueta QR com acesso autorizado (`SPEC-010`).
- Contratos recorrentes, SLA e geração de preventiva (`SPEC-011`, `SPEC-013`).
- Service Desk / chamados integrados com abertura de OS (`SPEC-012`).

## Limitações Honestas / Pendentes
- Consulte `docs/known-limitations.md` e `docs/audit/recovery-matrix.md`.
- Deploy público permanece sob controle manual do proprietário (requer criação/rotação de secrets `nexus-*` no GCP Secret Manager antes do próximo deploy).
