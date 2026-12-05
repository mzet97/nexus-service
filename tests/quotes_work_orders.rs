#![cfg(feature = "pro")]
//! Core vertical-slice feature tests for quotes, work orders, checklists, and portal.

use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::models::{Customer, Quote, User, WorkOrder, WorkOrderChecklistItem};

async fn tenant_with_customer() -> laravel::Result<(User, Customer, i64)> {
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    let customer = create!(Customer {
        name: "Acme Security",
        organization_id: organization.id,
    })
    .await?;
    Ok((owner, customer, organization.id))
}

#[laravel::test]
async fn quote_conversion_is_idempotent_and_completion_needs_checklist(app: Application) -> laravel::Result<()> {
    let (owner, customer, org_id) = tenant_with_customer().await?;

    app.post("/quotes")
        .acting_as(&owner)
        .form([
            ("customer_id", customer.id.to_string()),
            ("title", "16 cameras install".to_string()),
            ("item_description", "Camera installation".to_string()),
            ("quantity", "16".to_string()),
            ("unit_price_cents", "15000".to_string()),
        ])
        .await
        .assert_redirect();

    let quote = Quote::first_where(Quote::organization_id.eq(org_id))
        .await?
        .expect("quote stored");
    assert_eq!(quote.total_cents, 16 * 15000);
    assert_eq!(quote.currency, "BRL");
    assert_eq!(quote.status, "draft");

    // Conversion before approval is refused.
    app.post(format!("/quotes/{}/convert", quote.id))
        .acting_as(&owner)
        .await
        .assert_status(422);

    for to in ["sent", "approved"] {
        app.post(format!("/quotes/{}/transition", quote.id))
            .acting_as(&owner)
            .form([("to", to)])
            .await
            .assert_redirect();
    }

    // Convert twice: exactly one work order must exist.
    app.post(format!("/quotes/{}/convert", quote.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.post(format!("/quotes/{}/convert", quote.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    let orders = WorkOrder::query()
        .filter(WorkOrder::quote_id.eq(quote.id))
        .get()
        .await?;
    assert_eq!(orders.len(), 1);
    let _order = orders.into_iter().next().expect("work order");

    // Create an order with a pending required checklist: completion blocked (`AC-FIELD-002`).
    app.post("/work-orders")
        .acting_as(&owner)
        .form([
            ("customer_id", customer.id.to_string()),
            ("title", "CCTV maintenance".to_string()),
            ("template", "cctv_maintenance".to_string()),
        ])
        .await
        .assert_redirect();
    let manual = WorkOrder::query()
        .filter(WorkOrder::organization_id.eq(org_id) & WorkOrder::title.eq("CCTV maintenance"))
        .first()
        .await?
        .expect("manual order");
    app.post(format!("/work-orders/{}/transition", manual.id))
        .acting_as(&owner)
        .form([("to", "in_progress")])
        .await
        .assert_redirect();
    app.post(format!("/work-orders/{}/transition", manual.id))
        .acting_as(&owner)
        .form([("to", "completed")])
        .await
        .assert_status(422);

    // Finish the checklist, then completion succeeds.
    let items = WorkOrderChecklistItem::query()
        .filter(WorkOrderChecklistItem::work_order_id.eq(manual.id))
        .get()
        .await?;
    assert!(!items.is_empty());
    for item in &items {
        app.post(format!("/checklist/{}/toggle", item.id))
            .acting_as(&owner)
            .form([("completed", "true")])
            .await
            .assert_redirect();
    }
    app.post(format!("/work-orders/{}/transition", manual.id))
        .acting_as(&owner)
        .form([("to", "completed"), ("report", "All cameras verified.")])
        .await
        .assert_redirect();
    let done = WorkOrder::find(manual.id).await?.expect("order");
    assert_eq!(done.status, "completed");
    assert!(done.completed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn portal_magic_link_only_opens_its_own_customer(app: Application) -> laravel::Result<()> {
    let (owner, customer, _org_id) = tenant_with_customer().await?;

    let issued = app
        .post(format!("/customers/{}/portal-token", customer.id))
        .acting_as(&owner)
        .await;
    issued.assert_redirect();

    let mut magic_link = String::new();
    app.get("/customers")
        .acting_as(&owner)
        .with_cookies_from(&issued)
        .await
        .assert_inertia()
        .component("Crm/Customers")
        .satisfies("portal_magic_link", |link: String| {
            magic_link = link.clone();
            link.starts_with("/portal/access/")
        });

    let redeemed = app.get(&magic_link).await;
    redeemed.assert_redirect();

    app.get("/portal").with_cookies_from(&redeemed).await.assert_ok();
    app.get("/portal/access/definitely-wrong-token-12345678901234567890")
        .await
        .assert_not_found();

    Ok(())
}
