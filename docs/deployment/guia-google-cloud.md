# Guia de publicação no Google Cloud (Cloud Run)

Guia operacional em português para publicar e operar a demonstração do
Laravel Rust SaaS Kit no Google Cloud. Estado atual: projeto `rust-saas`,
região `us-central1`, faturamento ativo. Nada aqui pede sua senha ou
chaves privadas no chat.

## 1–3. Conta, faturamento e projeto

Você já tem: conta Google autenticada no `gcloud`, projeto `rust-saas`
com faturamento ativo. Para conferir a qualquer momento:

```bash
gcloud auth list
gcloud config get-value project        # rust-saas
gcloud billing projects describe rust-saas
```

## 4–6. CLI, autenticação e APIs

```bash
gcloud --version                       # já instalado nesta máquina
gcloud services list --enabled --project=rust-saas
```

APIs necessárias (já habilitadas): `run`, `artifactregistry`,
`secretmanager`, `iamcredentials`, `sts`, `logging`, `billingbudgets`.

## 7–10. Artifact Registry, service accounts, WIF e GitHub Actions

Tudo isso é criado pelo script idempotente (pode rodar de novo sem
duplicar nada):

```bash
sh infra/gcp/scripts/setup.sh
```

Ele cria: repositório Docker `apps`, contas `saas-kit-run` (runtime, só
lê os segredos do app) e `saas-kit-deployer` (deploy), e a federação
Workload Identity que deixa o GitHub Actions se autenticar **sem chave
JSON** — restrita ao repositório `mzet97/laravel-rust-saas-kit`. As
variáveis do GitHub (`GCP_PROJECT`, `GCP_REGION`, provider e service
account) já estão configuradas no repositório.

## 11. Secret Manager

Segredos existentes: `app-key` (gerada nova para produção),
`database-url` (Neon), `stripe-secret-key` e `stripe-webhook-secret`
(chaves de **teste**). Para atualizar um valor, sem nunca imprimi-lo:

```bash
printf '%s' "NOVO_VALOR" | gcloud secrets versions add database-url --project=rust-saas --data-file=-
```

## 12. Banco de dados (Neon)

A connection string do Neon fica no segredo `database-url`. As
migrations **não** rodam na subida das instâncias: rodam num Cloud Run
Job (`laravel-rust-saas-kit-migrate`) executado pelo pipeline antes da
nova revisão receber tráfego.

## 13–15. Deploy manual e automatizado

Manual (local, para emergências), a partir da raiz do projeto:

```bash
gcloud builds submit --tag us-central1-docker.pkg.dev/rust-saas/apps/laravel-rust-saas-kit:manual .  # ou docker build/push
gcloud run jobs execute laravel-rust-saas-kit-migrate --region us-central1 --wait
gcloud run deploy laravel-rust-saas-kit --image us-central1-docker.pkg.dev/rust-saas/apps/laravel-rust-saas-kit:manual --region us-central1
```

Automatizado (o caminho normal): GitHub → Actions → **Deploy to Google
Cloud Run** → Run workflow. O pipeline compila a imagem, executa as
migrations, publica a nova revisão e roda smoke tests na URL pública.
Deploy automático a cada push na `main` está **desligado** por enquanto,
de propósito.

## 16. URL pública

```bash
gcloud run services describe laravel-rust-saas-kit --region us-central1 --format="value(status.url)"
```

## 17. Logs

```bash
gcloud run services logs read laravel-rust-saas-kit --region us-central1 --limit 50
```

Erros 5xx e cold starts aparecem no Cloud Logging do console do projeto.

## 18. Alertas financeiros

Existe um orçamento de **R$ 50** com alertas em **R$ 5, R$ 10, R$ 25 e
R$ 50** (10/20/50/100%). Alerta **não é** bloqueio automático de
cobrança — ele avisa por e-mail; quem age é você (ver item 20). Para ver:

```bash
gcloud billing budgets list --billing-account=013696-C6A2D4-30F78B
```

## 19. Rollback

Cada deploy cria uma revisão nova sem apagar a anterior. Voltar é mover
o tráfego:

```bash
gcloud run revisions list --service laravel-rust-saas-kit --region us-central1
gcloud run services update-traffic laravel-rust-saas-kit --region us-central1 --to-revisions <REVISAO_ANTERIOR>=100
```

## 20. Remover tudo (parar qualquer cobrança)

```bash
gcloud run services delete laravel-rust-saas-kit --region us-central1
gcloud run jobs delete laravel-rust-saas-kit-migrate --region us-central1
gcloud artifacts repositories delete apps --location us-central1
gcloud secrets list --format="value(name)" | xargs -I{} gcloud secrets delete {} --quiet
```

Com `min-instances 0`, um serviço parado sem tráfego custa ~R$ 0, mas a
remoção acima elimina também registry e segredos. O banco Neon é
removido no painel do Neon.
