//! Work orders handler (Nexus, SPEC-008). Explicit state machine;
//! completion is blocked while any required checklist item is pending.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::quotes::{active_tenant, tenant_customer};
use crate::models::{User, WorkOrder, WorkOrderChecklistItem};
use crate::support::tenancy::TenantContext;

/// Checklist templates by service type (SPEC-008 initial set).
pub fn checklist_template(kind: &str) -> Vec<&'static str> {
    match kind {
        "cctv_install" => vec![
            "Cameras mounted and aimed",
            "Cabling tested end-to-end",
            "Recorder/NVR configured and recording",
            "Remote viewing tested with the customer",
            "Customer trained on playback",
        ],
        "cctv_maintenance" => vec![
            "Lenses cleaned",
            "Image quality checked per camera",
            "Storage retention verified",
            "Firmware reviewed",
        ],
        "network_install" => vec![
            "Points tested with cable certifier",
            "Switch configured and labeled",
            "Wi-Fi coverage checked",
        ],
        _ => vec!["Service performed", "Customer approval collected"],
    }
}

#[laravel::input]
#[validate(authenticated)]
/// New work order.
pub struct NewWorkOrder {
    #[validate(required)]
    /// Customer id.
    pub customer_id: i64,
    #[validate(required, max_length(255))]
    /// Title.
    pub title: String,
    /// Template kind: cctv_install | cctv_maintenance | network_install | generic.
    pub template: Option<String>,
    /// Scheduled date (YYYY-MM-DD).
    pub scheduled_for: Option<String>,
}

/// Work orders list (agenda) for the active tenant.
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can("crm.read") {
        laravel::abort!(403, "Your role cannot view work orders.");
    }
    let orders = work_orders_json(&tenant).await?;

    Ok(inertia::render(
        "FieldService/WorkOrders",
        props! { orders, organization => &tenant.organization, "locale" => crate::http::handlers::profile::locale_for(&user).await },
    ))
}

/// Technician field view (PWA, online): today's assigned/scheduled work.
pub async fn field(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    let orders = work_orders_json(&tenant).await?;

    Ok(inertia::render(
        "Field/Index",
        props! { orders, organization => &tenant.organization, "locale" => crate::http::handlers::profile::locale_for(&user).await },
    ))
}

async fn work_orders_json(tenant: &TenantContext) -> laravel::Result<serde_json::Value> {
    let orders = WorkOrder::query()
        .filter(WorkOrder::organization_id.eq(tenant.organization.id))
        .order_by(WorkOrder::id.desc())
        .get()
        .await?;
    let mut out = Vec::new();
    for order in &orders {
        let items = WorkOrderChecklistItem::query()
            .filter(WorkOrderChecklistItem::work_order_id.eq(order.id))
            .order_by(WorkOrderChecklistItem::id.asc())
            .get()
            .await?;
        out.push(json!({
            "id": order.id,
            "customer_id": order.customer_id,
            "title": order.title,
            "status": order.status,
            "scheduled_for": order.scheduled_for,
            "report": order.report,
            "checklist": items.iter().map(|i| json!({
                "id": i.id, "label": i.label, "required": i.required, "done": i.done,
            })).collect::<Vec<_>>(),
        }));
    }
    Ok(serde_json::Value::Array(out))
}

/// Create a work order with its checklist from a template.
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewWorkOrder>,
) -> laravel::Result<Redirect> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can("crm.write") {
        laravel::abort!(403, "Your role cannot create work orders.");
    }
    let customer = tenant_customer(&tenant, input.customer_id).await?;

    let order = create!(WorkOrder {
        organization_id: tenant.organization.id,
        customer_id: customer.id,
        title: input.title.clone(),
        status: "scheduled",
        scheduled_for: input.scheduled_for.clone(),
        assigned_user_id: Some(user.id),
    })
    .await?;

    for label in checklist_template(input.template.as_deref().unwrap_or("generic")) {
        create!(WorkOrderChecklistItem {
            organization_id: tenant.organization.id,
            work_order_id: order.id,
            label: label,
            required: true,
            done: false,
        })
        .await?;
    }

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "work_order.created",
        "work_order",
        Some(order.id),
    )
    .await?;
    Ok(Redirect::route(index, ()))
}

#[laravel::input]
#[validate(authenticated)]
/// Work order transition.
pub struct TransitionOrder {
    #[validate(required)]
    /// Target status.
    pub to: String,
    /// Technical report (used at completion).
    pub report: Option<String>,
}

/// Transition a work order; completion requires a finished checklist.
pub async fn transition(
    user: Authenticated<User>,
    session: Session,
    mut order: WorkOrder,
    Valid(form): Valid<TransitionOrder>,
) -> laravel::Result<Redirect> {
    let tenant = active_tenant(&user, &session).await?;
    tenant_order(&tenant, &order).await?;
    if !tenant.can("crm.write") {
        laravel::abort!(403, "Your role cannot change work orders.");
    }

    let next = form.to.as_str();
    let allowed: &[&str] = match order.status.as_str() {
        "draft" => &["scheduled", "canceled"],
        "scheduled" => &["assigned", "in_progress", "canceled"],
        "assigned" => &["en_route", "in_progress", "canceled"],
        "en_route" => &["on_site", "canceled"],
        "on_site" | "in_progress" | "paused" => &[
            "in_progress",
            "paused",
            "awaiting_parts",
            "awaiting_approval",
            "completed",
            "canceled",
        ],
        "awaiting_parts" | "awaiting_approval" => &["in_progress", "canceled"],
        _ => &[],
    };
    if !allowed.contains(&next) {
        laravel::abort!(422, "Invalid work order transition.");
    }

    if next == "completed" {
        let pending = WorkOrderChecklistItem::query()
            .filter(
                WorkOrderChecklistItem::work_order_id.eq(order.id)
                    & WorkOrderChecklistItem::required.eq(true)
                    & WorkOrderChecklistItem::done.eq(false),
            )
            .count()
            .await?;
        if pending > 0 {
            laravel::abort!(422, "Required checklist items are still pending.");
        }
    }

    let id = order.id;
    update!(order {
        status: next,
        report: form.report.clone(),
    })
    .await?;
    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        &format!("work_order.{next}"),
        "work_order",
        Some(id),
    )
    .await?;
    Ok(Redirect::route(index, ()))
}

/// Toggle a checklist item done/pending.
pub async fn toggle_item(
    user: Authenticated<User>,
    session: Session,
    mut item: WorkOrderChecklistItem,
) -> laravel::Result<Redirect> {
    let tenant = active_tenant(&user, &session).await?;
    if item.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can("crm.write") {
        laravel::abort!(403, "Your role cannot change checklists.");
    }
    let done = !item.done;
    update!(item { done: done }).await?;
    Ok(Redirect::route(index, ()))
}

/// Assert the work order belongs to the tenant (404 otherwise).
pub async fn tenant_order(tenant: &TenantContext, order: &WorkOrder) -> laravel::Result<()> {
    if order.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    Ok(())
}

/// Printable technical report for a completed (or any) work order.
/// "PDF" is produced by the browser's print-to-PDF on this page.
pub async fn report(user: Authenticated<User>, session: Session, order: WorkOrder) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    tenant_order(&tenant, &order).await?;
    let customer = crate::models::Customer::find(order.customer_id).await?;
    let items = WorkOrderChecklistItem::query()
        .filter(WorkOrderChecklistItem::work_order_id.eq(order.id))
        .order_by(WorkOrderChecklistItem::id.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "FieldService/Report",
        props! {
            order => json!({
                "id": order.id, "title": order.title, "status": order.status,
                "scheduled_for": order.scheduled_for, "report": order.report,
            }),
            customer => json!({ "name": customer.map(|c| c.name) }),
            organization => &tenant.organization,
            checklist => items.iter().map(|i| json!({
                "label": i.label, "required": i.required, "done": i.done,
            })).collect::<Vec<_>>(),
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}
