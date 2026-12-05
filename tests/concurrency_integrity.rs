#![cfg(feature = "pro")]
//! Transactional integrity, concurrency, Stripe retry, and demo-isolation tests
//! (SPEC-033, SPEC-035, SPEC-036, AC-SALES-001, AC-BILLING-001, AC-DEMO-001).

use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::models::{Customer, IncomingWebhookEvent, Quote, Subscription, User, WorkOrder, WorkOrderChecklistItem};
use app::support::webhooks;

#[laravel::test]
async fn concurrent_quote_conversion_creates_exactly_one_work_order(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let customer = create!(Customer {
        name: "Indústria Alfa",
        organization_id: org.id,
    })
    .await?;
    let quote = create!(Quote {
        organization_id: org.id,
        customer_id: customer.id,
        title: "Implantação CFTV Perimetral",
        status: "approved",
        currency: "BRL",
        total_cents: 500_000,
    })
    .await?;

    let path = format!("/quotes/{}/convert", quote.id);
    // AC-SALES-001: genuine concurrent conversion requests.
    let (r1, r2, r3, r4) = tokio::join!(
        app.post(&path).acting_as(&owner),
        app.post(&path).acting_as(&owner),
        app.post(&path).acting_as(&owner),
        app.post(&path).acting_as(&owner),
    );

    for res in [r1, r2, r3, r4] {
        assert!(
            matches!(res.status().as_u16(), 302 | 303),
            "expected redirect, got {}",
            res.status()
        );
    }

    let orders = WorkOrder::query()
        .filter(WorkOrder::quote_id.eq(quote.id))
        .get()
        .await?;
    assert_eq!(
        orders.len(),
        1,
        "concurrent conversion must create exactly one work order"
    );

    let updated = Quote::find(quote.id).await?.expect("quote");
    assert_eq!(updated.status, "converted");
    assert_eq!(updated.converted_work_order_id, Some(orders[0].id));

    // Customer with commercial/operational history cannot be deleted (`FIND-005`).
    app.delete(format!("/customers/{}", customer.id))
        .acting_as(&owner)
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn quote_rejects_negative_price_and_checklist_update_is_idempotent_with_versioning(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let customer = create!(Customer {
        name: "Loja Central",
        organization_id: org.id,
    })
    .await?;

    // Negative unit_price_cents must be rejected (422), never clamped silently to 0.
    app.post("/quotes")
        .acting_as(&owner)
        .form([
            ("customer_id", customer.id.to_string()),
            ("title", "Invalid negative quote".to_string()),
            ("item_description", "Camera".to_string()),
            ("quantity", "2".to_string()),
            ("unit_price_cents", "-100".to_string()),
        ])
        .await
        .assert_status(422);

    // Checklist explicit state + idempotency + optimistic version conflict (409).
    let order = create!(WorkOrder {
        organization_id: org.id,
        customer_id: customer.id,
        title: "Revisão NVR",
        status: "in_progress",
        assigned_user_id: Some(owner.id),
    })
    .await?;
    let item = create!(WorkOrderChecklistItem {
        organization_id: org.id,
        work_order_id: order.id,
        label: "Disco rígido verificado",
        required: true,
        done: false,
    })
    .await?;

    // First call with operation_id sets done=true and bumps version 1 -> 2.
    app.post(format!("/checklist/{}/toggle", item.id))
        .acting_as(&owner)
        .form([
            ("completed", "true"),
            ("expected_version", "1"),
            ("operation_id", "op-check-1"),
        ])
        .await
        .assert_redirect();

    // Retry with the same operation_id is idempotent (keeps done=true, does not flip back).
    app.post(format!("/checklist/{}/toggle", item.id))
        .acting_as(&owner)
        .form([
            ("completed", "true"),
            ("expected_version", "1"),
            ("operation_id", "op-check-1"),
        ])
        .await
        .assert_redirect();

    let after_retry = WorkOrderChecklistItem::find(item.id).await?.expect("item");
    assert!(after_retry.done);
    assert_eq!(after_retry.version, 2);

    // Stale expected_version with a NEW operation_id returns 409 Conflict.
    app.post(format!("/checklist/{}/toggle", item.id))
        .acting_as(&owner)
        .form([
            ("completed", "false"),
            ("expected_version", "1"),
            ("operation_id", "op-stale-2"),
        ])
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn demo_seeder_never_grants_platform_admin_privileges(app: Application) -> laravel::Result<()> {
    app::seeders::database().await?;

    let demo = User::first_where(User::email.eq("demo@example.com"))
        .await?
        .expect("demo user seeded in non-production");
    assert!(
        !demo.is_platform_admin,
        "AC-DEMO-001: demo account must never be platform admin"
    );

    // /admin must hide existence (404) for the demo user.
    app.get("/admin").acting_as(&demo).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn stripe_webhook_retries_unprocessed_event_and_deduplicates_once_processed(
    app: Application,
) -> laravel::Result<()> {
    let secret = laravel::config()
        .section::<app::config::services::Stripe>()
        .webhook_secret
        .clone()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            let fallback = "whsec_test_recovery_secret".to_string();
            // SAFETY: test-isolated fallback when STRIPE_WEBHOOK_SECRET is unset.
            unsafe {
                std::env::set_var("STRIPE_WEBHOOK_SECRET", &fallback);
            }
            fallback
        });

    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let sub = create!(Subscription {
        organization: &org,
        plan_slug: "starter",
        status: "past_due",
        provider: "stripe",
        provider_subscription_id: Some("sub_retry_123".to_string()),
    })
    .await?;

    let payload = serde_json::json!({
        "id": "evt_retry_001",
        "type": "invoice.paid",
        "data": { "object": { "subscription": "sub_retry_123" } }
    })
    .to_string();

    // Simulate a prior crashed attempt that persisted the event row with processed_at = NULL.
    create!(IncomingWebhookEvent {
        provider: "stripe",
        event_id: "evt_retry_001",
        event_type: "invoice.paid",
        payload: payload.clone(),
        processed_at: None,
    })
    .await?;

    let now = laravel::now().timestamp().as_second();
    let v1 = webhooks::sign(&secret, now, &payload);
    let sig = format!("t={now},v1={v1}");

    // Retry MUST reprocess the event and mark the subscription active (`KIT-02`, `AC-BILLING-001`).
    let first = app
        .post("/api/webhooks/stripe")
        .header("stripe-signature", &sig)
        .header("content-type", "application/json")
        .body(payload.clone())
        .await;
    first.assert_ok();
    let first_json: serde_json::Value = first.json();
    assert_eq!(first_json["received"], true);
    assert!(first_json.get("duplicate").is_none());

    let updated_sub = Subscription::find(sub.id).await?.expect("sub");
    assert_eq!(updated_sub.status, "active");

    // Subsequent delivery after processed_at is set returns duplicate=true.
    let second = app
        .post("/api/webhooks/stripe")
        .header("stripe-signature", &sig)
        .header("content-type", "application/json")
        .body(payload)
        .await;
    second.assert_ok();
    let second_json: serde_json::Value = second.json();
    assert_eq!(second_json["duplicate"], true);

    Ok(())
}
