//! Work orders handler (Nexus, SPEC-008, SPEC-032, SPEC-035).
//!
//! Enforces typed RBAC + object-level technician authorization (`FIND-002`),
//! typed state transitions (`WorkOrderStatus`), transactional creation and
//! completion with row-level locks (`FIND-006`), idempotent checklist state
//! assignment with optimistic versioning, batched checklist loading (zero N+1,
//! `FIND-020`), and non-destructive `report` updates.

use std::collections::HashMap;

use base64::Engine;
use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::quotes::{active_tenant, active_write_tenant, tenant_customer};
use crate::models::{
    Customer, OrganizationMembership, ServiceTemplate, User, WorkOrder, WorkOrderChecklistItem, WorkOrderEvidence,
};
use crate::support::authorization::Permission;
use crate::support::nexus_domain::{
    TemplateChecklistItem, WorkOrderPriority, WorkOrderStatus, parse_template_checklist, validate_evidence_upload,
    validate_iana_timezone,
};
use crate::support::pdf::{WorkOrderPdfCheck, WorkOrderPdfDocument, render_work_order_pdf};
use crate::support::tenancy::TenantContext;

/// Allocates the next sequential work-order number (`OS-0001`, `OS-0002`, ...)
/// for an organization. Call inside a transaction.
pub async fn next_order_number(org_id: i64) -> laravel::Result<String> {
    let count = WorkOrder::query()
        .filter(WorkOrder::organization_id.eq(org_id))
        .count()
        .await?;
    Ok(format!("OS-{:04}", count + 1))
}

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
    /// Optional tenant versioned `ServiceTemplate` id (overrides built-in `template`).
    pub service_template_id: Option<i64>,
    /// Operational priority (`low` | `normal` | `high` | `urgent`).
    pub priority: Option<String>,
    /// Scheduled date (YYYY-MM-DD).
    pub scheduled_for: Option<String>,
    /// Optional assigned technician user id (must belong to the active organization).
    pub assigned_user_id: Option<i64>,
    /// Optional IANA timezone identifier (defaults to `America/Sao_Paulo`).
    pub timezone: Option<String>,
}

/// Work orders list (backoffice agenda) for the active tenant.
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    let can_read_all = tenant.can_permission(Permission::FieldOrdersReadAll);
    let can_read_assigned = tenant.can_permission(Permission::FieldOrdersReadAssigned);
    if !can_read_all && !can_read_assigned {
        laravel::abort!(403, "Your role cannot view work orders.");
    }

    let assigned_only = if can_read_all { None } else { Some(user.id) };
    let orders = work_orders_json(&tenant, assigned_only).await?;
    let customers = Customer::query()
        .filter(Customer::organization_id.eq(tenant.organization.id))
        .order_by(Customer::name.asc())
        .limit(200)
        .get()
        .await?;
    let service_templates = ServiceTemplate::query()
        .filter(ServiceTemplate::organization_id.eq(tenant.organization.id) & ServiceTemplate::active.eq(true))
        .order_by(ServiceTemplate::code.asc())
        .order_by(ServiceTemplate::version.desc())
        .limit(100)
        .get()
        .await?;

    Ok(inertia::render(
        "FieldService/WorkOrders",
        props! {
            orders,
            customers,
            service_templates,
            can_reopen => tenant.can_permission(Permission::FieldOrdersReopen),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Technician mobile-first field view (online): strictly scoped to the
/// authenticated technician's assigned orders unless the user holds
/// `FieldOrdersReadAll` (e.g. operations manager / dispatcher).
pub async fn field(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    let can_read_all = tenant.can_permission(Permission::FieldOrdersReadAll);
    let can_read_assigned = tenant.can_permission(Permission::FieldOrdersReadAssigned);
    if !can_read_all && !can_read_assigned {
        laravel::abort!(403, "Your role cannot access the field view.");
    }

    // Technicians see strictly their own assigned work orders (`AC-FIELD-001`).
    let assigned_only = if can_read_all { None } else { Some(user.id) };
    let orders = work_orders_json(&tenant, assigned_only).await?;

    Ok(inertia::render(
        "Field/Index",
        props! {
            orders,
            assigned_only => assigned_only.is_some(),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Batched work-order loader with zero N+1 checklist queries (`FIND-020`).
async fn work_orders_json(tenant: &TenantContext, assigned_user_id: Option<i64>) -> laravel::Result<serde_json::Value> {
    let orders = match assigned_user_id {
        Some(uid) => {
            WorkOrder::query()
                .filter(WorkOrder::organization_id.eq(tenant.organization.id) & WorkOrder::assigned_user_id.eq(uid))
                .order_by(WorkOrder::id.desc())
                .limit(100)
                .get()
                .await?
        }
        None => {
            WorkOrder::query()
                .filter(WorkOrder::organization_id.eq(tenant.organization.id))
                .order_by(WorkOrder::id.desc())
                .limit(100)
                .get()
                .await?
        }
    };

    if orders.is_empty() {
        return Ok(serde_json::Value::Array(Vec::new()));
    }

    let order_ids: Vec<i64> = orders.iter().map(|o| o.id).collect();
    let all_items = WorkOrderChecklistItem::query()
        .filter(
            WorkOrderChecklistItem::organization_id.eq(tenant.organization.id)
                & WorkOrderChecklistItem::work_order_id.is_in(order_ids.clone()),
        )
        .order_by(WorkOrderChecklistItem::id.asc())
        .get()
        .await?;
    let all_evidences = WorkOrderEvidence::query()
        .filter(
            WorkOrderEvidence::organization_id.eq(tenant.organization.id)
                & WorkOrderEvidence::work_order_id.is_in(order_ids),
        )
        .order_by(WorkOrderEvidence::id.desc())
        .get()
        .await?;

    let mut items_by_order: HashMap<i64, Vec<serde_json::Value>> = HashMap::new();
    for item in all_items {
        items_by_order.entry(item.work_order_id).or_default().push(json!({
            "id": item.id,
            "label": item.label,
            "required": item.required,
            "done": item.done,
            "version": item.version,
        }));
    }

    let mut evidences_by_order: HashMap<i64, Vec<serde_json::Value>> = HashMap::new();
    for ev in all_evidences {
        evidences_by_order.entry(ev.work_order_id).or_default().push(json!({
            "id": ev.id,
            "kind": ev.kind,
            "caption": ev.caption,
            "filename": ev.filename,
            "mime_type": ev.mime_type,
            "size_bytes": ev.size_bytes,
            "download_url": format!("/work-orders/{}/evidences/{}", ev.work_order_id, ev.id),
        }));
    }

    let out = orders
        .iter()
        .map(|order| {
            let local_window = match (order.scheduled_start_at, order.scheduled_end_at) {
                (Some(s), Some(e)) => match (s.in_tz(&order.timezone), e.in_tz(&order.timezone)) {
                    (Ok(zs), Ok(ze)) => Some(format!("{} – {}", zs.format("%d/%m %H:%M"), ze.format("%H:%M"))),
                    _ => None,
                },
                _ => None,
            };
            json!({
                "id": order.id,
                "order_number": order.order_number.clone().unwrap_or_else(|| format!("OS-{:04}", order.id)),
                "priority": order.priority,
                "service_template_id": order.service_template_id,
                "customer_id": order.customer_id,
                "assigned_user_id": order.assigned_user_id,
                "title": order.title,
                "status": order.status,
                "version": order.version,
                "scheduled_for": order.scheduled_for,
                "scheduled_window": local_window,
                "timezone": order.timezone,
                "conflict_override_reason": order.conflict_override_reason,
                "report": order.report,
                "checklist": items_by_order.remove(&order.id).unwrap_or_default(),
                "evidences": evidences_by_order.remove(&order.id).unwrap_or_default(),
            })
        })
        .collect();

    Ok(serde_json::Value::Array(out))
}

/// Create a work order with its checklist from a template inside one transaction.
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewWorkOrder>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::FieldOrdersCreate) {
        laravel::abort!(403, "Your role cannot create work orders.");
    }
    let customer = tenant_customer(&tenant, input.customer_id).await?;

    let assigned_user_id = match input.assigned_user_id {
        Some(target_uid) => {
            if !tenant.can_permission(Permission::FieldOrdersAssign) && target_uid != user.id {
                laravel::abort!(403, "Your role cannot assign work orders to other technicians.");
            }
            let is_member = OrganizationMembership::first_where(
                OrganizationMembership::organization_id.eq(tenant.organization.id)
                    & OrganizationMembership::user_id.eq(target_uid),
            )
            .await?
            .is_some();
            if !is_member {
                laravel::abort!(422, "Assigned technician does not belong to this organization.");
            }
            Some(target_uid)
        }
        None => Some(user.id),
    };

    let org_id = tenant.organization.id;
    let customer_id = customer.id;
    let user_id = user.id;
    let title = input.title.clone();
    let scheduled_for = input.scheduled_for.clone();
    let priority = match input.priority.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => match WorkOrderPriority::parse(raw) {
            Some(p) => p.as_str().to_string(),
            None => laravel::abort!(422, "Invalid work order priority."),
        },
        None => WorkOrderPriority::Normal.as_str().to_string(),
    };
    let timezone = input
        .timezone
        .clone()
        .filter(|tz| !tz.trim().is_empty())
        .unwrap_or_else(|| "America/Sao_Paulo".to_string());
    if let Err(msg) = validate_iana_timezone(&timezone) {
        laravel::abort!(422, "{msg}");
    }

    let (service_template_id, template_items): (Option<i64>, Vec<TemplateChecklistItem>) = if let Some(tpl_id) =
        input.service_template_id
    {
        let Some(tpl) =
            ServiceTemplate::first_where(ServiceTemplate::id.eq(tpl_id) & ServiceTemplate::organization_id.eq(org_id))
                .await?
        else {
            laravel::abort!(404);
        };
        let parsed = match parse_template_checklist(&tpl.checklist_json) {
            Ok(items) => items,
            Err(msg) => laravel::abort!(422, "{msg}"),
        };
        (Some(tpl.id), parsed)
    } else {
        let defaults = checklist_template(input.template.as_deref().unwrap_or("generic"))
            .into_iter()
            .map(|label| TemplateChecklistItem {
                label: label.to_string(),
                required: true,
            })
            .collect();
        (None, defaults)
    };

    db::transaction_with_attempts(3, async |_| {
        let order_number = next_order_number(org_id).await?;
        let order = create!(WorkOrder {
            organization_id: org_id,
            customer_id: customer_id,
            order_number: Some(order_number),
            priority: priority.clone(),
            service_template_id: service_template_id,
            title: title.clone(),
            status: WorkOrderStatus::Scheduled.as_str(),
            scheduled_for: scheduled_for.clone(),
            timezone: timezone.clone(),
            assigned_user_id: assigned_user_id,
        })
        .await?;

        for item in &template_items {
            create!(WorkOrderChecklistItem {
                organization_id: org_id,
                work_order_id: order.id,
                label: item.label.clone(),
                required: item.required,
                done: false,
            })
            .await?;
        }

        audit::record(
            Some(user_id),
            Some(org_id),
            "work_order.created",
            "work_order",
            Some(order.id),
        )
        .await?;
        Ok(())
    })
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
    /// Optional technical report (preserves existing value when omitted).
    pub report: Option<String>,
}

/// Transition a work order inside a locked transaction; completion requires all
/// required checklist items to be finished, and reopening terminal orders
/// requires `Permission::FieldOrdersReopen`.
pub async fn transition(
    user: Authenticated<User>,
    session: Session,
    order: WorkOrder,
    Valid(form): Valid<TransitionOrder>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    tenant_order(&tenant, &order).await?;
    ensure_order_access(&tenant, &user, &order)?;

    let Some(next) = WorkOrderStatus::parse(&form.to) else {
        laravel::abort!(422, "Invalid work order transition.");
    };

    let current_initial = WorkOrderStatus::parse(&order.status).unwrap_or(WorkOrderStatus::Scheduled);
    if current_initial.is_terminal() {
        if !tenant.can_permission(Permission::FieldOrdersReopen) {
            laravel::abort!(403, "Your role cannot reopen completed or canceled work orders.");
        }
    } else if next == WorkOrderStatus::Completed {
        if !tenant.can_permission(Permission::FieldOrdersComplete) {
            laravel::abort!(403, "Your role cannot complete work orders.");
        }
    } else if !tenant.can_permission(Permission::FieldOrdersExecute) {
        laravel::abort!(403, "Your role cannot execute work orders.");
    }

    let order_id = order.id;
    let org_id = tenant.organization.id;
    let user_id = user.id;
    let incoming_report = form.report.clone();
    let can_reopen = tenant.can_permission(Permission::FieldOrdersReopen);
    let now_ts = laravel::now().timestamp();

    db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = WorkOrder::query()
            .filter(WorkOrder::id.eq(order_id) & WorkOrder::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        let current = WorkOrderStatus::parse(&locked.status).unwrap_or(WorkOrderStatus::Scheduled);
        let valid_transition = if current.is_terminal() {
            can_reopen && current.can_reopen_to(next)
        } else {
            current.can_transition_to(next)
        };
        if !valid_transition {
            laravel::abort!(422, "Invalid work order transition.");
        }

        if next == WorkOrderStatus::Completed {
            let pending = WorkOrderChecklistItem::query()
                .filter(
                    WorkOrderChecklistItem::work_order_id.eq(order_id)
                        & WorkOrderChecklistItem::organization_id.eq(org_id)
                        & WorkOrderChecklistItem::required.eq(true)
                        & WorkOrderChecklistItem::done.eq(false),
                )
                .count()
                .await?;
            if pending > 0 {
                laravel::abort!(422, "Required checklist items are still pending.");
            }
        }

        // Preserve any previously saved report when `form.report` is omitted (`FIND-020`).
        let merged_report = incoming_report.clone().or_else(|| locked.report.clone());
        let started_at = if next == WorkOrderStatus::InProgress && locked.started_at.is_none() {
            Some(now_ts)
        } else {
            locked.started_at
        };
        let completed_at = if next == WorkOrderStatus::Completed {
            Some(now_ts)
        } else if current == WorkOrderStatus::Completed {
            None
        } else {
            locked.completed_at
        };
        let next_version = locked.version + 1;

        update!(locked {
            status: next.as_str(),
            version: next_version,
            report: merged_report,
            started_at: started_at,
            completed_at: completed_at,
        })
        .await?;

        let event_name = if current.is_terminal() {
            format!("work_order.reopened_{}", next.as_str())
        } else {
            format!("work_order.{}", next.as_str())
        };
        audit::record(Some(user_id), Some(org_id), &event_name, "work_order", Some(order_id)).await?;

        Ok(())
    })
    .await?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
/// Idempotent checklist update payload (FIND-006).
/// When `completed` is omitted, falls back to flipping the item state for
/// backward compatibility with existing form callers; new callers should send
/// explicit `completed`, `expected_version`, and `operation_id`.
pub struct ChecklistItemUpdate {
    /// Explicit target state (`true` = done, `false` = pending).
    pub completed: Option<bool>,
    /// Optimistic concurrency version expected by the caller.
    pub expected_version: Option<i32>,
    /// Client-supplied idempotency token for safe retries.
    pub operation_id: Option<String>,
}

/// Update a checklist item atomically under a lock on its parent work order.
/// Refuses edits on completed/canceled orders (`AC-FIELD-003`) and enforces
/// object-level technician authorization (`AC-FIELD-001`).
pub async fn toggle_item(
    user: Authenticated<User>,
    session: Session,
    item: WorkOrderChecklistItem,
    Valid(input): Valid<ChecklistItemUpdate>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if item.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::FieldOrdersExecute) {
        laravel::abort!(403, "Your role cannot change checklists.");
    }

    let item_id = item.id;
    let work_order_id = item.work_order_id;
    let org_id = tenant.organization.id;
    let user_id = user.id;
    let can_read_all = tenant.can_permission(Permission::FieldOrdersReadAll);
    let completed_opt = input.completed;
    let expected_version = input.expected_version;
    let operation_id = input.operation_id.clone();

    db::transaction_with_attempts(3, async |_| {
        let Some(parent) = WorkOrder::query()
            .filter(WorkOrder::id.eq(work_order_id) & WorkOrder::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        if !can_read_all && parent.assigned_user_id != Some(user_id) {
            laravel::abort!(403, "You can only update checklists on work orders assigned to you.");
        }

        let parent_status = WorkOrderStatus::parse(&parent.status).unwrap_or(WorkOrderStatus::Scheduled);
        if parent_status.is_terminal() {
            laravel::abort!(422, "Cannot modify checklist of a completed or canceled work order.");
        }

        let Some(mut locked_item) = WorkOrderChecklistItem::query()
            .filter(WorkOrderChecklistItem::id.eq(item_id) & WorkOrderChecklistItem::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        // Idempotent replay: same operation_id was already applied.
        if let Some(ref op_id) = operation_id
            && locked_item.last_operation_id.as_deref() == Some(op_id.as_str())
        {
            return Ok(());
        }

        if let Some(expected) = expected_version
            && locked_item.version != expected
        {
            laravel::abort!(409, "Checklist item was modified concurrently; refresh and retry.");
        }

        let target_done = completed_opt.unwrap_or(!locked_item.done);
        let next_version = locked_item.version + 1;
        let next_op = operation_id.clone().or_else(|| locked_item.last_operation_id.clone());

        update!(locked_item {
            done: target_done,
            version: next_version,
            last_operation_id: next_op,
        })
        .await?;

        Ok(())
    })
    .await?;

    Ok(Redirect::back())
}

/// Assert the work order belongs to the tenant (404 otherwise).
pub async fn tenant_order(tenant: &TenantContext, order: &WorkOrder) -> laravel::Result<()> {
    if order.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    Ok(())
}

/// Object-level authorization: technicians without `FieldOrdersReadAll` may
/// only view or operate on work orders explicitly assigned to them.
fn ensure_order_access(tenant: &TenantContext, user: &User, order: &WorkOrder) -> laravel::Result<()> {
    if tenant.can_permission(Permission::FieldOrdersReadAll) {
        return Ok(());
    }
    if tenant.can_permission(Permission::FieldOrdersReadAssigned) && order.assigned_user_id == Some(user.id) {
        return Ok(());
    }
    laravel::abort!(403, "You are not authorized to access this work order.");
}

#[laravel::input]
#[validate(authenticated)]
/// Payload for attaching a private evidence file to a work order (SPEC-008 / R3).
pub struct NewWorkOrderEvidence {
    #[validate(required, max_length(200))]
    /// Original filename (path separators and traversal segments are rejected).
    pub filename: String,
    #[validate(required, max_length(100))]
    /// Declared MIME type (`image/jpeg`, `image/png`, `image/webp`, `application/pdf`).
    pub mime_type: String,
    #[validate(required)]
    /// Base64-encoded file bytes (decoded payload must be <= 5 MiB).
    pub content_base64: String,
    /// Optional kind (`photo` | `document` | `signature`).
    pub kind: Option<String>,
    /// Optional caption describing the evidence.
    pub caption: Option<String>,
}

/// Uploads a private work-order evidence file to `laravel::storage` (default private disk),
/// enforcing tenant isolation (`404`), technician assignment (`403`), MIME allowlist,
/// and non-terminal order state (`SEC-008-01`, `SEC-008-02`).
pub async fn upload_evidence(
    user: Authenticated<User>,
    session: Session,
    order: WorkOrder,
    Valid(input): Valid<NewWorkOrderEvidence>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    tenant_order(&tenant, &order).await?;
    ensure_order_access(&tenant, &user, &order)?;
    if !tenant.can_permission(Permission::FieldOrdersExecute) {
        laravel::abort!(403, "Your role cannot upload work order evidences.");
    }

    let status = WorkOrderStatus::parse(&order.status).unwrap_or(WorkOrderStatus::Scheduled);
    if status.is_terminal() {
        laravel::abort!(422, "Cannot attach evidences to a completed or canceled work order.");
    }

    let decoded = match base64::engine::general_purpose::STANDARD.decode(input.content_base64.trim()) {
        Ok(bytes) => bytes,
        Err(_) => laravel::abort!(422, "content_base64 is not valid base64."),
    };
    let canonical_mime = match validate_evidence_upload(&input.filename, &input.mime_type, decoded.len()) {
        Ok(mime) => mime,
        Err(msg) => laravel::abort!(422, "{msg}"),
    };

    let kind = match input.kind.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some("photo") | None => "photo",
        Some("document") => "document",
        Some("signature") => "signature",
        Some(_) => laravel::abort!(422, "Invalid evidence kind."),
    };
    let caption = input
        .caption
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(240).collect::<String>());

    let filename = input.filename.trim().to_string();
    let size_bytes = decoded.len() as i64;
    let storage_key = format!(
        "tenants/{}/work-orders/{}/evidences/{}-{}",
        tenant.organization.id,
        order.id,
        laravel::str::random(16),
        filename
    );

    storage::put(&storage_key, decoded).await?;

    let created = create!(WorkOrderEvidence {
        organization_id: tenant.organization.id,
        work_order_id: order.id,
        uploaded_by_user_id: Some(user.id),
        kind: kind,
        caption: caption,
        filename: filename,
        mime_type: canonical_mime,
        size_bytes: size_bytes,
        storage_key: storage_key,
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "work_order.evidence_uploaded",
        "work_order_evidence",
        Some(created.id),
    )
    .await?;

    Ok(Redirect::back())
}

/// Streams a private work-order evidence file after checking tenant isolation (`404`)
/// and technician object-level authorization (`403`).
pub async fn download_evidence(
    user: Authenticated<User>,
    session: Session,
    order: WorkOrder,
    evidence: WorkOrderEvidence,
) -> laravel::Result<Response> {
    let tenant = active_tenant(&user, &session).await?;
    tenant_order(&tenant, &order).await?;
    if evidence.organization_id != tenant.organization.id || evidence.work_order_id != order.id {
        laravel::abort!(404);
    }
    ensure_order_access(&tenant, &user, &order)?;

    let bytes = storage::get(&evidence.storage_key).await?;
    let safe_filename: String = evidence
        .filename
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(*c, '.' | '-' | '_' | ' '))
        .collect();
    let display_name = if safe_filename.is_empty() {
        "evidence".to_string()
    } else {
        safe_filename
    };

    let mut response = Response::new(bytes.to_vec());
    response.headers_mut().insert(
        "content-type",
        evidence
            .mime_type
            .parse()
            .unwrap_or_else(|_| "application/octet-stream".parse().expect("valid header")),
    );
    response.headers_mut().insert(
        "content-disposition",
        format!("inline; filename=\"{display_name}\"")
            .parse()
            .expect("valid header"),
    );
    response
        .headers_mut()
        .insert("cache-control", "private, no-store".parse().expect("valid header"));
    response
        .headers_mut()
        .insert("x-content-type-options", "nosniff".parse().expect("valid header"));
    Ok(response)
}

/// Streams a real PDF 1.4 technical report for a work order (`FIND-015`).
pub async fn pdf(user: Authenticated<User>, session: Session, order: WorkOrder) -> laravel::Result<Response> {
    let tenant = active_tenant(&user, &session).await?;
    tenant_order(&tenant, &order).await?;
    ensure_order_access(&tenant, &user, &order)?;

    let customer = Customer::find(order.customer_id).await?;
    let items = WorkOrderChecklistItem::query()
        .filter(
            WorkOrderChecklistItem::work_order_id.eq(order.id)
                & WorkOrderChecklistItem::organization_id.eq(tenant.organization.id),
        )
        .order_by(WorkOrderChecklistItem::id.asc())
        .get()
        .await?;

    let checks: Vec<WorkOrderPdfCheck<'_>> = items
        .iter()
        .map(|i| WorkOrderPdfCheck {
            label: &i.label,
            required: i.required,
            done: i.done,
        })
        .collect();

    let status_label = match order.status.as_str() {
        "draft" => "Rascunho",
        "scheduled" => "Agendada",
        "assigned" => "Atribuída",
        "en_route" => "Em deslocamento",
        "on_site" => "No local",
        "in_progress" => "Em execução",
        "paused" => "Pausada",
        "awaiting_parts" => "Aguardando peças",
        "awaiting_approval" => "Aguardando aprovação",
        "completed" => "Concluída",
        "canceled" => "Cancelada",
        other => other,
    };

    let bytes = render_work_order_pdf(&WorkOrderPdfDocument {
        organization_name: &tenant.organization.name,
        order_id: order.id,
        title: &order.title,
        status_label,
        customer_name: customer.as_ref().map(|c| c.name.as_str()).unwrap_or("Cliente"),
        scheduled_for: order.scheduled_for.as_deref(),
        timezone: &order.timezone,
        report: order.report.as_deref(),
        checklist: &checks,
    });

    let mut response = Response::new(bytes);
    response
        .headers_mut()
        .insert("content-type", "application/pdf".parse().expect("valid header"));
    response.headers_mut().insert(
        "content-disposition",
        format!("inline; filename=\"os-{}.pdf\"", order.id)
            .parse()
            .expect("valid header"),
    );
    response
        .headers_mut()
        .insert("cache-control", "private, no-store".parse().expect("valid header"));
    Ok(response)
}

/// Printable technical report for a work order (browser print fallback).
pub async fn report(user: Authenticated<User>, session: Session, order: WorkOrder) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    tenant_order(&tenant, &order).await?;
    ensure_order_access(&tenant, &user, &order)?;

    let customer = Customer::find(order.customer_id).await?;
    let items = WorkOrderChecklistItem::query()
        .filter(
            WorkOrderChecklistItem::work_order_id.eq(order.id)
                & WorkOrderChecklistItem::organization_id.eq(tenant.organization.id),
        )
        .order_by(WorkOrderChecklistItem::id.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "FieldService/Report",
        props! {
            order => json!({
                "id": order.id,
                "title": order.title,
                "status": order.status,
                "scheduled_for": order.scheduled_for,
                "timezone": order.timezone,
                "report": order.report,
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
