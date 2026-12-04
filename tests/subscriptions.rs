#![cfg(feature = "pro")]
use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn subscribe_then_cancel_follows_the_state_machine(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.get("/api/v1/billing/subscription")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json(json!({ "plan_slug": "free", "status": "none" }));

    app.post("/api/v1/billing/subscribe")
        .acting_as(&owner)
        .json(json!({ "plan_slug": "professional" }))
        .await
        .assert_ok()
        .assert_json(json!({ "plan_slug": "professional", "status": "trialing" }));

    app.post("/api/v1/billing/cancel")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json(json!({ "status": "canceled" }));

    // Canceled -> Canceled is not a legal transition.
    app.post("/api/v1/billing/cancel")
        .acting_as(&owner)
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn upgrading_the_plan_lifts_the_project_limit(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    for i in 1..=3 {
        app.post("/api/v1/projects")
            .acting_as(&owner)
            .json(json!({ "name": format!("Project {i}") }))
            .await
            .assert_ok();
    }

    app.post("/api/v1/projects")
        .acting_as(&owner)
        .json(json!({ "name": "Blocked" }))
        .await
        .assert_unprocessable();

    app.post("/api/v1/billing/subscribe")
        .acting_as(&owner)
        .json(json!({ "plan_slug": "professional" }))
        .await
        .assert_ok();

    app.post("/api/v1/projects")
        .acting_as(&owner)
        .json(json!({ "name": "Now Allowed" }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn unknown_plans_are_rejected(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.post("/api/v1/billing/subscribe")
        .acting_as(&owner)
        .json(json!({ "plan_slug": "platinum-ultimate" }))
        .await
        .assert_unprocessable();

    Ok(())
}
