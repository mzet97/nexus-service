# Acceptance — SPEC-016

Scenarios are stated in Given/When/Then in `spec.md` (Acceptance Criteria).
Each AC maps to the automated evidence in `verification.md`; no AC is
accepted by manual inspection alone where a test exists.

Evidence summary: tests/admin.rs: non-admin 404 on /admin and /admin/audit; admin 200.
