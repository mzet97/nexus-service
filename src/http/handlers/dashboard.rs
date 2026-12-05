use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
#[cfg(feature = "pro")]
use laravel::prelude::*;

use crate::models::{Project, User};

#[cfg(feature = "pro")]
use crate::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY;
#[cfg(feature = "pro")]
use crate::support::tenancy::TenantContext;

#[laravel::auth::page(home)]
#[cfg(feature = "pro")]
/// Show.
pub async fn show(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let active: Option<i64> = session.get(ACTIVE_ORGANIZATION_KEY);
    let tenant = TenantContext::active_for_user(&user, active).await?;
    let projects = Project::query()
        .filter(Project::organization_id.eq(tenant.organization.id))
        .order_by(Project::id.desc())
        .get()
        .await?;

    // Guided 5-minute route: every flag is computed from live tenant data.
    let org_id = tenant.organization.id;
    let checklist = serde_json::json!({
        "has_project": !projects.is_empty(),
        "has_member": crate::models::OrganizationMembership::query()
            .filter(crate::models::OrganizationMembership::organization_id.eq(org_id))
            .count().await? > 1,
        "has_file": crate::models::StoredFile::query()
            .filter(crate::models::StoredFile::organization_id.eq(org_id))
            .count().await? > 0,
        "has_api_key": crate::models::ApiKey::query()
            .filter(crate::models::ApiKey::organization_id.eq(org_id))
            .count().await? > 0,
        "has_webhook": crate::models::WebhookEndpoint::query()
            .filter(crate::models::WebhookEndpoint::organization_id.eq(org_id))
            .count().await? > 0,
        "has_subscription": crate::models::Subscription::query()
            .filter(crate::models::Subscription::organization_id.eq(org_id))
            .count().await? > 0,
    });

    // Nexus business metrics, computed live from tenant data.
    let metrics = serde_json::json!({
        "customers": crate::models::Customer::query()
            .filter(crate::models::Customer::organization_id.eq(org_id))
            .count().await?,
        "open_work_orders": crate::models::WorkOrder::query()
            .filter(crate::models::WorkOrder::organization_id.eq(org_id)
                & crate::models::WorkOrder::status.ne("completed")
                & crate::models::WorkOrder::status.ne("canceled"))
            .count().await?,
        "completed_work_orders": crate::models::WorkOrder::query()
            .filter(crate::models::WorkOrder::organization_id.eq(org_id)
                & crate::models::WorkOrder::status.eq("completed"))
            .count().await?,
        "approved_quotes_cents": crate::models::Quote::query()
            .filter(crate::models::Quote::organization_id.eq(org_id)
                & crate::models::Quote::status.eq("approved"))
            .get().await?.iter().map(|q| q.total_cents).sum::<i64>(),
    });

    let recent_orders = crate::models::WorkOrder::query()
        .filter(crate::models::WorkOrder::organization_id.eq(org_id))
        .order_by(crate::models::WorkOrder::id.desc())
        .limit(5)
        .get()
        .await?;
    let recent_quotes = crate::models::Quote::query()
        .filter(crate::models::Quote::organization_id.eq(org_id))
        .order_by(crate::models::Quote::id.desc())
        .limit(5)
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! { "name" => &user.name, projects, checklist, metrics, recent_orders, recent_quotes, "organization_id" => tenant.organization.id, "locale" => crate::http::handlers::profile::locale_for(&user).await },
    ))
}

#[laravel::auth::page(home)]
#[cfg(not(feature = "pro"))]
/// Show.
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let projects = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! { "name" => &user.name, projects, "locale" => crate::http::handlers::profile::locale_for(&user).await },
    ))
}
