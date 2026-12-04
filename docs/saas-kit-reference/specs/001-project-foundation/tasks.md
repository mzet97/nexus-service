# Tasks — SPEC-001: Project Foundation

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Validate CLI/skeleton, promote to root, rename package | commit `e6ced29` | cargo test (skeleton) | VERIFIED |
| T-002 | Health endpoints `/health/live`, `/health/ready` | `src/http/handlers/health.rs` | `tests/projects.rs` health test | VERIFIED |
| T-003 | Compose stack + multi-stage Dockerfile | `compose.yaml`, `Dockerfile` | live smoke (health 200) | IMPLEMENTED |
| T-004 | saas-kit setup/doctor/make:module | `src/bin/saas-kit.rs` | doctor run + generator smoke | IMPLEMENTED |
| T-005 | Community generator + leak scan | `scripts/generate-community.sh` | generator run (scan clean) | IMPLEMENTED |
| T-006 | Community standalone separation | — | — | PLANNED (SPEC-027) |
