# Catálogo de Componentes — Nexus Service (`components.md`)

Componentes reutilizáveis padronizados em `resources/js/components/nexus/`:
- `PageHeader` — título, subtítulo, breadcrumbs e slot de ações primárias.
- `StatCard` — KPI executivo com valor tabular, ícone Lucide e legenda semântica (nunca delta inventado).
- `StatusBadge` — badge padronizado em PT-BR para todos os estados de `Quote` e `WorkOrder`.
- `EmptyState` — estado vazio acionável com ícone, descrição objetiva e CTA.
- `MoneyInput` — entrada monetária em Reais (`R$`) convertida com precisão inteira para `*_cents` (hidden input) sem uso de float na persistência.
- `PermissionGuard` — ocultação visual de ações por permissão (sempre espelhada por autorização obrigatória no backend).
- `ConfirmDialog` — confirmação explícita acessível para ações destrutivas ou críticas.

Layouts independentes em `resources/js/layouts/`:
- `BackofficeLayout` (substitui o antigo menu dev do `AppLayout`)
- `MarketingLayout`
- `TechnicianLayout`
- `PortalLayout`
- `PlatformConsoleLayout`
