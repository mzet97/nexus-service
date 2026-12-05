# Threat Model (STRIDE) — Nexus Service (`R0`–`R4` Verified)

Atualizado em 2026-12-05. Nenhum controle é declarado sem evidência em código e testes automatizados (Princípio XI).

## Resumo por Categoria STRIDE

- **Spoofing:** autenticação nativa Laravel Rust, `Throttle` em login/registro/reset/portal, regeneração de sessão, cookies `Secure`/`HttpOnly`/`SameSite`, CSRF nativo, magic links CSPRNG (`laravel::str::random(48)`) de uso único (15 min) trocados por `PortalSession` isolada.
- **Tampering:** webhooks Stripe assinados + idempotência transacional sob `FOR UPDATE`; conversões críticas (`quotes::convert`, `pipeline::convert_quote`, `scheduling::dispatch`, `work_orders::transition`, `tickets::escalate`, `preventive::generate_for_plan`) dentro de `db::transaction_with_attempts(3)` + `lock_for_update()` + `UNIQUE`/`CHECK`/FKs no PostgreSQL; checklists idempotentes (`expected_version`, `operation_id`).
- **Repudiation:** `audit_logs` append-only cobrindo mutações de CRM, propostas, overrides de conflito de agenda, contratos, chamados, ativos, evidências e acessos ao portal (sem gravar segredos).
- **Information Disclosure:** queries sempre filtradas por `organization_id`, `404` cross-tenant (em vez de `403`), isolamento por `assigned_user_id` para técnicos em campo, DTOs e PDFs externos do portal sem `unit_cost_cents`/`cost_total_cents`/rascunhos, QR de ativos exigindo autenticação + tenant match (`/assets/qr/{code}` → `/login` se anônimo, `404` se cross-tenant), `Cache-Control: private, no-store` em evidências e PDFs, `Referrer-Policy: no-referrer` em magic links, CSV com neutralização de *Formula Injection* (`csv_safe_cell`), Service Worker `/sw.js` que **nunca** cacheia HTML/Inertia/API/evidências.
- **Denial of Service:** `Throttle` por bucket nas rotas públicas/auth/portal/API/AI, validação estrita de tamanho (5 MiB) e MIME allowlist em evidências, paginação server-side e eliminação de N+1 em listagens.
- **Elevation of Privilege:** RBAC tipado (`enum Role` + `enum Permission` em `src/support/authorization.rs`), `TenantContext::active_for_write` proibindo fallback silencioso de tenant, bloqueio de reabertura de OS concluída sem `FieldOrdersReopen`, conta demo com `is_platform_admin = false` + guarda `APP_ENV`/`NEXUS_DEMO_MODE`, bloqueio SSRF IPv4 + IPv6 (ULA, link-local, multicast, CGNAT, IPv4-mapped), runtime distroless `nonroot` e Service Account dedicada `nexus-service-run` no GCP com acesso restrito aos 4 segredos `nexus-*`.

## Matriz de Controles por Módulo

| Módulo | Principais Ameaças | Controles Verificados Hoje | Residual / Planejado |
|---|---|---|---|
| Identity & Tenancy | Spoofing, IDOR, fallback silencioso de tenant | Sessão Laravel Rust, `Throttle`, `TenantContext::active_for_write`, `404` cross-tenant | MFA, passkeys, backport `KIT-05` em API keys |
| RBAC & Field Service | Técnico ver/editar OS de colegas ou reabrir OS encerrada | `Role`/`Permission` tipados, filtro `assigned_user_id`, bloqueio terminal + `FieldOrdersReopen` | Papéis customizados por tenant |
| Customer Portal | Vazamento de token em URL/logs/Referer, vazamento de custo | `POST` transacional, flash `no-store`, magic link 15m single-use, `PortalSession` `HttpOnly`, `no-referrer`, PDF sem custos | Login opcional por conta de cliente (`portal_users`) |
| Commercial & CRM | Race condition na conversão, overflow monetário, CSV injection | `FOR UPDATE` + `UNIQUE(quote_id)`, `checked_mul`/`checked_add`, validação CPF/CNPJ, `csv_safe_cell` | Assinatura eletrônica avançada |
| Scheduling & Preventive | Double-booking de técnico, duplicidade de OS preventiva | `FOR UPDATE` + `409 Conflict` + override auditado, `UNIQUE(preventive_plan_id, preventive_period_key)` | Worker Cloud Run Job dedicado (ADR-014) |
| Assets & Evidences | Acesso público via QR, path traversal, upload XSS | `/assets/qr/{code}` autenticado + tenant `404`, rejeição `/`, `\`, `..`, MIME allowlist, `nosniff`, disco privado | Bucket S3/GCS dedicado em produção |
| PWA (`/sw.js`) | Cache de dados autenticados em dispositivo compartilhado | Allowlist estrita apenas para `/manifest.webmanifest`, `/icons/*`, `/build/assets/*`; `X-Inertia` e HTML nunca entram no cache | Limpeza de IndexedDB no logout (SPEC-018) |
| Webhooks & Billing | SSRF IPv4/IPv6, replay/perda de evento Stripe | Denylist IPv4/IPv6 completa, transação + `FOR UPDATE` + retry quando `processed_at IS NULL` | Pinagem de IP contra DNS rebinding |
| Cloud Run & Supply Chain | Segredos compartilhados, container privilegiado, CVEs | SA `nexus-service-run` + `nexus-*` secrets, distroless `nonroot`, SHA pinning em CI, `security.yml` + `deny.toml` + `gitleaks` | Banco Neon exclusivo + rotação periódica |
