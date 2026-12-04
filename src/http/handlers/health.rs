use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

/// Live.
pub async fn live() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok" }))
}

/// Readiness performs real dependency checks (SPEC-021 slice): the
/// process is only "ready" when the database answers. Redis/cache
/// checks join when those paths gain failure-critical consumers.
pub async fn ready() -> (StatusCode, Json<serde_json::Value>) {
    let database = User::query().count().await;

    match database {
        Ok(_) => (
            StatusCode::OK,
            Json(json!({
                "status": "ok",
                "checks": { "process": "up", "database": "up" }
            })),
        ),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "status": "degraded",
                "checks": { "process": "up", "database": "down" }
            })),
        ),
    }
}
