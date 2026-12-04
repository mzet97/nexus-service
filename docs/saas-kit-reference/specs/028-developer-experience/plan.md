# Plan — SPEC-028: Developer Experience

- **Spec / Status:** SPEC-028 / APPROVED (retroactive for CLI/docs slices)
- **Approach:** A std-only CLI binary (runs before the app exists), generators that emit spec+code+tests and print wiring instead of mutating registrations silently, and docs/showcase generated from the same catalog the API serves. Rejected: a Node-based CLI (splits the toolchain) and generators that auto-edit mod files (silent breakage).
- **Surfaces:** `src/bin/saas-kit.rs`, `README.md`, `resources/js/docs/registry.tsx`, `.agents/skills/` (framework skills from skeleton; kit skills expand per milestone).
- **Test strategy:** doctor run, generator smoke test (generated then removed), docs route tests.
