use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::{audit, billing};
use crate::models::User;
use crate::support::billing::{FakePaymentProvider, SubscriptionStatus};
use crate::support::tenancy::TenantContext;
use crate::workflows::trial_lifecycle::TrialLifecycle;

#[laravel::input]
#[validate(authenticated)]
/// Subscribe request.
pub struct SubscribeRequest {
    #[validate(required)]
    /// Plan slug.
    pub plan_slug: String,
}

/// Show subscription.
pub async fn show_subscription(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    let plan = billing::plan_for_organization(tenant.organization.id).await?;
    let subscription = billing::current_subscription(tenant.organization.id).await?;

    Ok(Json(json!({
        "plan_slug": plan.slug,
        "status": subscription.as_ref().map(|s| s.status.as_str()).unwrap_or("none"),
        "provider": subscription.as_ref().map(|s| s.provider.as_str()).unwrap_or("none"),
    })))
}

/// Subscribe.
pub async fn subscribe(
    user: Authenticated<User>,
    Valid(input): Valid<SubscribeRequest>,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if !tenant.can("billing.manage") {
        laravel::abort!(403, "Your role cannot manage billing.");
    }

    // With Stripe configured, subscribing means a hosted Checkout
    // session; the subscription only becomes active from webhooks.
    if let Ok(stripe) = crate::support::stripe::StripeProvider::from_env() {
        let plan = match billing::plan_by_slug(&input.plan_slug) {
            Some(plan) => plan,
            None => laravel::abort!(422, "Unknown plan."),
        };

        let customer_id = stripe.create_customer(&user.email, &user.name).await?;
        let (success_url, cancel_url) = crate::support::stripe::checkout_urls();
        let session = stripe
            .create_checkout_session(
                &customer_id,
                plan.name,
                &plan.monthly,
                &success_url,
                &cancel_url,
                tenant.organization.id,
            )
            .await?;

        let mut subscription = billing::subscribe(&tenant.organization, &input.plan_slug, "stripe").await?;
        laravel::model::update!(subscription {
            provider_customer_id: Some(customer_id),
        })
        .await?;

        audit::record(
            Some(user.id),
            Some(tenant.organization.id),
            "subscription.checkout_started",
            "subscription",
            Some(subscription.id),
        )
        .await?;

        return Ok(Json(json!({
            "id": subscription.id,
            "plan_slug": subscription.plan_slug,
            "status": subscription.status,
            "provider": "stripe",
            "checkout_url": session.url,
        })));
    }

    // Otherwise only the fake provider is available — and it is
    // hard-forbidden in production.
    let app_env = laravel::config().app.env.to_string();
    if FakePaymentProvider::ensure_allowed(&app_env).is_err() {
        laravel::abort!(503, "No payment provider is configured.");
    }

    let subscription = billing::subscribe(&tenant.organization, &input.plan_slug, "fake").await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "subscription.created",
        "subscription",
        Some(subscription.id),
    )
    .await?;

    // Durable trial lifecycle (SPEC-013 Workflow 2), once per subscription.
    TrialLifecycle {
        subscription_id: subscription.id,
    }
    .start()
    .unique(format!("trial.{}", subscription.id))
    .await?;

    Ok(Json(json!({
        "id": subscription.id,
        "plan_slug": subscription.plan_slug,
        "status": subscription.status,
        "provider": subscription.provider,
    })))
}

/// Cancel.
pub async fn cancel(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if !tenant.can("billing.manage") {
        laravel::abort!(403, "Your role cannot manage billing.");
    }

    let Some(subscription) = billing::current_subscription(tenant.organization.id).await? else {
        laravel::abort!(404);
    };

    let subscription = billing::transition(subscription, SubscriptionStatus::Canceled).await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "subscription.canceled",
        "subscription",
        Some(subscription.id),
    )
    .await?;

    Ok(Json(json!({ "status": subscription.status })))
}

#[laravel::input]
#[validate(authenticated)]
/// Asaas pix request.
pub struct AsaasPixRequest {
    #[validate(required, max_length(255))]
    /// Customer name.
    pub customer_name: String,
    #[validate(required, email)]
    /// Customer email.
    pub customer_email: String,
    /// Value cents.
    pub value_cents: i64,
}

/// Optional Brazilian Pix charge via Asaas (SPEC-007). Refuses with 503
/// when no Asaas key is configured; never confirms payment locally —
/// confirmation arrives by webhook (SPEC-018) once keys exist.
pub async fn asaas_pix(
    user: Authenticated<User>,
    Valid(input): Valid<AsaasPixRequest>,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if !tenant.can("billing.manage") {
        laravel::abort!(403, "Your role cannot manage billing.");
    }

    let provider = match crate::support::asaas::AsaasProvider::from_env() {
        Ok(provider) => provider,
        Err(reason) => laravel::abort!(503, "{}", reason),
    };

    if input.value_cents <= 0 {
        laravel::abort!(422, "value_cents must be positive.");
    }

    let charge = provider
        .create_pix_charge(
            &input.customer_name,
            &input.customer_email,
            &crate::support::billing::Money::new(input.value_cents, "BRL"),
        )
        .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "payment.pix_created",
        "asaas_charge",
        None,
    )
    .await?;

    Ok(Json(json!({
        "id": charge.id,
        "status": charge.status,
        "provider": "asaas",
    })))
}

/// Portal.
pub async fn portal(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if !tenant.can("billing.manage") {
        laravel::abort!(403, "Your role cannot manage billing.");
    }

    let stripe = match crate::support::stripe::StripeProvider::from_env() {
        Ok(stripe) => stripe,
        Err(reason) => laravel::abort!(503, "{}", reason),
    };

    let Some(subscription) = billing::current_subscription(tenant.organization.id).await? else {
        laravel::abort!(404);
    };
    let Some(customer_id) = subscription.provider_customer_id.clone() else {
        laravel::abort!(422, "This subscription has no Stripe customer.");
    };

    let url = stripe
        .create_portal_session(&customer_id, &crate::support::stripe::portal_return_url())
        .await?;

    Ok(Json(json!({ "portal_url": url })))
}

// ---- Web pages (session-authenticated app) ----

/// Page.
pub async fn page(user: Authenticated<User>) -> laravel::Result<laravel::inertia::Page> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    let plan = billing::plan_for_organization(tenant.organization.id).await?;
    let subscription = billing::current_subscription(tenant.organization.id).await?;
    let plans = crate::support::billing::catalog()
        .iter()
        .map(|p| {
            serde_json::json!({
                "slug": p.slug,
                "name": p.name,
                "monthly_cents": p.monthly.minor_units,
                "currency": p.monthly.currency,
            })
        })
        .collect::<Vec<_>>();
    let api_usage = crate::actions::metering::used_in_period(
        tenant.organization.id,
        "api.requests.monthly",
        &crate::actions::metering::current_period(),
    )
    .await?;
    let ai_usage = crate::actions::metering::used_in_period(
        tenant.organization.id,
        "ai.tokens.monthly",
        &crate::actions::metering::current_period(),
    )
    .await?;

    Ok(laravel::inertia::render(
        "Billing/Index",
        laravel::inertia::props! {
            "plan_slug" => plan.slug,
            "status" => subscription.as_ref().map(|s| s.status.clone()).unwrap_or_else(|| "none".to_string()),
            "provider" => subscription.as_ref().map(|s| s.provider.clone()).unwrap_or_else(|| "none".to_string()),
            plans,
            api_usage,
            ai_usage,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
/// Web subscribe.
pub struct WebSubscribe {
    #[validate(required)]
    /// Plan slug.
    pub plan_slug: String,
}

/// Web subscribe.
pub async fn web_subscribe(user: Authenticated<User>, Valid(input): Valid<WebSubscribe>) -> laravel::Result<Redirect> {
    // Reuse the API flow by delegating to the same provider decision:
    // Stripe when configured (redirect to hosted Checkout), else fake.
    if let Ok(stripe) = crate::support::stripe::StripeProvider::from_env() {
        let tenant = TenantContext::initial_for_user(&user).await?;
        let plan = match billing::plan_by_slug(&input.plan_slug) {
            Some(plan) => plan,
            None => laravel::abort!(422, "Unknown plan."),
        };
        let customer_id = stripe.create_customer(&user.email, &user.name).await?;
        let (success_url, cancel_url) = crate::support::stripe::checkout_urls();
        let session = stripe
            .create_checkout_session(
                &customer_id,
                plan.name,
                &plan.monthly,
                &success_url,
                &cancel_url,
                tenant.organization.id,
            )
            .await?;

        let mut subscription = billing::subscribe(&tenant.organization, &input.plan_slug, "stripe").await?;
        laravel::model::update!(subscription {
            provider_customer_id: Some(customer_id),
        })
        .await?;

        return Ok(Redirect::to(&session.url));
    }

    let tenant = TenantContext::initial_for_user(&user).await?;
    billing::subscribe(&tenant.organization, &input.plan_slug, "fake").await?;

    Ok(Redirect::back().with("status", "Subscription started (fake provider, local only)."))
}

/// Web cancel.
pub async fn web_cancel(user: Authenticated<User>) -> laravel::Result<Redirect> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if let Some(subscription) = billing::current_subscription(tenant.organization.id).await? {
        billing::transition(subscription, SubscriptionStatus::Canceled).await?;
    }

    Ok(Redirect::back().with("status", "Subscription canceled."))
}
