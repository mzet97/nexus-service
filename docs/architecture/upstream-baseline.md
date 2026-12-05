# Upstream Baseline — `laravel-rust-saas-kit`

- **Repositório upstream:** `https://github.com/mzet97/laravel-rust-saas-kit` (**100% Open Source — MIT License**, ADR-014 / PR `#26`)
- **Release de referência original:** `v0.1.0+` (`laravel-rust 0.1.4`)
- **Commit upstream inspecionado em R0:** `f7b41fabfb587d016b1f71f97d8b161f9fc2889a` (2026-12-04)
- **PR upstream de endurecimento & migração MIT:** `mzet97/laravel-rust-saas-kit#26` (`ef0866a`, `0e964b0`, 2026-12-05)

## 1. Classificação de Arquivos

### Herdados do Kit (núcleo preservado)
- `src/app.rs`, `src/main.rs`, `src/features.rs`, `src/testing.rs`, `src/bin/saas-kit.rs`
- `src/actions/{audit,billing,metering,notify,tenancy,webhooks}.rs`
- `src/models/{user,organization,membership,invitation,subscription,usage,audit_log,stored_file,api_key,webhook,app_notification,incoming_webhook_event,notification_preference,ai,user_preference,project}.rs`
- `src/http/handlers/{auth,passwords,verification,profile,projects,organizations,members,invitations,billing,stripe_webhooks,files,notifications,api_keys,webhooks,search,ai,admin,health,showcase,workflows}.rs`
- `src/support/{ai,asaas,billing,catalog,i18n,stripe,stripe_webhook,tenancy,webhooks}.rs`
- `src/jobs/*`, `src/workflows/*`, `src/mail/*`
- Migrations `0001_01_01_000000` até `0001_01_01_000021`

### Modificados pelo Nexus (extensões controladas)
- `src/routes/web.rs`, `src/routes/api.rs` (rotas Nexus + rate limits)
- `src/support/tenancy.rs` (integração com `authorization::Permission`)
- `src/http/handlers/dashboard.rs`, `resources/js/pages/Dashboard.tsx`, `resources/js/pages/Welcome.tsx`
- `database/seeders/mod.rs` (dataset demo isolado)
- `.github/workflows/deploy-google-cloud.yml` (serviço e secrets exclusivos `nexus-service`)

### Exclusivos do Nexus Service
- `src/models/{customer,nexus}.rs`
- `src/support/{authorization,nexus_domain}.rs`
- `src/http/handlers/{customers,quotes,work_orders,portal}.rs`
- Migrations `0001_01_01_000022` em diante
- `resources/js/pages/{Crm,Sales,FieldService,Field,Portal}/`, `resources/js/layouts/` (5 superfícies), `design-system/nexus-service/`
- `specs/000`–`037`, `docs/audit/`

## 2. Sincronização Upstream Executada em R0

| Origem | Item | Status no Nexus | Ação Upstream (`laravel-rust-saas-kit`) |
|---|---|---|---|
| Upstream `f7b41fa` → Nexus | `.github/workflows/security.yml` (Gitleaks, `cargo-deny`, Semgrep, Trivy, OSV, `actionlint`, `zizmor`, SBOM, SHA pinning) | Sincronizado em R0 | Já está no upstream |
| Upstream `6fa4bfb` → Nexus | `Dockerfile` com runtime distroless | Sincronizado em R0 | Já está no upstream |
| Nexus R0 → Upstream | `KIT-01` — SSRF IPv6 (`ULA`, `link-local`, `::ffff:`) em `src/support/webhooks.rs` | Corrigido em R0 | Já mitigado no upstream |
| Nexus R0 → Upstream | `KIT-02` — Idempotência/retry atômico em `src/http/handlers/stripe_webhooks.rs` | Corrigido em R0 | **Aplicado no upstream** (`PR #26` / `0e964b0`) |
| Nexus R0 → Upstream | `KIT-05` — Escopo de tenant por `ApiKey` (`TenantContext::for_api_request`) | Documentado / mitigado em R0 | **Aplicado no upstream** (`PR #26` / `0e964b0`) |
| Nexus R0 → Upstream | `KIT-06` — `TRUSTED_PROXIES` configurável em `src/app.rs` | Corrigido em R0 | **Aplicado no upstream** (`PR #26` / `0e964b0`) |
| Upstream → Nexus | Migração para **MIT 100% Open Source** (sem cláusula de doação / Gumroad, ADR-014) | Registrado em docs | **Aplicado no upstream** (`PR #26` / `ef0866a`) |
