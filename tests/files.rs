#![cfg(feature = "pro")]
use laravel::storage;
use laravel::testing::prelude::*;

use app::models::User;

fn b64(text: &str) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(text)
}

#[laravel::test]
async fn tenants_upload_list_and_download_only_their_files(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let outsider = User::factory().create().await?;

    let created = app
        .post("/api/v1/files")
        .acting_as(&owner)
        .json(json!({ "name": "notes.txt", "content_base64": b64("hello tenant") }))
        .await;
    created.assert_ok();
    let file_id = created.json()["id"].as_i64().unwrap();

    app.get("/api/v1/files")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json_count(1);

    app.get("/api/v1/files")
        .acting_as(&outsider)
        .await
        .assert_ok()
        .assert_json_count(0);

    // Foreign download is hidden, owner gets a signed URL.
    app.get(format!("/api/v1/files/{file_id}/download"))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    app.get(format!("/api/v1/files/{file_id}/download"))
        .acting_as(&owner)
        .await
        .assert_ok();

    // Foreign delete is hidden; the file survives.
    app.delete(format!("/api/v1/files/{file_id}"))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    app.delete(format!("/api/v1/files/{file_id}"))
        .acting_as(&owner)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn traversal_names_and_bad_base64_are_rejected(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;

    app.post("/api/v1/files")
        .acting_as(&owner)
        .json(json!({ "name": "../secret.txt", "content_base64": b64("x") }))
        .await
        .assert_unprocessable();

    app.post("/api/v1/files")
        .acting_as(&owner)
        .json(json!({ "name": "ok.txt", "content_base64": "!!!not-base64!!!" }))
        .await
        .assert_unprocessable();

    Ok(())
}
