# Nexus Service

> Gerencie clientes, orçamentos, contratos, agenda, equipamentos e equipes em campo em uma única plataforma empresarial.

**Nexus Service** é uma plataforma comercial de **Field Service Management (FSM), CRM e operação recorrente** projetada para pequenas e médias empresas brasileiras de serviços técnicos (segurança eletrônica, CFTV, controle de acesso, redes, suporte de TI, assistência técnica e manutenção), construída em Rust (`laravel-rust 0.1.4`, Rust 1.99) com Inertia v3 + React 19 + TypeScript + Tailwind CSS v4 + PostgreSQL sobre a fundação do [Laravel Rust SaaS Kit](https://github.com/mzet97/laravel-rust-saas-kit).

- **Ambiente publicado (Google Cloud Run):** https://nexus-service-owd2wt6pnq-uc.a.run.app *(revisão `nexus-service-00006-65c`, `demo_mode=false`, conta de serviço isolada `nexus-service-run`)*
- **Governança Brownfield SDD v2:** [.specify/memory/constitution.md](.specify/memory/constitution.md) · [PROJECT_STATUS.md](PROJECT_STATUS.md) · [ROADMAP.md](ROADMAP.md) · [docs/audit/brownfield-assessment.md](docs/audit/brownfield-assessment.md) · [docs/audit/recovery-matrix.md](docs/audit/recovery-matrix.md) *(20/20 findings verificados)*

---

## Módulos Verificados em Produção (`R0`–`R4`)

### 5 Superfícies Independentes (`SPEC-002`, `SPEC-034`)
1. **Site Comercial B2B (`/`):** landing em PT-BR com escopo honesto e planos de referência.
2. **Backoffice Empresarial (Dark Violet):** `/dashboard`, `/customers`, `/pipeline`, `/catalog`, `/quotes`, `/contracts`, `/scheduling`, `/tickets`, `/work-orders`, `/preventive`, `/assets`, `/service-templates`, `/organizations`, `/billing`, `/files`, `/notifications`, `/profile` *(ferramentas técnicas `Chaves de API` e `Webhooks` ficam colapsadas em `Integrações técnicas`)*.
3. **App do Técnico em Campo (`/field` — PWA Instalável):** tema claro de alto contraste, alvos táteis `>= 48px`, `manifest.webmanifest`, ícones PNG `192×192` e `512×512`, Service Worker `/sw.js` estático seguro (nunca cacheia páginas autenticadas/Inertia/API/evidências).
4. **Portal Autenticado do Cliente (`/portal`):** acesso via magic link CSPRNG de uso único (15 min) trocado por sessão `PortalSession` em cookie `HttpOnly` isolado; visualização de propostas, download de PDF sem custos internos e aprovação/recusa.
5. **Console da Plataforma (`/admin`):** restrito a `is_platform_admin = true` (404 para contas comuns/demo).

### Funcionalidades Operacionais Verificadas
- **CRM Completo (`/customers`, `/customers/{id}`):** PF/PJ com validação de dígitos verificadores CPF/CNPJ, contatos, múltiplos locais de atendimento, busca/filtro/paginação server-side, arquivamento/restauração (`archived_at`), ficha em abas e exportação CSV com proteção anti-formula-injection (`/customers/export`).
- **Catálogo & Pipeline Kanban (`/catalog`, `/pipeline`):** produtos/serviços com SKU único por organização, custo/preço em `R$` (inteiros em centavos + margem server-side), funil Kanban de 6 etapas com motivo obrigatório de perda e conversão atômica Lead → Cliente e Oportunidade → Orçamento sob `FOR UPDATE`.
- **Orçamentos Multi-Item, Revisões & PDF Real (`/quotes`, `/quotes/{id}`):** numeração sequencial `ORC-0001`, seleção de itens do catálogo, descontos por item e globais com aritmética checked (`checked_mul`/`checked_add`), imutabilidade pós-envio (`422`), revisões versionadas (`POST /quotes/{id}/revise`), conversão atômica e idempotente para OS (`UNIQUE(quote_id)`) e gerador **PDF 1.4 puro em Rust** (`/quotes/{id}/pdf`, `/portal/quotes/{id}/pdf`, `/work-orders/{id}/pdf`).
- **Agenda & Despacho com Conflitos (`/scheduling`):** visão Dia/Semana por técnico, janelas UTC (`scheduled_start_at`/`scheduled_end_at`) + fuso IANA validado via Jiff, detecção transacional de sobreposição sob `FOR UPDATE` retornando `409 Conflict`, permissão para slots adjacentes `[start, end)` e override auditado exigindo `Permission::SchedulingReschedule` + justificativa.
- **Ordens de Serviço, Templates Versionados & Evidências Privadas (`/work-orders`, `/service-templates`, `/field`):** numeração `OS-0001`, prioridades, templates versionados imutáveis (`v1 → v2` sem alterar OS já abertas), checklist idempotente (`completed`/`expected_version`/`operation_id`) bloqueando conclusão com itens obrigatórios pendentes, ciclo completo de campo (`en_route → on_site → in_progress → paused → completed`) e anexos privados em `laravel::storage` (`JPEG`/`PNG`/`WEBP`/`PDF`, até 5 MiB, `Cache-Control: private, no-store`, RBAC de técnico `403`, cross-tenant `404`).
- **Equipamentos / Ativos & Etiqueta QR Autorizada (`/assets`, `/assets/{id}`):** tags `ATV-0001`, histórico de OS e preventivas, gerador **QR Code ISO/IEC 18004 SVG puro em Rust** (`/assets/{id}/qr.svg`) e resolução autenticada `/assets/qr/{code}` (anônimo → `/login`; outro tenant → `404`).
- **Contratos Recorrentes & Service Desk com SLA (`/contracts`, `/tickets`):** contratos `CTR-0001` com MRR ativo exato em centavos, chamados `CHM-0001` herdando SLA de resposta/resolução do contrato (ou prioridade) e escalonamento atômico idempotente para OS (`POST /tickets/{id}/escalate`).
- **Manutenção Preventiva Idempotente (`/preventive`):** planos recorrentes por cliente/ativo/contrato/template, geração por ciclo protegida por `UNIQUE(preventive_plan_id, preventive_period_key)` e rotina diária agendada em `src/console/mod.rs`.

---

## Acesso e Início Rápido

### Acesso ao Ambiente Publicado
- Crie uma conta de empresa em https://nexus-service-owd2wt6pnq-uc.a.run.app/register (cria automaticamente sua organização como `owner` com acesso a todos os módulos).
- Em desenvolvimento local (após `db:seed`), o seeder cria a conta sintética não privilegiada `demo@example.com` / `correct-horse-battery` (`is_platform_admin: false`, bloqueada em produção salvo `NEXUS_DEMO_MODE=true`).

### Desenvolvimento Local

Pré-requisitos: **Rust 1.99+**, **Node 22/24**, **Docker**.

```bash
# 1. Subir dependências locais (em distrobox, prefixar com distrobox-host-exec)
docker compose up -d postgres redis minio mailpit

# 2. Configurar ambiente e validar toolchain/serviços
cargo run --bin saas-kit -- setup      # cria .env a partir de .env.example
cargo run --bin saas-kit -- doctor     # valida DB, Redis, storage e toolchain

# 3. Migrar, semear base demo local, compilar assets e iniciar o servidor
cargo run --bin nexus-service -- migrate
cargo run --bin nexus-service -- db:seed
npm run build                          # ou npm run dev para Vite HMR
cargo run --bin nexus-service          # http://127.0.0.1:8000
```

Endpoints de saúde e PWA: `/health/live`, `/health/ready`, `/api/health/ready`, `/up`, `/manifest.webmanifest`, `/sw.js`.

---

## Verificação e Gates de Qualidade

```bash
# Backend Rust (Full/Pro: 130 testes / 43 suites; Community: 22 testes)
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --no-default-features --locked

# Auditorias de documentação, licença e advisories
sh scripts/check-docs.sh               # 100% rustdoc em Pro e Community (142 arquivos)
sh scripts/check-licensing.sh          # consistência contratual da fundação
python3 scripts/check-security-exceptions.py

# Frontend e E2E Playwright (6/6 jornadas reais)
npm run types:check && npm run check && npm run build
BASE_URL=http://127.0.0.1:8099 npx playwright test e2e/smoke.spec.ts
```

---

## Documentação e Arquitetura

Monólito modular em Rust com uma única base de código, migrations *forward-only* (`000000`–`000028`) e banco PostgreSQL primário:

- **Status e Roadmap:** [PROJECT_STATUS.md](PROJECT_STATUS.md) · [ROADMAP.md](ROADMAP.md) · [docs/known-limitations.md](docs/known-limitations.md)
- **Auditoria & Recuperação:** [docs/audit/brownfield-assessment.md](docs/audit/brownfield-assessment.md) · [docs/audit/recovery-matrix.md](docs/audit/recovery-matrix.md)
- **Arquitetura & Dados:** [docs/architecture/core-extension-contract.md](docs/architecture/core-extension-contract.md) · [docs/architecture/data-model.md](docs/architecture/data-model.md) · [docs/architecture/saas-kit-integration.md](docs/architecture/saas-kit-integration.md) · [docs/architecture/upstream-baseline.md](docs/architecture/upstream-baseline.md)
- **Segurança & Design System:** [docs/security/threat-model.md](docs/security/threat-model.md) · [design-system/nexus-service/MASTER.md](design-system/nexus-service/MASTER.md)
- **Operação & Deploy Cloud Run:** [docs/deployment/guia-google-cloud.md](docs/deployment/guia-google-cloud.md) · [docs/decisions/adr-014-cloud-run-async-execution.md](docs/decisions/adr-014-cloud-run-async-execution.md)
- **Especificações SDD:** `specs/000`–`037`

---

## Fundação Tecnológica & Licenciamento

O **Nexus Service** (produto comercial com planos de assinatura para empresas clientes) e o **Laravel Rust SaaS Kit** (fundação tecnológica) são produtos distintos — nunca confunda o licenciamento do starter kit com planos comerciais do Nexus Service.

- **Upstream `laravel-rust-saas-kit`:** migrado para **MIT License 100% Open Source** (OSI-approved, sem royalties ou cláusulas de doação — ver `mzet97/laravel-rust-saas-kit#26` / ADR-014). Builds técnicos `Community` (`--no-default-features`) e `Full` (`pro`) são configurações técnicas, não edições comerciais pagas.
- **Estado local herdado neste repositório (`Nexus Service`):** os arquivos de referência herdados antes do PR `#26` ([LICENSE](LICENSE), [COMMERCIAL-LICENSE-FAQ.md](COMMERCIAL-LICENSE-FAQ.md) e [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), incluindo a antiga minuta fair-code de `US$10,000` / `donation of 1% of that month's gross revenue`) foram preservados intactos até decisão explícita do proprietário sobre a licença comercial definitiva do **Nexus Service**.
