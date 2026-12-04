use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::actions::audit;
use crate::models::{ApiKey, User};
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
/// New api key.
pub struct NewApiKey {
    #[validate(required, max_length(255))]
    /// Display name.
    pub name: String,
    /// Scopes.
    pub scopes: Option<String>,
    /// Expires in days.
    pub expires_in_days: Option<i64>,
}

/// Hash token.
pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token))
}

/// Index.
pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<Vec<ApiKey>>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    let keys = ApiKey::query()
        .filter(ApiKey::organization_id.eq(tenant.organization.id))
        .order_by(ApiKey::id.desc())
        .get()
        .await?;

    Ok(Json(keys))
}

/// Store.
pub async fn store(
    user: Authenticated<User>,
    Valid(input): Valid<NewApiKey>,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if !tenant.can("api.manage") {
        laravel::abort!(403, "Your role cannot manage API keys.");
    }

    let token = format!("sk_{}", laravel::str::random(40));
    let expires_at = input
        .expires_in_days
        .map(|days| (laravel::now() + days.days()).timestamp());

    let key = create!(ApiKey {
        organization: &tenant.organization,
        user: &*user,
        name: &input.name,
        token_hash: hash_token(&token),
        scopes: input.scopes.clone(),
        expires_at: expires_at,
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "api_key.created",
        "api_key",
        Some(key.id),
    )
    .await?;

    // The full token is returned exactly once.
    Ok(Json(json!({
        "id": key.id,
        "name": key.name,
        "token": token,
        "scopes": key.scopes,
        "expires_at": key.expires_at,
    })))
}

/// Destroy.
pub async fn destroy(user: Authenticated<User>, key: ApiKey) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if key.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can("api.manage") {
        laravel::abort!(403, "Your role cannot manage API keys.");
    }

    let key_id = key.id;
    let key = key;
    key.delete().await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "api_key.revoked",
        "api_key",
        Some(key_id),
    )
    .await?;

    Ok(Json(json!({ "revoked": key_id })))
}

// ---- Web page ----

/// Web page.
pub async fn web_page(user: Authenticated<User>) -> laravel::Result<laravel::inertia::Page> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    let keys = ApiKey::query()
        .filter(ApiKey::organization_id.eq(tenant.organization.id))
        .order_by(ApiKey::id.desc())
        .get()
        .await?;

    Ok(laravel::inertia::render(
        "Settings/ApiKeys",
        laravel::inertia::props! { keys },
    ))
}

/// Web store.
pub async fn web_store(user: Authenticated<User>, Valid(input): Valid<NewApiKey>) -> laravel::Result<Redirect> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if !tenant.can("api.manage") {
        laravel::abort!(403, "Your role cannot manage API keys.");
    }

    let token = format!("sk_{}", laravel::str::random(40));
    let expires_at = input
        .expires_in_days
        .map(|days| (laravel::now() + days.days()).timestamp());

    create!(ApiKey {
        organization: &tenant.organization,
        user: &*user,
        name: &input.name,
        token_hash: hash_token(&token),
        scopes: input.scopes.clone(),
        expires_at: expires_at,
    })
    .await?;

    // Shown exactly once, through the one-time status flash.
    Ok(Redirect::back().with("status", format!("API key created — copy it now: {token}")))
}

/// Web destroy.
pub async fn web_destroy(user: Authenticated<User>, key: ApiKey) -> laravel::Result<Redirect> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if key.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }

    let key = key;
    key.delete().await?;

    Ok(Redirect::back().with("status", "API key revoked."))
}
