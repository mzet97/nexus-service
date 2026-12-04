use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::billing;
use crate::models::{IncomingWebhookEvent, Subscription};
use crate::support::stripe::map_stripe_status;
use crate::support::stripe_webhook;
use crate::workflows::failed_payment_recovery::FailedPaymentRecovery;

/// Receives Stripe webhooks. Signature is verified over the exact raw
/// body before any parsing or state change; events are deduplicated by
/// Stripe event id; subscription state is driven only from here.
pub async fn receive(request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let secret = match laravel::config()
        .section::<crate::config::services::Stripe>()
        .webhook_secret
        .clone()
    {
        Some(secret) if !secret.is_empty() => secret,
        _ => laravel::abort!(503, "Stripe webhooks are not configured."),
    };

    let payload = request
        .content()
        .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        .unwrap_or_default();
    let signature = request.header("stripe-signature").unwrap_or_default();

    let now_unix = laravel::now().timestamp().as_second();
    if let Err(reason) = stripe_webhook::verify_signature(&payload, signature, &secret, now_unix) {
        tracing::warn!(%reason, "rejected Stripe webhook");
        laravel::abort!(400, "{}", reason);
    }

    let event: serde_json::Value = serde_json::from_str(&payload).unwrap_or_else(|_| json!({}));
    let event_id = event["id"].as_str().unwrap_or_default().to_string();
    let event_type = event["type"].as_str().unwrap_or_default().to_string();

    if event_id.is_empty() {
        laravel::abort!(400, "Missing event id.");
    }

    // Idempotency: a redelivered event is acknowledged, never reprocessed.
    if IncomingWebhookEvent::first_where(IncomingWebhookEvent::event_id.eq(event_id.clone()))
        .await?
        .is_some()
    {
        return Ok(Json(json!({ "received": true, "duplicate": true })));
    }

    let mut record = create!(IncomingWebhookEvent {
        provider: "stripe",
        event_id: event_id,
        event_type: event_type.clone(),
        payload: payload.clone(),
    })
    .await?;

    let object = &event["data"]["object"];
    match event_type.as_str() {
        "customer.subscription.created" | "customer.subscription.updated" | "customer.subscription.deleted" => {
            sync_subscription(object, &event_type).await?;
        }
        "invoice.paid" => {
            if let Some(subscription_id) = object["subscription"].as_str() {
                set_status_by_provider_id(subscription_id, "active").await?;
            }
        }
        "invoice.payment_failed" => {
            if let Some(subscription_id) = object["subscription"].as_str() {
                set_status_by_provider_id(subscription_id, "past_due").await?;
                start_recovery(subscription_id).await?;
            }
        }
        _ => {}
    }

    update!(record {
        processed_at: Some(laravel::now().timestamp())
    })
    .await?;

    Ok(Json(json!({ "received": true })))
}

async fn find_by_provider_id(provider_subscription_id: &str) -> laravel::Result<Option<Subscription>> {
    Subscription::first_where(Subscription::provider_subscription_id.eq(provider_subscription_id.to_string())).await
}

async fn set_status_by_provider_id(provider_subscription_id: &str, status: &str) -> laravel::Result<()> {
    if let Some(subscription) = find_by_provider_id(provider_subscription_id).await? {
        let mut subscription = subscription;
        if subscription.status != status {
            update!(subscription { status: status }).await?;
        }
    }

    Ok(())
}

async fn start_recovery(provider_subscription_id: &str) -> laravel::Result<()> {
    if let Some(subscription) = find_by_provider_id(provider_subscription_id).await? {
        FailedPaymentRecovery {
            subscription_id: subscription.id,
        }
        .start()
        .unique(format!("payment-recovery.{}", subscription.id))
        .await?;
    }

    Ok(())
}

async fn sync_subscription(object: &serde_json::Value, event_type: &str) -> laravel::Result<()> {
    let provider_subscription_id = object["id"].as_str().unwrap_or_default();
    if provider_subscription_id.is_empty() {
        return Ok(());
    }

    let status = if event_type == "customer.subscription.deleted" {
        "canceled".to_string()
    } else {
        map_stripe_status(object["status"].as_str().unwrap_or_default())
            .as_str()
            .to_string()
    };

    if let Some(subscription) = find_by_provider_id(provider_subscription_id).await? {
        let mut subscription = subscription;
        let became_past_due = subscription.status != "past_due" && status == "past_due";
        update!(subscription { status: status }).await?;

        if became_past_due {
            start_recovery(provider_subscription_id).await?;
        }

        return Ok(());
    }

    // First sight of this subscription: attach it to the organization
    // recorded in the subscription metadata at checkout time.
    let organization_id = object["metadata"]["organization_id"]
        .as_str()
        .and_then(|value| value.parse::<i64>().ok());

    if let Some(organization_id) = organization_id
        && let Some(organization) = crate::models::Organization::find(organization_id).await?
    {
        let plan_slug = billing::plan_for_organization(organization.id)
            .await
            .map(|plan| plan.slug)
            .unwrap_or("starter");

        let created = create!(Subscription {
            organization: &organization,
            plan_slug: plan_slug,
            status: status.clone(),
            provider: "stripe",
            provider_customer_id: object["customer"].as_str().map(str::to_string),
            provider_subscription_id: Some(provider_subscription_id.to_string()),
        })
        .await?;

        if status == "past_due" {
            FailedPaymentRecovery {
                subscription_id: created.id,
            }
            .start()
            .unique(format!("payment-recovery.{}", created.id))
            .await?;
        }
    }

    Ok(())
}
