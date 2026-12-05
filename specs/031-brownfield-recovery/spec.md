# SPEC-031 — Brownfield Recovery Program

Status: `IN_PROGRESS` (R0).

## Requisitos
- **FR-031-01:** Preservar 100% das alterações locais do proprietário e todas as migrations históricas aplicadas (`000000`–`000023`).
- **FR-031-02:** Classificar todos os componentes existentes em `KEEP / REFACTOR / REPLACE / COMPLETE / REMOVE / BLOCKED / DEFER` em `docs/audit/brownfield-assessment.md`.
- **NFR-031-01:** Separar métricas de testes de fundação (Kit), domínio Nexus, segurança, concorrência e E2E.
- **T-031-01:** Registrar baseline, criar branch `refactor/nexus-v2-recovery`, revalidar `FIND-001`..`FIND-020`.
- **T-031-02:** Atualizar `e2e/smoke.spec.ts` (`FIND-011`) e eliminar drift documental (`FIND-012`).

## Critérios de Aceitação (Given/When/Then)
- **AC-031-01:** Given o repositório no estado pós-R0, When executados `cargo test --locked`, `cargo test --no-default-features --locked`, `npm run types:check`, `npm run check`, `npm run build` e `npm run test:e2e`, Then todos passam sem desativar verificações.
