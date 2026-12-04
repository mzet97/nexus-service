# Plan — SPEC-002: Design System

- **Spec / Status:** SPEC-002 / APPROVED (retroactive)
- **Approach:** Tailwind 4 + Inertia React pages from the skeleton, zinc-based neutral palette, public landing with pricing/Early Access, capability showcase (`/features`) and Next.js-style docs (`/docs/{slug}`, black theme). Rejected: component-library-first build-out before real pages existed.
- **Surfaces:** `resources/js/pages/*`, `resources/views/app.html` (SEO/OG), `src/support/catalog.rs` (showcase source of truth).
- **Test strategy:** page-render tests (`tests/showcase.rs`, `tests/welcome.rs`) + live route verification after each restart.
- **Risks:** announcing unverified features — mitigated by catalog status discipline (available only when implemented + tested).
