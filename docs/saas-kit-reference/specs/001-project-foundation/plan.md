# Plan — SPEC-001: Project Foundation

- **Spec / Status:** SPEC-001 / APPROVED (retroactive, 2026-12-02)
- **Approach:** Official skeleton via Laravel CLI 0.3.0 (`laravel-rust 0.1.4`), installer inspected before execution, skeleton promoted to repo root and renamed. Rejected: hand-rolled Axum app (loses framework conventions) and imposing a custom `src/modules/` tree over the skeleton layout.
- **Surfaces:** `Cargo.toml`, `src/app.rs`, `compose.yaml`, `Dockerfile`, health handlers, `saas-kit` CLI (`src/bin/saas-kit.rs`), CI (`.github/workflows/ci.yml`).
- **Test strategy:** skeleton tests + health/showcase tests; `doctor` as executable environment verification.
- **Risks:** 0.x beta API drift — mitigated by version pin, lockfiles and compile proofs per milestone.
