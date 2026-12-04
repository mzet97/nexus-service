# SPEC-002: Design System

- **ID / Status:** SPEC-002 / SPECIFIED
- **Milestone / Edition:** M1 / Community + Pro

## Scope
Professional, minimal, international visual identity. Design tokens, light/dark/system themes, responsive sidebar, contextual header, breadcrumbs, organization switcher (Pro), command palette, notification center, skeleton/empty/error states, toasts, accessible forms/tables/modals, keyboard navigation. Target WCAG 2.2 AA with documented accessibility test results. White-label (app name, logo, favicon, colors, base domain, SEO metadata, support email, institutional links) MUST be configurable from one place, without editing dozens of files.

## Public Pages (M1, commercial-first)
Landing, Features, Pricing (Community vs Pro), FAQ, Documentation, Login, Registration, Forgot/Reset Password, Terms, Privacy (legal texts are templates requiring legal review). Technical SEO: semantic metadata, Open Graph/Twitter cards, sitemap/robots. Only VERIFIED features presented as available.

## Acceptance Criteria
- AC-001: Given the landing page, when shared on social media, then Open Graph title/description/image render correctly.
- AC-002: Given keyboard-only navigation, when traversing primary flows, then focus is visible and modals trap focus accessibly.
