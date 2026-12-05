# Known Limitations — Nexus Service

Atualizado em 2026-12-04 após conclusão dos gates **R0** e **R1** (Princípio XI — *Evidence-Based Development*).

1. **Framework 0.x (`laravel-rust 0.1.4`):** ainda em versão beta; quebras de API antes da 1.0 exigem validação por testes de compilação a cada upgrade. Migrations são estritamente *forward-only*.
2. **Advisories transitivos do framework (`.cargo/audit.toml` / `.security-advisories.toml`):** 10 advisories `RUSTSEC-2026-*` na pilha `rustls 0.21` / `h2 0.3` / `lru 0.12` pinada pelo `laravel-rust 0.1.4` permanecem rastreados com aprovação e expiração de 90 dias (`python3 scripts/check-security-exceptions.py`), mitigados parcialmente pelo término de TLS no Cloud Run.
3. **DNS Rebinding em Webhooks de saída:** `src/support/webhooks.rs` bloqueia IPs privados/loopback/link-local/CGNAT/ULA/IPv4-mapped IPv6, mas resolução com pinagem de IP no transporte HTTP permanece risco residual até suporte do cliente HTTP.
4. **Visão de campo `/field` é online (`FIND-008`):** ainda não possui Web App Manifest, Service Worker nem fila offline IndexedDB (planejados para R3 / SPEC-017 e R6 / SPEC-018).
5. **Relatório técnico é imprimível via navegador (`FIND-015`):** geração real de PDF persistido em Rust entra em R2/R3 (SPEC-021).
6. **Orçamentos ainda aceitam 1 item inicial na UI (`FIND-007`):** editor multi-item com descontos, catálogo e revisões entra em R2 (SPEC-005).
7. **Execução assíncrona no Cloud Run (ADR-014):** o serviço HTTP roda com `min-instances 0`; o provisionamento do Cloud Run Job `nexus-service-worker` + Cloud Scheduler depende de autorização explícita do proprietário antes de R4.
8. **Storage persistente em produção:** exige bucket S3/GCS configurado via env antes de habilitar evidências de campo em produção (filesystem do Cloud Run é efêmero).
9. **API Keys multi-org (`KIT-05`):** endpoints herdados `/api/v1/*` ainda resolvem `initial_for_user`; propagação de `organization_id` da `ApiKey` está mapeada para backport coordenado com o SaaS Kit.
10. **Revisão jurídica pendente:** `LICENSE` e `COMMERCIAL-LICENSE-FAQ.md` da fundação SaaS Kit são minutas sujeitas à revisão jurídica.
