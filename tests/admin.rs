#![cfg(feature = "pro")]
use laravel::testing::prelude::*;

use app::models::{AuditLog, User};

#[laravel::test]
async fn platform_admin_is_required_and_not_disclosed(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.get("/admin").acting_as(&member).await.assert_not_found();
    app.get("/admin/audit").acting_as(&member).await.assert_not_found();

    let admin = User::factory().platform_admin().create().await?;

    app.get("/admin").acting_as(&admin).await.assert_ok();
    app.get("/admin/audit").acting_as(&admin).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn tenant_actions_leave_an_audit_trail(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.post("/api/v1/projects")
        .acting_as(&owner)
        .json(json!({ "name": "Audited Project" }))
        .await
        .assert_ok();

    let entries = AuditLog::query()
        .filter(AuditLog::action.eq("project.created") & AuditLog::user_id.eq(owner.id))
        .get()
        .await?;
    assert_eq!(entries.len(), 1);
    assert!(entries[0].organization_id.is_some());

    Ok(())
}

#[laravel::test]
async fn platform_admins_can_toggle_user_feature_flags(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let admin = User::factory().platform_admin().create().await?;

    // Members cannot even see the surface.
    app.get(format!("/api/v1/admin/users/{}/flags", member.id))
        .acting_as(&member)
        .await
        .assert_not_found();

    app.put(format!("/api/v1/admin/users/{}/flags", member.id))
        .acting_as(&admin)
        .json(json!({ "name": "early_access", "value": true }))
        .await
        .assert_ok()
        .assert_json(json!({ "active": true }));

    let listed = app
        .get(format!("/api/v1/admin/users/{}/flags", member.id))
        .acting_as(&admin)
        .await;
    listed.assert_ok();
    let flags = listed.json()["flags"].as_array().unwrap().clone();
    let early = flags.iter().find(|f| f["name"] == "early_access").unwrap();
    assert_eq!(early["active"], true);

    // Unknown flags 404 without touching the store.
    app.put(format!("/api/v1/admin/users/{}/flags", member.id))
        .acting_as(&admin)
        .json(json!({ "name": "no_such_flag", "value": true }))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn failed_jobs_inspection_is_platform_admin_only(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let admin = User::factory().platform_admin().create().await?;

    app.get("/api/v1/admin/failed-jobs")
        .acting_as(&member)
        .await
        .assert_not_found();

    app.get("/api/v1/admin/failed-jobs")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json(json!({ "failed_jobs": [] }));

    Ok(())
}

#[laravel::test]
async fn metrics_are_platform_admin_only_and_real(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let admin = User::factory().platform_admin().create().await?;

    app.get("/api/v1/admin/metrics")
        .acting_as(&member)
        .await
        .assert_not_found();

    let response = app.get("/api/v1/admin/metrics").acting_as(&admin).await;
    response.assert_ok();
    let body = response.json();
    assert!(body["users"].as_i64().unwrap() >= 2);
    assert!(body["queue"]["failed"].as_i64().is_some());

    Ok(())
}
