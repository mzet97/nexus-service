# Nexus Service — Project Status

- **Programa ativo:** Nexus Service V2 — Brownfield SDD Recovery (`refactor/nexus-v2-recovery`)
- **Milestone atual:** **R0 (Audit & Security Recovery) VERIFIED** · **R1 (Product Experience & 5 Surfaces) VERIFIED** · Próximo: **R2 (Commercial Core)**
- **Fundação:** Laravel Rust SaaS Kit (upstream sincronizado `f7b41fa`, 2026-12-04), `laravel-rust 0.1.4`, Rust 1.99.1, Node 24
- **Repositório:** `mzet97/nexus-service` (local: `Nexus Service/`)
- **Deploy público anterior:** `https://nexus-service-owd2wt6pnq-uc.a.run.app` (pendente de rotação de segredos dedicados `nexus-service-*` e aprovação explícita do proprietário antes de novo deploy)

## Evidências Verificadas (2026-12-04)

### Separação Honesta da Cobertura de Testes
- **Foundation tests (herdados do Kit):** 97 passando (Pro) / 22 passando (Community)
- **Nexus domain, security & concurrency tests:** 16 testes novos/ampliados (`tests/portal_security.rs`, `tests/field_authorization.rs`, `tests/concurrency_integrity.rs`, `tests/quotes_work_orders.rs`, `tests/customers.rs`, + unitários de `authorization`, `nexus_domain`, `webhooks` IPv6)
- **Total Rust:** **113 passed** (Pro, 40 suites) + **22 passed** (Community, 40 suites), `cargo clippy --all-targets -- -D warnings` limpo, 100% rustdoc (`128 files`)
- **Frontend:** `tsc --noEmit` limpo, `vp check` (0 errors, 0 warnings), `vp build` limpo
- **E2E Playwright:** **3/3 jornadas reais passando** (landing B2B PT-BR, fluxo completo cadastro → cliente → orçamento R$ → magic link portal → aprovação → conversão OS → execução campo com checklist → KPI dashboard, isolamento de navegação e `/admin` 404)
- **Validação Visual:** 5 viewports (`1440×900`, `1280×800`, `768×1024`, `390×844`, `360×800`), zero overflow horizontal, screenshots salvos em `docs/screenshots/{desktop,mobile,portal,technician}/`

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

## Próximo Marco (R2 — Commercial Core)
- CRM completo paginado (edição, arquivamento, validação CPF/CNPJ, detalhe em abas, CSV).
- Catálogo de produtos/serviços e Pipeline comercial (Leads/Oportunidades).
- Orçamentos multi-item com descontos, revisões imutáveis e geração real de PDF em Rust (`FIND-015`).

## Limitações Honestas / Pendentes
- Consulte `docs/known-limitations.md` e `docs/audit/recovery-matrix.md`.
- Deploy público permanece sob controle manual do proprietário (requer criação/rotação de secrets `nexus-*` no GCP Secret Manager antes do próximo deploy).
