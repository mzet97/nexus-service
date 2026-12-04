# Verification — SPEC-027 (fair-code verification pass)

- **Date:** 2026-12-02
- **Clause consistency:** threshold (US$10,000/month), rate (1%), due window (30 days) identical in LICENSE, COMMERCIAL-LICENSE-FAQ.md, README.md and ADR-013 — enforced by `scripts/check-licensing.sh` (CI), including a proven negative test (rate tampered in a copy -> audit fails).
- **Stale claims removed:** landing footer ("Community edition (MIT...)") and Features subtitle ("Planned commercial release — not yet sold") corrected; old drafts remain only as SUPERSEDED history; LICENSE.md identified as the upstream skeleton MIT in THIRD_PARTY_NOTICES.md.
- **Artifacts:** regenerated tarballs inspected — both carry LICENSE + FAQ; the community artifact excludes LICENSE-PRO-DRAFT; no secrets. Still unpublished.
- **Not verified:** legal enforceability/tax treatment of the donation duty and the donation channel — external counsel items, recorded in the release checklist and never claimed here.
