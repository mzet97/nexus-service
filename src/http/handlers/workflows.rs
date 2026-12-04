use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::User;

#[derive(laravel::db::FromRow, serde::Serialize)]
struct WorkflowRunRow {
    id: String,
    workflow: String,
    status: String,
    error: Option<String>,
    created_at: laravel::time::Timestamp,
    finished_at: Option<laravel::time::Timestamp>,
}

/// Live durable-workflow runs for the signed-in operator. The table is
/// the framework's own `workflow_runs`; this page only reads it, so the
/// demo shows the same state the queue worker advances.
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let runs: Vec<WorkflowRunRow> = laravel::db::table("workflow_runs")
        .order_by(laravel::db::col("created_at").desc())
        .limit(50)
        .get()
        .await?;

    let mut by_status = serde_json::Map::new();
    for run in &runs {
        *by_status.entry(run.status.clone()).or_insert_with(|| json!(0)) =
            json!(by_status.get(&run.status).and_then(|v| v.as_i64()).unwrap_or(0) + 1);
    }

    Ok(inertia::render(
        "Workflows/Index",
        props! {
            runs,
            "by_status" => serde_json::Value::Object(by_status),
            "locale" => crate::http::handlers::profile::locale_for(&user).await,
        },
    ))
}
