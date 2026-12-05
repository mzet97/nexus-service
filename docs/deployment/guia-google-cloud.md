# Guia de Publicação e Operação no Google Cloud (Cloud Run) — Nexus Service

Guia operacional em português para publicar, monitorar e rotacionar segredos do **Nexus Service** no Google Cloud Run.

- **Projeto GCP:** `rust-saas` · **Região:** `us-central1`
- **Serviço Cloud Run:** `nexus-service`
- **URL pública ativa:** https://nexus-service-owd2wt6pnq-uc.a.run.app
- **Job de migrations:** `nexus-service-migrate`
- **Service Account de runtime (isolada):** `nexus-service-run@rust-saas.iam.gserviceaccount.com`
- **Imagem Docker (Artifact Registry):** `us-central1-docker.pkg.dev/rust-saas/apps/nexus-service`

---

## 1. Isolamento de Identidade e Segredos (`FIND-017`)

O Nexus Service utiliza conta de serviço e segredos dedicados, separados do `laravel-rust-saas-kit`:

- **Runtime SA:** `nexus-service-run@rust-saas.iam.gserviceaccount.com` possui `roles/secretmanager.secretAccessor` **exclusivamente** nos 4 segredos abaixo (menor privilégio).
- **Segredos no Secret Manager:**
  - `nexus-app-key` — chave CSPRNG exclusiva do Nexus Service (sessões/cookies isolados)
  - `nexus-database-url` — connection string PostgreSQL (Neon)
  - `nexus-stripe-secret-key` — chave Stripe (Platform Billing)
  - `nexus-stripe-webhook-secret` — segredo de assinatura de webhooks Stripe

Para rotacionar qualquer segredo sem imprimir o valor no terminal:

```bash
printf '%s' "NOVO_VALOR" | gcloud secrets versions add nexus-database-url --project=rust-saas --data-file=-
```

> **Recomendação antes de clientes pagantes:** apontar `nexus-database-url` para um banco/projeto Neon exclusivo do Nexus Service (evitando compartilhar o banco com o ambiente do `laravel-rust-saas-kit`) e configurar `FILESYSTEM_DISK=s3` para persistência de evidências de OS (o filesystem do Cloud Run é efêmero).

---

## 2. Deploy Automatizado (GitHub Actions — Manual-First)

O pipeline está em `.github/workflows/deploy-google-cloud.yml` e usa autenticação OIDC via Workload Identity Federation (sem chaves JSON).

Para publicar uma nova revisão a partir da `main`:

```bash
gh workflow run deploy-google-cloud.yml -R mzet97/nexus-service --ref main \
  -f run_migrations=true \
  -f demo_mode=false
```

Etapas executadas pelo pipeline:
1. Build multi-stage do `Dockerfile` (Node 24 Vite + Rust 1.99 `--release --locked` + runtime `gcr.io/distroless/cc-debian13:nonroot`) e push por SHA + `latest`.
2. Atualização e execução do Cloud Run Job `nexus-service-migrate` (`migrate --force`).
3. Deploy do serviço `nexus-service` com `APP_ENV=production`, `APP_DEBUG=false`, `NEXUS_DEMO_MODE=false` (padrão), `min-instances=0`, `max-instances=2`, `512Mi`.
4. Atualização automática de `APP_URL` para a URL do serviço e smoke tests (`/health/live`, `/api/health/ready`, `/`).

---

## 3. Verificação, Logs e Operação

```bash
# Conferir URL, revisão ativa e conta de serviço
gcloud run services describe nexus-service \
  --project=rust-saas --region=us-central1 \
  --format="table(status.url,status.latestReadyRevisionName,spec.template.spec.serviceAccountName)"

# Ler logs recentes
gcloud run services logs read nexus-service --project=rust-saas --region=us-central1 --limit=50

# Executar migrations manualmente (quando necessário)
gcloud run jobs execute nexus-service-migrate --project=rust-saas --region=us-central1 --wait

# Smoke checks rápidos
URL=$(gcloud run services describe nexus-service --project=rust-saas --region=us-central1 --format="value(status.url)")
curl -sf "$URL/health/live"
curl -sf "$URL/api/health/ready"
curl -sf -o /dev/null -w "%{http_code}\n" "$URL/manifest.webmanifest"
```

---

## 4. Execução Assíncrona (ADR-014)

Como o serviço HTTP roda com `min-instances=0` para controle de custos, filas persistentes e o agendamento diário de preventivas (`src/console/mod.rs`) em produção contínua requerem o provisionamento opcional de um Cloud Run Job `nexus-service-worker` acionado pelo Cloud Scheduler — consulte `docs/decisions/adr-014-cloud-run-async-execution.md`.
