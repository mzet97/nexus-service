# ADR-006: React + Inertia Frontend

- **Status:** Accepted

**Context.** The kit targets Laravel-style server-driven development with a modern SPA feel, without maintaining a separate public web API for its own UI.

**Decision.** React 19 + TypeScript (strict) + Inertia 3 on Vite/Tailwind, pages rendered from Rust handlers with shared props. The public REST API (`/api/v1`) exists for external clients, not as the UI's data layer.

**Alternatives.** A standalone Next.js frontend (rejected: splits routing/auth and duplicates the stack the buyer must learn); Vue/Svelte starters (framework-supported, but one reference frontend keeps docs/tests coherent).

**Consequences.** UI state flows through Inertia props; SEO/social metadata are set server-side (`app.html` + Head support); frontend gates are `types:check`, `check` (lint/format) and `build` in CI.
