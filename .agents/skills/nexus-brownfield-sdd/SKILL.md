---
name: nexus-brownfield-sdd
description: Governs incremental Brownfield Spec-Driven Development for Nexus Service (preserving existing data/migrations, Progressive SDD, recovery matrix, honest status tracking).
---

# Nexus Brownfield SDD

## Objetivo
Garantir evolução segura e incremental sobre o monólito existente sem descartar código funcional, reescrever migrations aplicadas ou anunciar recursos não verificados.

## Invariantes
- Nunca edite migrations já aplicadas (`000000`–`000023`); toda alteração de schema é *forward-only*.
- Classifique componentes antes de alterar (`KEEP`, `REFACTOR`, `REPLACE`, `COMPLETE`, `REMOVE`, `BLOCKED`, `DEFER`).
- Atualize `docs/audit/recovery-matrix.md` e `PROJECT_STATUS.md` somente com evidência de compilação, testes e validação visual quando aplicável.
- Separe métricas de testes: Foundation (Kit), Nexus Domain, Security, Concurrency e E2E.

## Padrões Proibidos
- Marcar `VERIFIED` apenas porque o código compila.
- Remover ou silenciar testes para deixar a CI verde.
- Copiar novamente o SaaS Kit sobre o repositório Nexus.
