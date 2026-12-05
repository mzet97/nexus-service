# SPEC-037 — Operational Readiness (Escopo R0 / Detalhamento R7)

Status: `SPECIFIED` (ADR-014 criado em R0; detalhamento completo em R7).

## Escopo
- Estratégia de execução assíncrona em Cloud Run (`docs/decisions/adr-014-cloud-run-async-execution.md`).
- Storage persistente obrigatório em produção (S3/GCS), proibindo perda silenciosa em filesystem efêmero.
- Observabilidade (OTel, logs estruturados com redação de PII/segredos, métricas de backlog de fila/workflow).
- Benchmarks k6 dedicados aos fluxos empresariais do Nexus e runbook de backup/restore.
