# SPEC-032 — Security Remediation (R0)

Status: `IN_PROGRESS` (R0).

## Requisitos
- **SEC-032-01 (`FIND-001`):** Tokens de acesso ao Portal do Cliente devem ser gerados via CSPRNG (`laravel::str::random(48)`, >= 256 bits), armazenados apenas como SHA-256, com `expires_at`, uso único (`used_at`) no magic link, `revoked_at`, emissão/rotação exclusiva via `POST` em transação, sem credencial em query string, trocados por `PortalSession` em cookie `HttpOnly` e protegidos por `Throttle` + `Referrer-Policy: no-referrer`.
- **SEC-032-02 (`FIND-002`):** Técnicos em campo (`Role::Technician`) visualizam e operam exclusivamente OS atribuídas a eles (`assigned_user_id = user.id`) dentro da organização ativa; alterações em OS concluídas/canceladas exigem `Permission::FieldOrdersReopen`.
- **SEC-032-03 (`FIND-003`):** Substituir uso genérico de `crm.read/write` por `enum Role` e `enum Permission` tipados; proibir fallback silencioso para outra organização em operações de escrita (`active_for_write`).
- **SEC-032-04:** Rate limiting (`Throttle`) obrigatório em `/login`, `/register`, `/forgot-password`, `/reset-password`, `/portal/*`, `/api/v1/*` e `/ai`.

## Critérios de Aceitação
- **AC-PORTAL-001:** Given usuário externo autenticado como contato do cliente A, When tentar acessar proposta/OS do cliente B, Then acesso negado (404) sem revelar dados do cliente B.
- **AC-FIELD-001:** Given dois técnicos no mesmo tenant, When técnico A consultar `/field`, Then somente OS atribuídas ao técnico A aparecem.
- **AC-FIELD-003:** Given uma OS concluída, When um técnico tentar modificar checklist sem reabertura autorizada, Then a operação é rejeitada (422/403).

## Testes Obrigatórios
- **TEST-032-01:** `tests/portal_security.rs`
- **TEST-032-02:** `tests/field_authorization.rs`
