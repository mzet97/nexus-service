#![cfg(feature = "pro")]

use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn app_pages_render_for_signed_in_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for path in [
        "/billing",
        "/files",
        "/notifications",
        "/settings/api-keys",
        "/settings/webhooks",
        "/workflows",
    ] {
        app.get(path).acting_as(&user).await.assert_ok();
    }

    // Session-authenticated search behind the Ctrl+K palette.
    app.get("/search?q=zzz-no-match")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_fragment(serde_json::json!({ "projects": [] }));

    app.get("/billing").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn web_billing_subscribe_and_cancel_work(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/billing/subscribe")
        .from("/billing")
        .acting_as(&user)
        .form([("plan_slug", "starter")])
        .await
        .assert_redirect();

    let subscription = app::actions::billing::current_subscription(
        app::actions::tenancy::ensure_initial_organization(&user).await?.id,
    )
    .await?;
    assert!(subscription.is_some());

    app.post("/billing/cancel")
        .from("/billing")
        .acting_as(&user)
        .await
        .assert_redirect();

    Ok(())
}
