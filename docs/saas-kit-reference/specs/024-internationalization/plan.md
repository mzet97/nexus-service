# Plan — SPEC-024: Internationalization

- **Spec / Status:** SPEC-024 / APPROVED
- **Approach:** Dictionary-first on the client (`resources/js/i18n.ts`, en-US/pt-BR/es-ES) with Intl formatting, and the authoritative preference persisted per user (`user_preferences`) and passed as a prop. Rejected: server-side locale negotiation per request (Inertia props are the kit's data channel) and hard-coded copy in components.
- **Surfaces:** `src/models/user_preference.rs`, `PUT /api/v1/profile/locale`, landing + dashboard i18n, `formatMoney`/`formatDate` helpers.
- **Test strategy:** persistence + validation tests (`tests/profile.rs`); fallback to en-US when no preference exists.
