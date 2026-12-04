#!/bin/sh
# Idempotent GCP bootstrap for SPEC-030 (project rust-saas, us-central1).
# Creates only free-tier resources: Artifact Registry repo, service
# accounts, Workload Identity Federation for GitHub Actions, and Secret
# Manager containers (values are added separately, never by this script).
# Safe to re-run: every step checks before creating.
set -eu

PROJECT="${GCP_PROJECT:-rust-saas}"
REGION="${GCP_REGION:-us-central1}"
REPO_OWNER_REPO="${GITHUB_REPO:-mzet97/laravel-rust-saas-kit}"
RUN_SA="saas-kit-run@${PROJECT}.iam.gserviceaccount.com"
DEPLOYER_SA="saas-kit-deployer@${PROJECT}.iam.gserviceaccount.com"

echo "== APIs =="
gcloud services enable run.googleapis.com artifactregistry.googleapis.com \
    secretmanager.googleapis.com iamcredentials.googleapis.com \
    sts.googleapis.com logging.googleapis.com --project="$PROJECT"

echo "== Artifact Registry (docker, ${REGION}) =="
gcloud artifacts repositories describe apps --location="$REGION" --project="$PROJECT" >/dev/null 2>&1 ||
    gcloud artifacts repositories create apps --repository-format=docker \
        --location="$REGION" --project="$PROJECT" \
        --description="Laravel Rust SaaS Kit images"

echo "== Service accounts =="
for sa in saas-kit-run saas-kit-deployer; do
    gcloud iam service-accounts describe "${sa}@${PROJECT}.iam.gserviceaccount.com" \
        --project="$PROJECT" >/dev/null 2>&1 ||
        gcloud iam service-accounts create "$sa" --project="$PROJECT" \
            --display-name="Laravel Rust SaaS Kit ${sa}"
done

echo "== Runtime SA: read only the app secrets =="
for secret in app-key database-url stripe-secret-key stripe-webhook-secret; do
    gcloud secrets describe "$secret" --project="$PROJECT" >/dev/null 2>&1 ||
        gcloud secrets create "$secret" --project="$PROJECT" --replication-policy=automatic
    gcloud secrets add-iam-policy-binding "$secret" --project="$PROJECT" \
        --member="serviceAccount:${RUN_SA}" --role="roles/secretmanager.secretAccessor" >/dev/null
done

echo "== Deployer SA roles (deploy + act as runtime SA) =="
for role in roles/run.admin roles/artifactregistry.writer roles/iam.serviceAccountUser; do
    gcloud projects add-iam-policy-binding "$PROJECT" \
        --member="serviceAccount:${DEPLOYER_SA}" --role="$role" >/dev/null
done

echo "== Workload Identity Federation for GitHub =="
gcloud iam workload-identity-pools describe github --location=global --project="$PROJECT" >/dev/null 2>&1 ||
    gcloud iam workload-identity-pools create github --location=global \
        --project="$PROJECT" --display-name="GitHub Actions"

gcloud iam workload-identity-pools providers describe github-actions \
    --workload-identity-pool=github --location=global --project="$PROJECT" >/dev/null 2>&1 ||
    gcloud iam workload-identity-pools providers create-oidc github-actions \
        --workload-identity-pool=github --location=global --project="$PROJECT" \
        --display-name="GitHub Actions OIDC" \
        --issuer-uri="https://token.actions.githubusercontent.com" \
        --attribute-mapping="google.subject=assertion.sub,attribute.repository=assertion.repository,attribute.ref=assertion.ref" \
        --attribute-condition="assertion.repository == '${REPO_OWNER_REPO}'"

PROJECT_NUMBER=$(gcloud projects describe "$PROJECT" --format="value(projectNumber)")
gcloud iam service-accounts add-iam-policy-binding "$DEPLOYER_SA" --project="$PROJECT" \
    --member="principalSet://iam.googleapis.com/projects/${PROJECT_NUMBER}/locations/global/workloadIdentityPools/github/attribute.repository/${REPO_OWNER_REPO}" \
    --role="roles/iam.workloadIdentityUser" >/dev/null

echo
echo "GitHub secrets/variables to set (gh commands):"
echo "  gh variable set GCP_WORKLOAD_IDENTITY_PROVIDER --body \"projects/${PROJECT_NUMBER}/locations/global/workloadIdentityPools/github/providers/github-actions\""
echo "  gh variable set GCP_DEPLOYER_SERVICE_ACCOUNT --body \"${DEPLOYER_SA}\""
echo "  gh variable set GCP_PROJECT --body \"${PROJECT}\""
echo "  gh variable set GCP_REGION --body \"${REGION}\""
echo "Done. Secret VALUES (app-key, database-url, stripe-*) are added with add-secret-values.sh, never here."
