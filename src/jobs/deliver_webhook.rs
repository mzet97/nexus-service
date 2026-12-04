use laravel::http::client;
use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::models::{WebhookDelivery, WebhookEndpoint};
use crate::support::webhooks;

/// Delivers one webhook with a signed, timestamped payload (SPEC-018).
/// Retries with backoff; every attempt updates the delivery record.
#[derive(Queueable)]
pub struct DeliverWebhook {
    /// Delivery id.
    pub delivery_id: i64,
}

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()], timeout = 30.seconds())]
impl DeliverWebhook {
    /// Handle.
    pub async fn handle(self) -> laravel::Result<()> {
        let delivery = WebhookDelivery::find_or_fail(self.delivery_id).await?;
        let endpoint = WebhookEndpoint::find_or_fail(delivery.webhook_endpoint_id).await?;

        let timestamp = laravel::now().timestamp().as_second();
        let signature = webhooks::sign(&endpoint.secret, timestamp, &delivery.payload);

        let response = client::post(&endpoint.url)
            .header("content-type", "application/json")
            .header("x-kit-signature", format!("t={timestamp},v1={signature}"))
            .header("x-kit-event", &delivery.event)
            .body(delivery.payload.clone(), "application/json")
            .await;

        let (status, code) = match &response {
            Ok(response) if response.status().is_success() => ("delivered", Some(response.status().as_u16() as i32)),
            Ok(response) => ("failed", Some(response.status().as_u16() as i32)),
            Err(_) => ("failed", None),
        };

        let attempts = delivery.attempts + 1;
        let mut delivery = delivery;
        update!(delivery {
            status: status,
            attempts: attempts,
            response_code: code,
        })
        .await?;

        // Non-2xx and transport errors fail the attempt so the queue
        // retry policy applies; the record keeps the outcome either way.
        match response {
            Ok(response) if response.status().is_success() => Ok(()),
            Ok(response) => {
                laravel::abort!(502, "Webhook endpoint answered {}", response.status().as_u16())
            }
            Err(_) => laravel::abort!(502, "Webhook delivery failed"),
        }
    }
}
