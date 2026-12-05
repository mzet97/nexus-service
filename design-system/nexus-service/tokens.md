# Design Tokens — Nexus Service (`tokens.md`)

## Cores Semânticas
- **Backoffice Dark:**
  - `--nexus-bg`: `#0B0B1A`
  - `--nexus-surface`: `#121226`
  - `--nexus-surface-elevated`: `#1A1A35`
  - `--nexus-border`: `#26264A`
  - `--nexus-primary`: `#7C3AED` (hover `#6D28D9`)
  - `--nexus-text`: `#F4F4F8`
  - `--nexus-muted`: `#94A3B8`
- **Field & Portal Light:**
  - `--field-bg`: `#F4F5F8`
  - `--field-surface`: `#FFFFFF`
  - `--field-border`: `#E2E8F0`
  - `--field-primary`: `#2563EB`
  - `--field-complete`: `#059669`
- **Status Semânticos:**
  - `draft` / `scheduled`: Slate (`zinc`/`slate`)
  - `sent` / `viewed` / `assigned` / `en_route` / `on_site` / `in_progress`: Blue / Violet
  - `paused` / `awaiting_parts` / `awaiting_approval`: Amber
  - `approved` / `completed` / `converted`: Emerald
  - `rejected` / `expired` / `canceled`: Rose / Red

## Tipografia & Escala
- **Sans:** `IBM Plex Sans`, system-ui, sans-serif
- **Mono:** `JetBrains Mono`, ui-monospace (valores financeiros tabulares `tabular-nums`, códigos e IDs)
- **Touch targets (Field):** mínimo `44px × 44px` (`min-h-11`).
