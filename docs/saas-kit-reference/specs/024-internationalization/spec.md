# SPEC-024: Internationalization

- **ID / Status:** SPEC-024 / SPECIFIED
- **Milestone / Edition:** M4 / Community + Pro

## Context / Problem / Objectives
An international commercial product needs localized UI, money, dates and plurals with a per-user preference.

## Scope
en-US (primary), pt-BR, es-ES translation keys for all UI strings, locale-aware money/date/number formatting, pluralization, per-user language preference, UTC storage with IANA time zones.

## Out of Scope
RTL layouts, machine-translation pipeline, localized legal documents (templates require human legal review per locale).

## Functional Requirements
- FR-001: All user-visible UI strings MUST go through translation keys; no hard-coded copy in components.
- FR-002: Money/dates MUST format per locale while storage stays UTC + explicit currency.
- FR-003: Language preference MUST persist per user and apply without reload hacks.

## Acceptance Criteria
- AC-001: Given a pt-BR user, when they open the dashboard, then UI, dates and money render in pt-BR formats.
- AC-002: Given a missing translation key, when rendered, then the fallback is en-US and the gap is detectable in tests.

## Dependencies
SPEC-002 design system, SPEC-003 user preferences (to be modeled). Locale strategy re-validated at M4 start.
