# Acceptance — SPEC-012

Scenarios are stated in Given/When/Then in `spec.md` (Acceptance Criteria).
Each AC maps to the automated evidence in `verification.md`; no AC is
accepted by manual inspection alone where a test exists.

Evidence summary: tests/jobs.rs: prune removes only expired-unaccepted; second run no-op.
