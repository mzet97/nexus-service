use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::billing;
use crate::models::{IncomingWebhookEvent, Subscription};
use crate::support::stripe::map_stripe_status;
use crate::support::stripe_webhook;
use crate::workflows::failed_payment_recovery::FailedPaymentRecovery;

/// Receives Stripe webhooks. Signature is verified over the exact raw
/// body before any parsing or state change; deduplication and subscription
/// state transitions execute atomically under row locks so transient failures
/// allow safe retries without dropping or duplicating events (`KIT-02`, `AC-BILLING-001`).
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

    let (duplicate, recovery_subscription_id) = db::transaction_with_attempts(3, async |_| {
        let mut record = match IncomingWebhookEvent::query()
            .filter(IncomingWebhookEvent::event_id.eq(event_id.clone()))
            .lock_for_update()
            .first()
            .await?
        {
            Some(existing) if existing.processed_at.is_some() => {
                return Ok((true, None));
            }
            Some(unprocessed) => unprocessed,
            None => {
                create!(IncomingWebhookEvent {
                    provider: "stripe",
                    event_id: event_id.clone(),
                    event_type: event_type.clone(),
                    payload: payload.clone(),
                })
                .await?
            }
        };

        let object = &event["data"]["object"];
        let recovery_id = match event_type.as_str() {
            "customer.subscription.created" | "customer.subscription.updated" | "customer.subscription.deleted" => {
                sync_subscription(object, &event_type).await?
            }
            "invoice.paid" => {
                if let Some(subscription_id) = object["subscription"].as_str() {
                    set_status_by_provider_id(subscription_id, "active").await?;
                }
                None
            }
            "invoice.payment_failed" => {
                if let Some(subscription_id) = object["subscription"].as_str() {
                    set_status_by_provider_id(subscription_id, "past_due").await?;
                    find_by_provider_id(subscription_id).await?.map(|s| s.id)
                } else {
                    None
                }
            }
            _ => None,
        };

        update!(record {
            processed_at: Some(laravel::now().timestamp())
        })
        .await?;

        Ok((false, recovery_id))
    })
    .await?;

    if duplicate {
        return Ok(Json(json!({ "received": true, "duplicate": true })));
    }

    if let Some(subscription_id) = recovery_subscription_id {
        FailedPaymentRecovery { subscription_id }
            .start()
            .unique(format!("payment-recovery.{subscription_id}"))
            .await?;
    }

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

async fn sync_subscription(object: &serde_json::Value, event_type: &str) -> laravel::Result<Option<i64>> {
    let provider_subscription_id = object["id"].as_str().unwrap_or_default();
    if provider_subscription_id.is_empty() {
        return Ok(None);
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
        let sub_id = subscription.id;
        update!(subscription { status: status }).await?;

        return Ok(became_past_due.then_some(sub_id));
    }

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
            return Ok(Some(created.id));
        }
    }

    Ok(None)
}
