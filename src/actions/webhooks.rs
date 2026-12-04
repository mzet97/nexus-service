use laravel::model::create;

use crate::jobs::deliver_webhook::DeliverWebhook;
use crate::models::{WebhookDelivery, WebhookEndpoint};

/// Fans an organization event out to subscribed endpoints (SPEC-018).
/// Each delivery is recorded first, then queued for signed delivery.
pub async fn dispatch_event(organization_id: i64, event: &str, payload: serde_json::Value) -> laravel::Result<()> {
    let endpoints = WebhookEndpoint::query()
        .filter(WebhookEndpoint::organization_id.eq(organization_id))
        .get()
        .await?;

    for endpoint in endpoints {
        if !endpoint.subscribes_to(event) {
            continue;
        }

        let delivery = create!(WebhookDelivery {
            webhook_endpoint: &endpoint,
            event,
            payload: payload.to_string(),
            status: "pending",
        })
        .await?;

        DeliverWebhook {
            delivery_id: delivery.id,
        }
        .dispatch()
        .await?;
    }

    Ok(())
}
