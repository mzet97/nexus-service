#![cfg(feature = "pro")]
use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn api_keys_authenticate_once_shown_and_stop_when_revoked(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    let created = app
        .post("/api/v1/api-keys")
        .acting_as(&owner)
        .json(json!({ "name": "ci", "scopes": "projects.read" }))
        .await;
    created.assert_ok();
    let body = created.json();
    let token = body["token"].as_str().unwrap().to_string();
    let key_id = body["id"].as_i64().unwrap();
    assert!(token.starts_with("sk_"));

    // Listing never exposes hashes or tokens.
    let listed = app.get("/api/v1/api-keys").acting_as(&owner).await;
    listed.assert_ok().assert_json_count(1);
    assert!(!listed.text().contains(&token));

    // The real bearer guard accepts the new key (no acting_as here).
    app.get("/api/v1/projects").token(&token).await.assert_ok();

    // Revoking kills it immediately.
    app.delete(format!("/api/v1/api-keys/{key_id}"))
        .acting_as(&owner)
        .await
        .assert_ok();

    app.get("/api/v1/projects").token(&token).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn foreign_keys_are_hidden(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let outsider = User::factory().create().await?;

    let created = app
        .post("/api/v1/api-keys")
        .acting_as(&owner)
        .json(json!({ "name": "mine" }))
        .await;
    let key_id = created.json()["id"].as_i64().unwrap();

    app.delete(format!("/api/v1/api-keys/{key_id}"))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    app.get("/api/v1/api-keys")
        .acting_as(&outsider)
        .await
        .assert_ok()
        .assert_json_count(0);

    Ok(())
}
