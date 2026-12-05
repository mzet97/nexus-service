use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
#[cfg(feature = "pro")]
use laravel::prelude::*;

#[cfg(not(feature = "pro"))]
use crate::models::Project;
use crate::models::User;

#[cfg(feature = "pro")]
use crate::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY;
#[cfg(feature = "pro")]
use crate::support::authorization::Permission;
#[cfg(feature = "pro")]
use crate::support::tenancy::TenantContext;

#[laravel::auth::page(home)]
#[cfg(feature = "pro")]
/// Operational executive dashboard backed by live tenant queries (`FIND-016`).
/// Approved quote value includes both `approved` and `converted` proposals so
/// converting a quote into a work order never makes approved revenue vanish.
pub async fn show(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let active: Option<i64> = session.get(ACTIVE_ORGANIZATION_KEY);
    let tenant = TenantContext::active_for_user(&user, active).await?;
    let org_id = tenant.organization.id;
    let can_read_all_orders = tenant.can_permission(Permission::FieldOrdersReadAll);

    let (
        customers_count,
        pending_quotes_count,
        approved_quotes,
        open_orders_count,
        in_progress_orders_count,
        completed_orders_count,
        members_count,
        recent_orders,
        recent_quotes,
    ) = tokio::try_join!(
        async {
            crate::models::Customer::query()
                .filter(crate::models::Customer::organization_id.eq(org_id))
                .count()
                .await
        },
        async {
            crate::models::Quote::query()
                .filter(
                    crate::models::Quote::organization_id.eq(org_id)
                        & crate::models::Quote::status.is_in(["sent", "viewed"]),
                )
                .count()
                .await
        },
        async {
            crate::models::Quote::query()
                .filter(
                    crate::models::Quote::organization_id.eq(org_id)
                        & crate::models::Quote::status.is_in(["approved", "converted"]),
                )
                .get()
                .await
        },
        async {
            if can_read_all_orders {
                crate::models::WorkOrder::query()
                    .filter(
                        crate::models::WorkOrder::organization_id.eq(org_id)
                            & crate::models::WorkOrder::status.ne("completed")
                            & crate::models::WorkOrder::status.ne("canceled"),
                    )
                    .count()
                    .await
            } else {
                crate::models::WorkOrder::query()
                    .filter(
                        crate::models::WorkOrder::organization_id.eq(org_id)
                            & crate::models::WorkOrder::assigned_user_id.eq(user.id)
                            & crate::models::WorkOrder::status.ne("completed")
                            & crate::models::WorkOrder::status.ne("canceled"),
                    )
                    .count()
                    .await
            }
        },
        async {
            crate::models::WorkOrder::query()
                .filter(
                    crate::models::WorkOrder::organization_id.eq(org_id)
                        & crate::models::WorkOrder::status.eq("in_progress"),
                )
                .count()
                .await
        },
        async {
            crate::models::WorkOrder::query()
                .filter(
                    crate::models::WorkOrder::organization_id.eq(org_id)
                        & crate::models::WorkOrder::status.eq("completed"),
                )
                .count()
                .await
        },
        async {
            crate::models::OrganizationMembership::query()
                .filter(crate::models::OrganizationMembership::organization_id.eq(org_id))
                .count()
                .await
        },
        async {
            if can_read_all_orders {
                crate::models::WorkOrder::query()
                    .filter(crate::models::WorkOrder::organization_id.eq(org_id))
                    .order_by(crate::models::WorkOrder::id.desc())
                    .limit(6)
                    .get()
                    .await
            } else {
                crate::models::WorkOrder::query()
                    .filter(
                        crate::models::WorkOrder::organization_id.eq(org_id)
                            & crate::models::WorkOrder::assigned_user_id.eq(user.id),
                    )
                    .order_by(crate::models::WorkOrder::id.desc())
                    .limit(6)
                    .get()
                    .await
            }
        },
        async {
            crate::models::Quote::query()
                .filter(crate::models::Quote::organization_id.eq(org_id))
                .order_by(crate::models::Quote::id.desc())
                .limit(6)
                .get()
                .await
        },
    )?;

    let approved_quotes_cents = approved_quotes
        .iter()
        .try_fold(0_i64, |acc, q| acc.checked_add(q.total_cents))
        .unwrap_or(i64::MAX);

    let metrics = serde_json::json!({
        "customers": customers_count,
        "pending_quotes": pending_quotes_count,
        "open_work_orders": open_orders_count,
        "in_progress_work_orders": in_progress_orders_count,
        "completed_work_orders": completed_orders_count,
        "approved_quotes_cents": approved_quotes_cents,
    });

    // Business onboarding steps computed from real tenant state (never developer checklist).
    let onboarding = serde_json::json!({
        "has_team": members_count > 1,
        "has_customer": customers_count > 0,
        "has_quote": !recent_quotes.is_empty(),
        "has_work_order": !recent_orders.is_empty(),
        "has_completed_order": completed_orders_count > 0,
    });

    Ok(inertia::render(
        "Dashboard",
        props! {
            "name" => &user.name,
            "organization" => &tenant.organization,
            "role" => &tenant.role,
            "is_platform_admin" => user.is_platform_admin,
            metrics,
            onboarding,
            recent_orders,
            recent_quotes,
            "organization_id" => org_id,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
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
