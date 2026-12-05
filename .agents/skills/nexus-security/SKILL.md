---
name: nexus-security
description: Enforces Nexus Service security invariants: CSPRNG portal sessions, typed RBAC + object-level authorization, strict tenant isolation, SSRF protection, and rate limiting.
---

# Nexus Security

## Objetivo
Garantir isolamento multi-tenant rigoroso, autorização tipada e credenciais seguras em todas as superfícies do Nexus Service.

## Invariantes
- Tokens e segredos usam exclusivamente `laravel::str::random(48)` (CSPRNG do SO) e são persistidos apenas como hash SHA-256.
- Credenciais nunca trafegam em query strings nem em rotas `GET`; emissão/rotação exige `POST` + CSRF + transação + entrega única via flash/JSON `Cache-Control: no-store`.
- Todo handler de domínio valida permissão via `Permission` tipado (`src/support/authorization.rs`) e isolamento por tenant (`404` para recursos estrangeiros).
- Escritas vinculadas a uma organização explícita na sessão usam `TenantContext::active_for_write()` (sem fallback silencioso).
- Técnicos (`Role::Technician`) acessam somente OS atribuídas a eles (`assigned_user_id == user.id`), salvo permissão `FieldOrdersReadAll`.
- Contas demo nunca possuem `is_platform_admin = true`.

## Testes Obrigatórios
- `tests/portal_security.rs` (`AC-PORTAL-001`)
- `tests/field_authorization.rs` (`AC-FIELD-001`, `AC-FIELD-003`)
- `tests/concurrency_integrity.rs` (`AC-DEMO-001`)
