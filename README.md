# Nexus Service

> Gerencie clientes, orçamentos e equipes em campo em uma única plataforma empresarial.

**Nexus Service** é uma plataforma comercial de **Field Service Management (FSM), CRM e automação operacional** para pequenas e médias empresas brasileiras de serviços técnicos (segurança eletrônica, CFTV, controle de acesso, redes, TI e manutenção), construída em Rust (`laravel-rust 0.1.4`) sobre a fundação do [Laravel Rust SaaS Kit](https://github.com/mzet97/laravel-rust-saas-kit).

Governança **Brownfield Spec-Driven Development (SDD v2)**: comece por [.specify/memory/constitution.md](.specify/memory/constitution.md), [PROJECT_STATUS.md](PROJECT_STATUS.md), [ROADMAP.md](ROADMAP.md), [docs/audit/brownfield-assessment.md](docs/audit/brownfield-assessment.md) e [docs/audit/recovery-matrix.md](docs/audit/recovery-matrix.md).

## Estado Atual (R0 + R1 Verified na branch `refactor/nexus-v2-recovery`)

- **5 superfícies independentes:** Marketing B2B PT-BR (`/`), Backoffice Dark Violet (`/dashboard`, `/customers`, `/quotes`, `/work-orders`), Visão Mobile Clara para Técnicos (`/field`), Portal Autenticado do Cliente (`/portal` via magic link CSPRNG + cookie `HttpOnly`) e Platform Console (`/admin` isolado).
- **Segurança & Integridade:** RBAC tipado (`Role`/`Permission`), isolamento por técnico atribuído (`AC-FIELD-001`), conversão atômica `Quote -> WorkOrder` com `FOR UPDATE` + `UNIQUE(quote_id)` (`AC-SALES-001`), checklist idempotente com versão otimista, Foreign Keys + `CHECK` constraints, `Throttle` nativo, conta demo sem privilégios globais (`AC-DEMO-001`), SSRF IPv6 bloqueado e pipeline de segurança sincronizada com o upstream.

## Início Rápido (Desenvolvimento Local)

Pré-requisitos: Rust 1.99+, Node 22/24, Docker.

```bash
# 1. Subir serviços locais (em distrobox, prefixar com distrobox-host-exec)
docker compose up -d postgres redis minio mailpit

# 2. Configurar ambiente
cargo run --bin saas-kit -- setup     # cria .env a partir de .env.example
cargo run --bin saas-kit -- doctor    # valida toolchain, config, DB, Redis e storage

# 3. Migrar, semear demo local e rodar o servidor
cargo run --bin nexus-service -- migrate
cargo run --bin nexus-service -- db:seed
cargo run --bin nexus-service          # http://127.0.0.1:8000
npm run build                          # assets frontend (ou npm run dev para Vite)
```

Saúde: `/health/live`, `/health/ready`, `/up`.

## Verificação e Qualidade

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings
cargo test --locked && cargo test --no-default-features --locked
sh scripts/check-docs.sh && sh scripts/check-licensing.sh
python3 scripts/check-security-exceptions.py
npm run types:check && npm run check && npm run build
npm run test:e2e
```

## Arquitetura

Monólito modular em Rust com uma base de código e banco PostgreSQL primário. Fronteiras explícitas documentadas em:
- [docs/architecture/saas-kit-integration.md](docs/architecture/saas-kit-integration.md)
- [docs/architecture/upstream-baseline.md](docs/architecture/upstream-baseline.md)
- [docs/architecture/core-extension-contract.md](docs/architecture/core-extension-contract.md)
- [docs/decisions/adr-014-cloud-run-async-execution.md](docs/decisions/adr-014-cloud-run-async-execution.md)
- [design-system/nexus-service/MASTER.md](design-system/nexus-service/MASTER.md)

## Fundação Tecnológica & Licenciamento

O **Nexus Service** (produto comercial com planos de assinatura para empresas clientes) e o **Laravel Rust SaaS Kit** (fundação tecnológica) são produtos distintos — nunca confunda o licenciamento do starter kit com planos comerciais do Nexus.

A fundação herdada do SaaS Kit adota modelo fair-code/source-available (minuta sujeita à revisão jurídica, não OSI-approved): em meses nos quais a receita bruta atribuível exceder US$10,000, prevê-se uma contribuição de 1% (`donation of 1% of that month's gross revenue`) ao projeto — consulte [LICENSE](LICENSE), [COMMERCIAL-LICENSE-FAQ.md](COMMERCIAL-LICENSE-FAQ.md) e [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Builds técnicos `Community` (`--no-default-features`) e `Full` (`pro`) são configurações técnicas, não edições comerciais pagas.
