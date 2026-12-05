# ADR-014 — Execução Assíncrona (Filas, Schedules e Durable Workflows) no Google Cloud Run

- **Status:** Aceito (para validação operacional antes de R4 / produção comercial)
- **Data:** 2026-12-04
- **Contexto:** O serviço HTTP `nexus-service` roda no Google Cloud Run com `--min-instances 0` (scale-to-zero) e `QUEUE_CONNECTION=database` sobre Neon PostgreSQL. Com zero instâncias ativas, nenhum loop local de `queue:work` ou `schedule:run` permanece residente; portanto, jobs enfileirados (entrega de webhooks, e-mails, geração pesada de PDF) e esperas duráveis (`#[workflow]` de manutenção preventiva, recuperação de pagamento, SLA) **não** são retomados automaticamente pelo serviço HTTP.

## Opções Avaliadas

| Opção | Mecanismo | Custo Estimado (baixo volume) | Garantias & Riscos |
|---|---|---|---|
| **1. Cloud Run Jobs + Cloud Scheduler (a cada 1–5 min)** | Job `nexus-service-worker` executa `app queue:work --stop-when-empty` (ou drenagem limitada) e `app schedule:run` disparado por Cloud Scheduler via OIDC. | Quase zero (free tier Cloud Scheduler + segundos faturados de Cloud Run Job). | Latência de até 1–5 min para jobs agendados/retomada de workflows; sem risco de instância ociosa faturando 24×7; idempotência garantida por locks transacionais do Postgres + `unique()` nos workflows. |
| **2. Serviço Worker dedicado com `min-instances=1`** | Container separado executando `queue:work` continuamente. | ~US$ 15–30/mês fixos por ambiente (mesmo sem tráfego). | Latência sub-segundo; viola *Cost Awareness* (Princípio XIII) enquanto volume for inicial/demo. |
| **3. Cloud Tasks / Pub/Sub push para endpoint interno autenticado** | Enfileiramento via GCP Cloud Tasks chamando rota interna protegida por OIDC. | Muito baixo. | Requer adaptador customizado fora das drivers nativas (`database`/`redis`/`sqs`) do `laravel-rust 0.1.4`. |

## Decisão
- **Fase atual (M1 / Pilotos iniciais — R0 a R3):** adotar **Opção 1 (Cloud Run Jobs + Cloud Scheduler)** como arquitetura padrão de produção de baixo custo:
  - **Quem executa jobs:** Cloud Run Job `nexus-service-worker` rodando o mesmo binário imutável (`app queue:work --stop-when-empty` com timeout de 300s e `--max-retries 1`).
  - **Quem dispara schedules e retoma workflows duráveis:** Cloud Scheduler (autenticado via OIDC, service account dedicada `nexus-service-scheduler`) executando o Job periodicamente (a cada 1 min para fila/workflows e conforme cron para `schedule:run`).
  - **Proteção contra duplicidade:** tabela `jobs` com claim atômico (`FOR UPDATE SKIP LOCKED` do driver Postgres) + chaves `unique(...)` em todos os `#[workflow]` (ex.: `maintenance.{plan_id}.{cycle_date}`).
  - **Recuperação de backlog/falhas:** monitoramento de contagem de `jobs` atrasados e `failed_jobs` exposto em `/api/v1/admin/metrics` e `/health/ready` (alerta quando backlog excede limiar).
- **Escala futura (R4+ com SLA rigoroso em segundos):** evoluir para Opção 2 (`min-instances=1` no worker) apenas quando a receita recorrente justificar o custo fixo.

## Restrição Operacional
Nenhum recurso GCP (Cloud Scheduler, Cloud Run Job ou Secret Manager) é provisionado automaticamente por este repositório sem autorização explícita do proprietário.
