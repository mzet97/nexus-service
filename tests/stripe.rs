#![cfg(feature = "pro")]

use hmac::{Hmac, Mac};
use laravel::http::client;
use laravel::testing::prelude::*;
use sha2::Sha256;

use app::actions::tenancy;
use app::models::{IncomingWebhookEvent, Subscription, User};
use app::support::stripe::StripeProvider;
use app::support::stripe_webhook::verify_signature;

const SECRET: &str = "whsec_test_secret";

fn sign(payload: &str, timestamp: i64) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(SECRET.as_bytes()).unwrap();
    mac.update(format!("{timestamp}.{payload}").as_bytes());
    format!("t={timestamp},v1={}", hex::encode(mac.finalize().into_bytes()))
}

fn signature_header(payload: &str) -> String {
    sign(payload, laravel::now().timestamp().as_second())
}

#[test]
fn signature_verification_accepts_valid_and_rejects_forged() {
    let payload = "{\"id\":\"evt_1\"}";
    let now = 1_700_000_000;
    let header = sign(payload, now);

    assert!(verify_signature(payload, &header, SECRET, now).is_ok());
    assert!(verify_signature(payload, &header, "wrong-secret", now).is_err());
    // Stale timestamps are replay attempts.
    assert!(verify_signature(payload, &header, SECRET, now + 10_000).is_err());
    // Tampered payload fails.
    let forged = sign("{\"id\":\"evt_2\"}", now);
    assert!(verify_signature(payload, &forged, SECRET, now).is_err());
}

#[laravel::test]
async fn subscription_webhooks_sync_state_and_dedupe(app: Application) -> laravel::Result<()> {
    // SAFETY: single fixed test value, set before any request runs.
    unsafe { std::env::set_var("STRIPE_WEBHOOK_SECRET", SECRET) };
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    // A pre-existing trialing subscription awaiting the provider ids.
    let subscription = app::actions::billing::subscribe(&organization, "professional", "stripe").await?;
    let mut subscription = subscription;
    laravel::model::update!(subscription {
        provider_customer_id: Some("cus_test".to_string()),
    })
    .await?;

    let payload = serde_json::json!({
        "id": "evt_sub_1",
        "type": "customer.subscription.created",
        "data": { "object": {
            "id": "sub_test",
            "status": "active",
            "customer": "cus_test",
            "metadata": { "organization_id": organization.id.to_string() }
        }}
    })
    .to_string();

    app.post("/api/webhooks/stripe")
        .header("stripe-signature", signature_header(&payload))
        .header("content-type", "application/json")
        .body(payload.clone())
        .await
        .assert_ok();

    // First sight attaches the provider subscription id to the org record.
    let synced = Subscription::query()
        .filter(Subscription::provider_subscription_id.eq("sub_test"))
        .get()
        .await?;
    assert_eq!(synced.len(), 1);

    // Re-delivery of the same event is acknowledged but not reprocessed.
    app.post("/api/webhooks/stripe")
        .header("stripe-signature", signature_header(&payload))
        .header("content-type", "application/json")
        .body(payload)
        .await
        .assert_ok()
        .assert_json(json!({ "received": true, "duplicate": true }));

    let events = IncomingWebhookEvent::query().get().await?;
    assert_eq!(events.len(), 1);
    assert!(events[0].processed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn forged_webhooks_change_nothing(app: Application) -> laravel::Result<()> {
    // SAFETY: single fixed test value, set before any request runs.
    unsafe { std::env::set_var("STRIPE_WEBHOOK_SECRET", SECRET) };

    app.post("/api/webhooks/stripe")
        .header("stripe-signature", "t=1,v1=forged")
        .header("content-type", "application/json")
        .body(
            "{\"id\":\"evt_evil\",\"type\":\"customer.subscription.deleted\",\"data\":{\"object\":{\"id\":\"sub_x\"}}}",
        )
        .await
        .assert_bad_request();

    assert!(IncomingWebhookEvent::query().get().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn checkout_sessions_are_created_through_the_boundary(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with(
            "api.stripe.com/v1/customers",
            json!({ "id": "cus_123", "email": "buyer@example.com" }),
        )
        .with(
            "api.stripe.com/v1/checkout/sessions",
            json!({ "id": "cs_test_123", "url": "https://checkout.stripe.com/c/pay/cs_test_123" }),
        );

    let provider = StripeProvider {
        secret_key: "sk_test_dummy".to_string(),
        base_url: "https://api.stripe.com/v1".to_string(),
    };

    let customer = provider.create_customer("buyer@example.com", "Buyer").await?;
    assert_eq!(customer, "cus_123");

    let session = provider
        .create_checkout_session(
            &customer,
            "Professional",
            &app::support::billing::Money::new(4900, "USD"),
            "https://example.com/success",
            "https://example.com/cancel",
            42,
        )
        .await?;
    assert_eq!(session.id, "cs_test_123");
    assert!(session.url.contains("checkout.stripe.com"));

    Ok(())
}
