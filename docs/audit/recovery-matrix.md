# Recovery Matrix — Nexus Service V2

Rastreamento vivo de todos os achados da auditoria brownfield (`docs/audit/brownfield-assessment.md`). Nenhum item muda para `VERIFIED` sem evidência de código compilando, teste automatizado passando e validação correspondente.

| Finding ID | Spec | Severidade | Arquivo(s) | Correção | Teste | Resultado | Status | Commit |
|---|---|---|---|---|---|---|---|---|
| `FIND-001` | `032` | Crítica | `src/http/handlers/portal.rs`, `src/routes/web.rs`, `000024` | CSPRNG `str::random(48)`, `POST`, flash/no-store, magic link + `PortalSession`, `Throttle` | `tests/portal_security.rs` | Pendente | `IN_PROGRESS` | — |
| `FIND-002` | `032` | Alta | `src/http/handlers/work_orders.rs` | RBAC + filtro por `assigned_user_id` para técnicos + bloqueio em OS concluída | `tests/field_authorization.rs` | Pendente | `IN_PROGRESS` | — |
| `FIND-003` | `032` | Alta | `src/support/authorization.rs`, `src/support/tenancy.rs` | `enum Role` + `enum Permission` + `active_for_write` sem fallback silencioso | `tests/field_authorization.rs` | Pendente | `IN_PROGRESS` | — |
| `FIND-004` | `035` | Alta | `src/http/handlers/quotes.rs`, `000025` | `transaction_with_attempts` + `lock_for_update()` + `UNIQUE(quote_id)` | `tests/concurrency_integrity.rs` | Pendente | `IN_PROGRESS` | — |
| `FIND-005` | `035` | Alta | `database/migrations/000025` | Detecção/limpeza órfãos + FKs + `CHECK` constraints + índices compostos | `tests/concurrency_integrity.rs` | Pendente | `IN_PROGRESS` | — |
| `FIND-006` | `035` | Média/Alta | `src/http/handlers/work_orders.rs`, `000025` | `set_checklist_item` idempotente (`completed`, `expected_version`, `operation_id`) + lock na conclusão | `tests/concurrency_integrity.rs` | Pendente | `IN_PROGRESS` | — |
| `FIND-007` | `005` / `035` | Média | `src/http/handlers/quotes.rs`, `Quotes.tsx` | R0: `checked_mul`, rejeição negativos, `currency`, `MoneyInput`; R2: multi-item/revisões/PDF | `tests/quotes_work_orders.rs` | Pendente | `IN_PROGRESS` | — |
| `FIND-008` | `017` / `034` | Média | `AppLayout.tsx`, `Welcome.tsx`, `public/` | R0/R1: remover claim enganosa de PWA; R3: Manifest + SW + ícones reais | Visual QA + E2E | Pendente | `PLANNED` | — |
| `FIND-009` | `036` | Crítica | `database/seeders/mod.rs` | `is_platform_admin: false` na conta demo + guarda `APP_ENV`/`NEXUS_DEMO_MODE` | `tests/concurrency_integrity.rs` (`AC-DEMO-001`) | Pendente | `IN_PROGRESS` | — |
| `FIND-010` | `034` | Média/Alta | `resources/js/layouts/` | 5 superfícies independentes + `BackofficeLayout` com navegação empresarial PT-BR | Visual QA + E2E | Pendente | `PLANNED` | — |
| `FIND-011` | `031` | Alta | `e2e/smoke.spec.ts` | Atualizar e expandir testes Playwright para jornadas reais do Nexus | `npm run test:e2e` | Pendente | `IN_PROGRESS` | — |
| `FIND-012` | `031` | Média | `app.html`, `README.md`, `src/lib.rs`, `PROJECT_STATUS.md`, `known-limitations.md` | Alinhar branding, binário `nexus-service`, cláusula de licença separada e status real | `scripts/check-docs.sh`, `scripts/check-licensing.sh` | Pendente | `IN_PROGRESS` | — |
| `FIND-013` | `033` | Alta | `.github/workflows/{security,ci}.yml`, `Dockerfile`, `deny.toml`, `routes/` | Sync pipeline segurança upstream + distroless + SHA pinning + `Throttle` | `cargo audit`, CI checks | Pendente | `IN_PROGRESS` | — |
| `FIND-014` | `009` / `035` | Média | `database/migrations/000025`, `src/models/nexus.rs` | R0: `scheduled_start_at`/`scheduled_end_at` (UTC) + `timezone` (IANA); R3: agenda/conflitos | `tests/concurrency_integrity.rs` | Pendente | `IN_PROGRESS` | — |
| `FIND-015` | `021` | Média | `src/http/handlers/work_orders.rs` | R0: documentar fallback print; R2/R3: PDF real persistido em Rust | — | Pendente | `PLANNED` | — |
| `FIND-016` | `034` | Média | `src/http/handlers/dashboard.rs`, `Dashboard.tsx` | Somar `approved` + `converted` via SQL + `tokio::try_join!` + remover checklist dev | `tests/app_pages.rs` | Pendente | `IN_PROGRESS` | — |
| `FIND-017` | `036` / `037` | Crítica | `.github/workflows/deploy-google-cloud.yml`, `adr-014` | Isolar secrets/SA `nexus-service-*` no workflow + ADR de workers Cloud Run | Revisão workflow | Pendente | `IN_PROGRESS` | — |
| `FIND-018` | `033` | Alta | `src/http/handlers/stripe_webhooks.rs` | Transação + `lock_for_update()` + reprocessar quando `processed_at IS NULL` | `tests/stripe.rs` + `tests/concurrency_integrity.rs` | Pendente | `IN_PROGRESS` | — |
| `FIND-019` | `033` | Alta | `src/support/webhooks.rs` | Bloquear IPv6 ULA, link-local, multicast e IPv4-mapped | `tests/webhooks.rs` | Pendente | `IN_PROGRESS` | — |
| `FIND-020` | `035` | Média/Alta | `src/http/handlers/work_orders.rs` | Eliminar N+1 de checklist (batch query) + preservar `report` quando `None` | `tests/quotes_work_orders.rs` | Pendente | `IN_PROGRESS` | — |
