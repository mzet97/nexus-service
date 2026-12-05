# Nexus Service — Design System (`MASTER.md`)

Base normativa do sistema visual e de interação do Nexus Service (SPEC-002 + SPEC-034).

## 1. Princípio das 5 Superfícies Independentes
O Nexus Service **nunca** compartilha um único shell genérico entre todos os públicos:

| Superfície | Público | Tema | Layout |
|---|---|---|---|
| **A. Marketing Website** | Empresas compradoras B2B | Dark Navy `#0B0B1A` + Violet `#7C3AED` | `MarketingLayout` |
| **B. Business Backoffice** | Gestores, comercial, despacho, financeiro | Dark Navy `#0B0B1A` + Cards `#121226` + Violet `#7C3AED` | `BackofficeLayout` |
| **C. Technician Field App** | Técnicos em campo (sol/celular) | Light `#F4F5F8` + Cards `#FFFFFF` + Blue `#2563EB` / Emerald `#059669` | `TechnicianLayout` |
| **D. Customer Portal** | Clientes finais das empresas | Light Clean `#F8FAFC` + Cards `#FFFFFF` + Blue `#1D4ED8` | `PortalLayout` |
| **E. Platform Console** | Administradores do Nexus Service | Dark Slate isolado + Amber/Violet badges | `PlatformConsoleLayout` |

## 2. Regras de Honestidade Comercial (Princípio XV)
- Nunca exibir métricas fictícias ou botões mortos no backoffice.
- Nunca expor `API Keys`, `Webhooks`, `AI Playground`, `Projects` ou `Platform Admin` na navegação principal do gestor empresarial.
- Nunca pedir centavos crus em formulários: sempre usar `MoneyInput` com formatação BRL (`R$`).
- Nunca anunciar página responsiva online como PWA instalável antes do Manifest + Service Worker reais (R3).
