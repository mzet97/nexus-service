# Plan — SPEC-017: Public API

- **Spec / Status:** SPEC-017 / APPROVED (retroactive)
- **Approach:** One middleware group behind the stateless token guard; handlers share domain actions with the web surface instead of duplicating rules. The OpenAPI contract is hand-maintained against `src/routes/api.rs` and checked route-by-route at verification time. Rejected: generating docs from annotations the framework doesn't provide (would invent APIs).
- **Surfaces:** `src/routes/api.rs`, `src/http/guards.rs`, `contracts/openapi.yaml`, `/api/capabilities` from the showcase catalog.
- **Test strategy:** HTTP feature tests per resource with guest/role/tenant negatives (`tests/projects.rs`, `tests/organizations.rs`, `tests/members.rs`, `tests/subscriptions.rs`, `tests/showcase.rs`).
