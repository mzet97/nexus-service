# Tasks — SPEC-027: Commercial Distribution

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Community/Pro separation via Cargo feature `pro` (default on) | Cargo.toml [features], cfg gating across modules/routes/tests | cargo test (78 Pro) + cargo test --no-default-features (15 Community) | VERIFIED |
| T-002 | Leak-scan generator | scripts/generate-community.sh | scan run clean | IMPLEMENTED |
| T-003 | CI matrix for both editions | .github/workflows/ci.yml | CI definition | IMPLEMENTED |
| T-004 | Physical packaging (trimmed Pro migrations, exact-path denylist) + standalone proof | scripts/generate-community.sh, scripts/pro-denylist.txt | generated dist passes 21 Community tests standalone | VERIFIED |
| T-005 | External checkout/delivery integration | — | — | PLANNED (owner authorization) |
