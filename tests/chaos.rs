#![cfg(feature = "pro")]

use laravel::http::client;
use laravel::testing::prelude::*;

use app::actions::{metering, tenancy};
use app::jobs::deliver_webhook::DeliverWebhook;
use app::models::{User, WebhookDelivery, WebhookEndpoint};
use app::support::billing::Money;

#[laravel::test]
async fn webhook_delivery_recovers_after_a_transient_failure(_app: Application) -> laravel::Result<()> {
    // First attempt gets a 500, the retry succeeds.
    let _http = client::fake().with(
        "hooks.example.com/*",
        client::sequence().push(500).push(json!({ "ok": true })),
    );

    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    let endpoint = laravel::model::create!(WebhookEndpoint {
        organization: &organization,
        user: &owner,
        url: "https://hooks.example.com/receive",
        secret: "whsec_test",
        events: Some("project.created".to_string()),
    })
    .await?;

    let delivery = laravel::model::create!(WebhookDelivery {
        webhook_endpoint: &endpoint,
        event: "project.created",
        payload: "{\"id\":1}",
        status: "pending",
    })
    .await?;

    // Attempt 1: endpoint is down (500) -> job errors, record shows failed.
    let first = DeliverWebhook {
        delivery_id: delivery.id,
    }
    .handle()
    .await;
    assert!(first.is_err());
    let after_first = WebhookDelivery::find_or_fail(delivery.id).await?;
    assert_eq!(after_first.status, "failed");
    assert_eq!(after_first.attempts, 1);

    // Attempt 2 (what the queue retry does): endpoint recovered.
    DeliverWebhook {
        delivery_id: delivery.id,
    }
    .handle()
    .await?;
    let after_second = WebhookDelivery::find_or_fail(delivery.id).await?;
    assert_eq!(after_second.status, "delivered");
    assert_eq!(after_second.attempts, 2);
    assert_eq!(after_second.response_code, Some(200));

    Ok(())
}

#[laravel::test]
async fn failed_consumption_writes_nothing(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    // Free plan: 1000 api.requests.monthly. A 2000-unit consumption is
    // rejected and must leave zero records and a zero counter (rollback).
    let rejected = metering::consume(organization.id, "api.requests.monthly", 2000, "too-big").await;
    assert!(rejected.is_err());

    let used = metering::used_in_period(organization.id, "api.requests.monthly", &metering::current_period()).await?;
    assert_eq!(used, 0);

    // The same idempotency key can then be used for a valid consumption:
    // the failed attempt did not burn it.
    assert!(metering::consume(organization.id, "api.requests.monthly", 10, "too-big").await?);
    let used = metering::used_in_period(organization.id, "api.requests.monthly", &metering::current_period()).await?;
    assert_eq!(used, 10);

    // Money sanity stays float-free at the boundary.
    assert_eq!(Money::new(1999, "brl").currency, "BRL");

    Ok(())
}
