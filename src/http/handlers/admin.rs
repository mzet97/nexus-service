use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{AuditLog, Organization, Subscription, User};

/// Platform administration (SPEC-016 slice). Distinct from organization
/// roles: only explicit global platform admins may enter, everyone else
/// gets a 404 so the surface is not disclosed.
fn require_platform_admin(user: &User) -> laravel::Result<()> {
    if !user.is_platform_admin {
        laravel::abort!(404);
    }

    Ok(())
}

/// Overview.
pub async fn overview(user: Authenticated<User>) -> laravel::Result<Page> {
    require_platform_admin(&user)?;

    let organizations = Organization::query().count().await?;
    let users = User::query().count().await?;
    let active_subscriptions = Subscription::query()
        .filter(Subscription::status.eq("active") | Subscription::status.eq("trialing"))
        .count()
        .await?;
    let recent_audit = AuditLog::query().order_by(AuditLog::id.desc()).limit(10).get().await?;

    Ok(inertia::render(
        "Admin/Index",
        props! {
            organizations,
            users,
            active_subscriptions,
            recent_audit,
            "locale" => crate::http::handlers::profile::locale_for(&user).await,
        },
    ))
}

/// Audit.
pub async fn audit(user: Authenticated<User>) -> laravel::Result<Page> {
    require_platform_admin(&user)?;

    let logs = AuditLog::query().order_by(AuditLog::id.desc()).limit(100).get().await?;

    Ok(inertia::render(
        "Admin/Audit",
        props! { logs, "locale" => crate::http::handlers::profile::locale_for(&user).await },
    ))
}

#[laravel::input]
#[validate(authenticated)]
/// Update flag.
pub struct UpdateFlag {
    #[validate(required)]
    /// Display name.
    pub name: String,
    /// Value.
    pub value: Option<serde_json::Value>,
}

/// User flags.
pub async fn user_flags(user: Authenticated<User>, target: User) -> laravel::Result<Json<serde_json::Value>> {
    require_platform_admin(&user)?;

    let mut states = Vec::new();
    for flag in laravel::feature::defined() {
        let name = flag.name().to_string();
        let active = target.features().active(flag).await?;
        states.push(serde_json::json!({ "name": name, "active": active }));
    }

    Ok(Json(serde_json::json!({ "user_id": target.id, "flags": states })))
}

/// Update user flag.
pub async fn update_user_flag(
    user: Authenticated<User>,
    target: User,
    Valid(input): Valid<UpdateFlag>,
) -> laravel::Result<Json<serde_json::Value>> {
    require_platform_admin(&user)?;

    let flag = laravel::feature::find(&input.name).or_abort(404)?;

    match &input.value {
        // Boolean flags activate directly; richer flags take a JSON value.
        Some(value) if value.as_bool() == Some(true) => target.features().activate(flag).await?,
        Some(value) if value.is_null() || value.as_bool() == Some(false) => target.features().deactivate(flag).await?,
        Some(value) => target.features().activate_with(flag, value.clone()).await?,
        None => target.features().deactivate(flag).await?,
    }

    audit_flag_change(&user, &target, &input.name, input.value.is_some()).await?;

    Ok(Json(serde_json::json!({
        "user_id": target.id,
        "name": input.name,
        "active": input.value.is_some(),
    })))
}

async fn audit_flag_change(admin: &User, target: &User, name: &str, active: bool) -> laravel::Result<()> {
    crate::actions::audit::record(
        Some(admin.id),
        None,
        if active {
            "feature_flag.activated"
        } else {
            "feature_flag.deactivated"
        },
        "user",
        Some(target.id),
    )
    .await?;

    let _ = name;
    Ok(())
}

/// Failed queue jobs for operator inspection (SPEC-012 T-004 slice).
/// Redrive is intentionally not automated here: operators inspect and
/// fix the cause first (documented in the runbook task).
pub async fn failed_jobs(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    require_platform_admin(&user)?;

    // Payloads are excluded on purpose: they can carry secrets. Operators
    // see queue, error and timing, then inspect the row out-of-band.
    #[derive(laravel::db::FromRow, serde::Serialize)]
    struct FailedJobRow {
        id: i64,
        queue: String,
        error: String,
        failed_at: laravel::time::Timestamp,
    }

    let rows: Vec<FailedJobRow> = laravel::db::table("failed_jobs")
        .order_by(laravel::db::col("id").desc())
        .limit(50)
        .get()
        .await?;

    Ok(Json(serde_json::json!({ "failed_jobs": rows })))
}

/// Operational + commercial aggregates (SPEC-021/022). Every number is
/// computed live from source tables; definitions live in
/// docs/analytics-definitions.md and next to the admin UI. No labels
/// carry user/tenant ids (cardinality rule).
pub async fn metrics(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    require_platform_admin(&user)?;

    let organizations = Organization::query().count().await?;
    let users = User::query().count().await?;
    let subscriptions_by_status = Subscription::query().get().await?.into_iter().fold(
        std::collections::BTreeMap::new(),
        |mut acc: std::collections::BTreeMap<String, i64>, sub| {
            *acc.entry(sub.status).or_default() += 1;
            acc
        },
    );
    let failed_jobs = laravel::db::table("failed_jobs").count().await?;
    let queued_jobs = laravel::db::table("jobs").count().await?;
    let workflow_runs = laravel::db::table("workflow_runs").count().await?;

    Ok(Json(serde_json::json!({
        "organizations": organizations,
        "users": users,
        "subscriptions_by_status": subscriptions_by_status,
        "queue": { "queued": queued_jobs, "failed": failed_jobs },
        "workflow_runs": workflow_runs,
    })))
}
