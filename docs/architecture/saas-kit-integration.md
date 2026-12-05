# Integração Sustentável com o `laravel-rust-saas-kit`

## 1. Contexto
O Nexus Service foi inicializado por cópia dos arquivos rastreados do `mzet97/laravel-rust-saas-kit` (pós-release `v0.1.0`, `laravel-rust 0.1.4`). O problema de manutenção não é a origem por template, mas sim a falta de processo disciplinado para rastrear divergências e importar correções de segurança upstream.

## 2. Avaliação de Alternativas Arquiteturais

| Alternativa | Descrição | Prós | Contras | Decisão |
|---|---|---|---|---|
| **A. Template com upstream Git + merges/backports controlados** | Manter registro explícito (`upstream-baseline.md`), remote read-only opcional do kit e checklist de sincronização periódica com testes de regressão. | 100% compatível com convenções do `laravel-rust 0.1.4` (`#[model]`, `migrations!`, `Application::configure()`); zero risco de quebrar macros; recuperação imediata. | Requer disciplina na fronteira Core vs. Nexus e auditoria periódica de divergências. | **ADOTADA (Imediata — R0..R3)** |
| **B. Núcleo reutilizável em crates Rust versionados** | Extrair auth/tenancy/billing/workflows do kit para crates publicados (ex.: `saas-kit-core`). | Versionamento semântico limpo via Cargo. | `laravel-rust 0.1.4` acopla `#[model]`, `migrations!()` e `ApplicationBuilder` ao crate da aplicação; extração prematura exigiria abstrações artificiais antes do framework 1.0. | **AVALIAR ESTRATEGICAMENTE (pós-1.0 do framework)** |
| **C. Workspace Cargo compartilhado** | Monorepo multi-crate (`crates/saas-core`, `apps/nexus-service`). | Reuso compile-time dentro do mesmo repo. | Quebra a independência comercial/repositório entre o kit público (`mzet97/laravel-rust-saas-kit`) e o produto privado/comercial (`nexus-service`). | **DESCARTADA para v2** |

## 3. Regras de Fronteira e Fluxo de Sincronização
1. **Sem serviços remotos** entre Kit e Nexus: ambos coexistem no mesmo binário e banco PostgreSQL.
2. **Melhorias genéricas** (ex.: `KIT-01` SSRF IPv6, `KIT-02` idempotência Stripe webhooks, `KIT-05` API Key tenant scope, `security.yml`) são aplicadas localmente quando urgentes para R0, registradas em `docs/architecture/upstream-baseline.md` e preparadas como patch para o upstream com autorização do proprietário.
3. **Regras de negócio FSM/CRM/ERP** permanecem estritamente no Nexus Service.
4. **Verificação contínua de divergência de segurança:** antes de cada release gate (`R0`–`R7`), comparar commits de segurança em `mzet97/laravel-rust-saas-kit` contra o último SHA sincronizado em `upstream-baseline.md`.
