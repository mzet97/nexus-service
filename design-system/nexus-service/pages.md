# Mapa de Páginas por Superfície (`pages.md`)

| Rota | Superfície | Componente | Status R1 |
|---|---|---|---|
| `/` | Marketing | `Welcome.tsx` | Refatorada PT-BR honesta (sem prometer módulos futuros como prontos) |
| `/dashboard` | Backoffice | `Dashboard.tsx` | Métricas reais + `approved + converted` + Onboarding Empresarial |
| `/customers` | Backoffice | `Crm/Customers.tsx` | CRM com `POST` portal magic-link + banner de cópia única |
| `/quotes` | Backoffice | `Sales/Quotes.tsx` | Orçamentos com `MoneyInput` em R$ + transições e conversão atômica |
| `/work-orders` | Backoffice | `FieldService/WorkOrders.tsx` | OS com checklists idempotentes e status PT-BR |
| `/work-orders/{id}/report` | Backoffice / Print | `FieldService/Report.tsx` | Relatório técnico imprimível (fallback até PDF Rust em R2/R3) |
| `/field` | Technician | `Field/Index.tsx` | App mobile-first claro, filtrado por técnico, checklist idempotente |
| `/portal` | Customer Portal | `Portal/Show.tsx` | Sessão isolada em cookie `HttpOnly`, aprovação/rejeição + logout |
| `/admin`, `/admin/audit` | Platform Console | `Admin/*.tsx` | Layout isolado de super-admin |
