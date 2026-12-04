#![cfg(feature = "pro")]
use base64::Engine;
use laravel::storage;
use laravel::testing::prelude::*;

use app::models::User;

fn b64(text: &str) -> String {
    base64::engine::general_purpose::STANDARD.encode(text)
}

#[laravel::test]
async fn search_only_returns_the_callers_tenant_data(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let outsider = User::factory().create().await?;

    app.post("/api/v1/projects")
        .acting_as(&owner)
        .json(json!({ "name": "Apollo Roadmap" }))
        .await
        .assert_ok();

    app.post("/api/v1/files")
        .acting_as(&owner)
        .json(json!({ "name": "apollo-notes.txt", "content_base64": b64("x") }))
        .await
        .assert_ok();

    let own = app.get("/api/v1/search?q=apollo").acting_as(&owner).await;
    own.assert_ok();
    let body = own.json();
    assert_eq!(body["projects"].as_array().unwrap().len(), 1);
    assert_eq!(body["files"].as_array().unwrap().len(), 1);

    // The outsider finds nothing: no results, no snippets, no counts.
    let foreign = app.get("/api/v1/search?q=apollo").acting_as(&outsider).await;
    foreign.assert_ok();
    let body = foreign.json();
    assert!(body["projects"].as_array().unwrap().is_empty());
    assert!(body["files"].as_array().unwrap().is_empty());
    assert!(body["organizations"].as_array().unwrap().is_empty());

    // Empty query is a valid no-op.
    app.get("/api/v1/search")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json(json!({ "projects": [], "files": [], "organizations": [] }));

    Ok(())
}

#[laravel::test]
async fn guests_cannot_search(app: Application) {
    app.get("/api/v1/search?q=x").await.assert_unauthorized();
}
