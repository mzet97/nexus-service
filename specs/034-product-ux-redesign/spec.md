# SPEC-034 — Product UX Redesign (R1)

Status: `PLANNED` (abre imediatamente após Gate R0).

## Requisitos
- **FR-034-01:** Criar documentação normativa do Design System em `design-system/nexus-service/{MASTER,tokens,components,patterns,accessibility,pages}.md` fiel à SPEC-002.
- **FR-034-02:** Separar 5 superfícies independentes: Marketing Website (PT-BR B2B honesta), Business Backoffice (Dark Navy `#0B0B1A` + Violet `#7C3AED`), Technician Field App (Light Mobile-First), Customer Portal (Light Auth Session), Platform Console (Admin isolado).
- **FR-034-03 (`FIND-010`):** Reconstruir navegação empresarial em PT-BR; mover `API Keys`/`Webhooks` para Configurações Avançadas; remover `Projects` e `AI Playground` do menu principal operacional.
- **FR-034-04 (`FIND-016`):** Dashboard operacional com métricas reais (`approved + converted` somados via SQL, `tokio::try_join!`, Onboarding Empresarial, zero métricas falsas).
- **FR-034-05 (`FIND-007`/`FIND-008`):** Input monetário em Reais (`MoneyInput`, nunca digitar centavos crus) e remoção de claims falsas de PWA instalável ou módulos não implementados na landing.

## Validação Visual Obrigatória
- Playwright nos 5 viewports (`1440×900`, `1280×800`, `768×1024`, `390×844`, `360×800`) com evidências em `docs/screenshots/{desktop,mobile,portal,technician,admin}/`.
