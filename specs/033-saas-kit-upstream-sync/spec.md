# SPEC-033 — SaaS Kit Upstream Sync

Status: `IN_PROGRESS` (R0).

## Requisitos
- **FR-033-01:** Documentar integração sustentável (`docs/architecture/saas-kit-integration.md`), baseline exata (`upstream-baseline.md`) e contrato Core ↔ Extensões (`core-extension-contract.md`).
- **SEC-033-01 (`FIND-013`):** Sincronizar `.github/workflows/security.yml` (Gitleaks, `cargo-audit`, `cargo-deny`, `check-security-exceptions.py`, `npm audit`, OSV, Semgrep, Trivy, `actionlint`, `zizmor`, SBOM, Actions pinadas por SHA) e `Dockerfile` distroless do upstream `mzet97/laravel-rust-saas-kit@f7b41fa`.
- **SEC-033-02 (`FIND-018` / `KIT-02`):** Corrigir idempotência/retry transacional em `src/http/handlers/stripe_webhooks.rs`.
- **SEC-033-03 (`FIND-019` / `KIT-01`):** Fechar brecha SSRF IPv6 (`ULA`, `link-local`, `multicast`, `to_ipv4_mapped`) em `src/support/webhooks.rs`.
- **SEC-033-04 (`KIT-06`):** Tornar `TRUSTED_PROXIES` configurável em `src/app.rs`.

## Critérios de Aceitação
- **AC-BILLING-001:** Given um webhook Stripe válido, When entregue repetidamente ou reenviado após falha antes de `processed_at`, Then processa exatamente uma vez sem perda nem duplicação.
