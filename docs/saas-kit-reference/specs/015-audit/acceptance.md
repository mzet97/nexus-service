# Acceptance — SPEC-015

Scenarios are stated in Given/When/Then in `spec.md` (Acceptance Criteria).
Each AC maps to the automated evidence in `verification.md`; no AC is
accepted by manual inspection alone where a test exists.

Evidence summary: tests/admin.rs: project.created audit entry with actor+tenant; reader gate.
