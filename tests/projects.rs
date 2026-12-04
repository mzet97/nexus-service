use laravel::testing::prelude::*;

use app::models::{Project, User};

#[laravel::test]
async fn guests_cannot_list_projects(app: Application) {
    app.get("/api/v1/projects").await.assert_unauthorized();
}

#[laravel::test]
async fn a_user_only_sees_their_own_projects(app: Application) {
    let user = User::factory().create().await.unwrap();
    let other = User::factory().create().await.unwrap();
    Project::factory().for_(Project::user, &user).create().await.unwrap();
    Project::factory().for_(Project::user, &other).create().await.unwrap();

    app.get("/api/v1/projects")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count(1);
}

#[laravel::test]
async fn health_endpoints_report_ok(app: Application) {
    app.get("/health/live")
        .await
        .assert_ok()
        .assert_json(json!({ "status": "ok" }));
    app.get("/health/ready")
        .await
        .assert_ok()
        .assert_json(json!({ "status": "ok" }));
}

#[laravel::test]
async fn readiness_reports_database_health(app: Application) {
    app.get("/health/ready")
        .await
        .assert_ok()
        .assert_json(json!({ "status": "ok", "checks": { "database": "up" } }));
}

#[laravel::test]
async fn stateless_readiness_reports_database_health(app: Application) {
    app.get("/api/health/ready")
        .await
        .assert_ok()
        .assert_json(json!({ "status": "ok", "checks": { "database": "up" } }));
}
