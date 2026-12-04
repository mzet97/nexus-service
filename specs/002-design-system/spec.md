# SPEC-002 — Design System (from the approved reference images)

Status: SPECIFIED (M0); tokens land with the first Nexus screens (M1).

Three distinct experiences — never one visual organization for all:

1. **Business admin panel (dark)** — deep navy background (`#0B0B1A`
   family), violet primary (`#7C3AED` family), dark cards with soft
   borders, metric cards with deltas, line/bar/donut charts, left
   sidebar with grouped navigation, top bar with global search and
   organization switcher. Reference: "Vexon" dashboard images.
2. **Technician PWA (light, mobile-first)** — white cards on light gray,
   blue primary actions, big touch targets, evidence capture (photo,
   notes, audio), checklist-first layout, approval green as the terminal
   action. Reference: "FieldServicely" mobile images.
3. **Customer portal (light)** — clean blue/white, self-service cards
   (appointments, work orders, service plans, payments), same layout
   language on desktop and mobile. Reference: "Customer Portal" images.
4. **Automation canvas (dark)** — node graph on dark dotted canvas,
   colored node categories (trigger/condition/action), properties panel
   on selection. Reference: n8n-style workflow image (lands in M4).

Typography and spacing inherit the kit's design tokens (IBM Plex Sans /
JetBrains Mono) until Nexus screens justify a change; accessibility
(WCAG contrast, focus rings, reduced motion) follows the kit baseline.
Dark admin + light field/portal is a deliberate product decision:
office screens live in the dark panel; sunlight-readable field work
lives in the light PWA.
