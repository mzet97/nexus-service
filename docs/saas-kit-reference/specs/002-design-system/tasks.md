# Tasks — SPEC-002: Design System

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Commercial landing (pricing, Early Access, SEO/OG) | `Welcome.tsx`, `app.html` | `tests/welcome.rs` + live smoke | IMPLEMENTED |
| T-002 | Capability showcase by edition with live flags | `Features.tsx`, `catalog.rs` | `tests/showcase.rs` | IMPLEMENTED |
| T-003 | Docs system (registry, sidebar/TOC/pager, black Next.js theme) | `resources/js/docs/registry.tsx`, `Docs/Show.tsx` | `tests/showcase.rs` (14 slugs + 404) | IMPLEMENTED |
| T-004 | Authenticated app shell (sidebar, org switcher, command palette) | — | — | PLANNED |
| T-005 | WCAG 2.2 AA audit + white-label config | — | — | PLANNED (SPEC-029) |
