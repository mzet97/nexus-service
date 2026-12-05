# SPEC-036 — Demo Environment Isolation (R0 / R7)

Status: `IN_PROGRESS` (R0).

## Requisitos
- **SEC-036-01 (`FIND-009`):** A conta de demonstração (`demo@example.com`) nunca possui `is_platform_admin = true` e não acessa `/admin` nem `/api/v1/admin/*`.
- **SEC-036-02 (`FIND-017`):** O deploy do Nexus Service usa Service Account e segredos próprios (`nexus-service-run`, `nexus-app-key`, `nexus-database-url`, `nexus-stripe-*`), nunca compartilhando credenciais nem banco de produção do SaaS Kit.
- **FR-036-01:** O seeding de dados demo só ocorre quando `APP_ENV != "production"` ou `NEXUS_DEMO_MODE=true`.

## Critérios de Aceitação
- **AC-DEMO-001:** Given usuário de demonstração (`demo@example.com`), When tentar acessar `/admin` ou `/api/v1/admin/metrics`, Then acesso é negado (404/403).
