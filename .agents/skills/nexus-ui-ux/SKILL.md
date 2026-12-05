---
name: nexus-ui-ux
description: Enforces Nexus Service B2B UX/UI architecture: 5 independent surfaces, SPEC-002 dark-violet backoffice vs light field/portal, Portuguese-BR commercial language, and zero fake features.
---

# Nexus UI/UX

## Objetivo
Garantir aparência e fluxo de software empresarial B2B real, separado do visual/navegação genérica de starter kit.

## Superfícies Independentes
1. **Marketing Website** (`MarketingLayout`): B2B PT-BR honesta (nunca anunciar módulos não implementados em planos ativos; sem termos dev do SaaS Kit).
2. **Business Backoffice** (`BackofficeLayout`): Dark Navy (`#0B0B1A`) + Violet (`#7C3AED`), navegação agrupada por área de negócio (Comercial, Operações, Configurações), sem `Projects`, `API Keys` ou `AI Playground` no menu principal.
3. **Technician Field App** (`TechnicianLayout`): Light mode legível sob sol, mobile-first, alvos de toque >= 44px, barra inferior.
4. **Customer Portal** (`PortalLayout`): Light clean blue/white, sessão isolada de cliente externo, zero exposição de dados internos/custos.
5. **Platform Console** (`PlatformConsoleLayout`): Exclusivo para Platform Admin.

## Padrões Proibidos
- Pedir valores em centavos crus ao usuário (usar `MoneyInput` em BRL).
- Chamar página responsiva sem Manifest/SW de PWA instalável.
- Exibir métricas inventadas ou botões sem implementação real.
