use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::models::{User, WebhookDelivery, WebhookEndpoint};
use crate::support::tenancy::TenantContext;
use crate::support::webhooks;

#[laravel::input]
#[validate(authenticated)]
/// New webhook endpoint.
pub struct NewWebhookEndpoint {
    #[validate(required, max_length(2048))]
    /// Url.
    pub url: String,
    /// Events.
    pub events: Option<String>,
}

/// Index.
pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<Vec<WebhookEndpoint>>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    let endpoints = WebhookEndpoint::query()
        .filter(WebhookEndpoint::organization_id.eq(tenant.organization.id))
        .order_by(WebhookEndpoint::id.desc())
        .get()
        .await?;

    Ok(Json(endpoints))
}

/// Store.
pub async fn store(
    user: Authenticated<User>,
    Valid(input): Valid<NewWebhookEndpoint>,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if !tenant.can("webhooks.manage") {
        laravel::abort!(403, "Your role cannot manage webhooks.");
    }

    if let Err(reason) = webhooks::validate_destination(&input.url) {
        laravel::abort!(422, "{}", reason);
    }

    let secret = format!("whsec_{}", laravel::str::random(32));

    let endpoint = create!(WebhookEndpoint {
        organization: &tenant.organization,
        user: &*user,
        url: &input.url,
        secret: &secret,
        events: input.events.clone(),
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "webhook.created",
        "webhook_endpoint",
        Some(endpoint.id),
    )
    .await?;

    Ok(Json(json!({
        "id": endpoint.id,
        "url": endpoint.url,
        "events": endpoint.events,
        "secret": secret,
    })))
}

/// Destroy.
pub async fn destroy(user: Authenticated<User>, endpoint: WebhookEndpoint) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if endpoint.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can("webhooks.manage") {
        laravel::abort!(403, "Your role cannot manage webhooks.");
    }

    let endpoint_id = endpoint.id;
    let endpoint = endpoint;
    endpoint.delete().await?;

    Ok(Json(json!({ "deleted": endpoint_id })))
}

/// Deliveries.
pub async fn deliveries(
    user: Authenticated<User>,
    endpoint: WebhookEndpoint,
) -> laravel::Result<Json<Vec<WebhookDelivery>>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if endpoint.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }

    let deliveries = WebhookDelivery::query()
        .filter(WebhookDelivery::webhook_endpoint_id.eq(endpoint.id))
        .order_by(WebhookDelivery::id.desc())
        .limit(50)
        .get()
        .await?;

    Ok(Json(deliveries))
}

// ---- Web page ----

/// Web page.
pub async fn web_page(user: Authenticated<User>) -> laravel::Result<laravel::inertia::Page> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    let endpoints = WebhookEndpoint::query()
        .filter(WebhookEndpoint::organization_id.eq(tenant.organization.id))
        .order_by(WebhookEndpoint::id.desc())
        .get()
        .await?;

    Ok(laravel::inertia::render(
        "Settings/Webhooks",
        laravel::inertia::props! { endpoints },
    ))
}

/// Web store.
pub async fn web_store(
    user: Authenticated<User>,
    Valid(input): Valid<NewWebhookEndpoint>,
) -> laravel::Result<Redirect> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if !tenant.can("webhooks.manage") {
        laravel::abort!(403, "Your role cannot manage webhooks.");
    }
    if let Err(reason) = webhooks::validate_destination(&input.url) {
        laravel::abort!(422, "{}", reason);
    }

    let secret = format!("whsec_{}", laravel::str::random(32));
    create!(WebhookEndpoint {
        organization: &tenant.organization,
        user: &*user,
        url: &input.url,
        secret: &secret,
        events: input.events.clone(),
    })
    .await?;

    Ok(Redirect::back().with(
        "status",
        format!("Webhook created — signing secret (shown once): {secret}"),
    ))
}

/// Web destroy.
pub async fn web_destroy(user: Authenticated<User>, endpoint: WebhookEndpoint) -> laravel::Result<Redirect> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if endpoint.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }

    let endpoint = endpoint;
    endpoint.delete().await?;

    Ok(Redirect::back().with("status", "Webhook deleted."))
}
