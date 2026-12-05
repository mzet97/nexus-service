//! Scheduling and dispatch handler (SPEC-009 / R3, closes `FIND-014`).
//!
//! Provides day/week technician dispatch board backed by UTC
//! `scheduled_start_at`/`scheduled_end_at` + IANA `timezone`, transactional
//! overlap conflict detection (`409 Conflict`), and audited override requiring
//! `Permission::SchedulingReschedule` plus a non-empty justification.

use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::{Dates, ToSpan, civil};
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::quotes::{active_tenant, active_write_tenant};
use crate::http::handlers::work_orders::tenant_order;
use crate::models::{Customer, OrganizationMembership, User, WorkOrder};
use crate::support::authorization::Permission;
use crate::support::nexus_domain::{
    WorkOrderPriority, WorkOrderStatus, intervals_overlap, parse_schedule_timestamp, validate_iana_timezone,
};

#[laravel::query]
/// Query parameters for the scheduling dispatch board (`GET /scheduling`).
pub struct SchedulingQuery {
    /// Anchor calendar date (`YYYY-MM-DD`). Defaults to today in `America/Sao_Paulo`.
    pub date: Option<String>,
    /// Calendar window: `day` or `week` (default `week`).
    pub view: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
/// Payload for assigning and scheduling (or rescheduling) a work order.
pub struct DispatchWorkOrder {
    #[validate(required)]
    /// Target technician user id (must be a member of the active organization).
    pub assigned_user_id: i64,
    #[validate(required)]
    /// Scheduled start timestamp (ISO-8601 UTC/offset or local `YYYY-MM-DDTHH:MM`).
    pub scheduled_start_at: String,
    #[validate(required)]
    /// Scheduled end timestamp (must be strictly greater than `scheduled_start_at`).
    pub scheduled_end_at: String,
    /// Valid IANA timezone identifier (defaults to `America/Sao_Paulo`).
    pub timezone: Option<String>,
    /// Optional priority (`low` | `normal` | `high` | `urgent`).
    pub priority: Option<String>,
    /// Explicitly override a detected technician overlap conflict (requires `SchedulingReschedule`).
    pub force_override: Option<bool>,
    /// Required justification (>= 5 chars) when `force_override` is true.
    pub override_reason: Option<String>,
}

/// Renders the operational scheduling and dispatch calendar (`GET /scheduling`).
pub async fn index(
    user: Authenticated<User>,
    session: Session,
    Query(query): Query<SchedulingQuery>,
) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::SchedulingRead) {
        laravel::abort!(403, "Your role cannot view the scheduling board.");
    }

    let view_mode = match query.view.as_deref() {
        Some("day") => "day",
        _ => "week",
    };

    let anchor_date = query
        .date
        .as_deref()
        .and_then(|raw| raw.trim().parse::<civil::Date>().ok())
        .unwrap_or_else(|| {
            laravel::now()
                .in_tz("America/Sao_Paulo")
                .map(|z| z.date())
                .unwrap_or_else(|_| laravel::now().date())
        });

    let span_days = if view_mode == "day" { 1 } else { 7 };
    let window_end_date = anchor_date.plus((span_days - 1).days());

    let org_id = tenant.organization.id;
    let memberships = OrganizationMembership::query()
        .filter(OrganizationMembership::organization_id.eq(org_id))
        .order_by(OrganizationMembership::id.asc())
        .get()
        .await?;

    let member_user_ids: Vec<i64> = memberships.iter().map(|m| m.user_id).collect();
    let users = if member_user_ids.is_empty() {
        Vec::new()
    } else {
        User::query().filter(User::id.is_in(member_user_ids)).get().await?
    };
    let user_map: HashMap<i64, &User> = users.iter().map(|u| (u.id, u)).collect();

    let customers = Customer::query()
        .filter(Customer::organization_id.eq(org_id))
        .order_by(Customer::name.asc())
        .limit(200)
        .get()
        .await?;
    let customer_map: HashMap<i64, &str> = customers.iter().map(|c| (c.id, c.name.as_str())).collect();

    let orders = WorkOrder::query()
        .filter(WorkOrder::organization_id.eq(org_id))
        .order_by(WorkOrder::scheduled_start_at.asc())
        .order_by(WorkOrder::id.desc())
        .limit(200)
        .get()
        .await?;

    let mut unassigned = Vec::new();
    let mut scheduled = Vec::new();
    let mut tech_counts: HashMap<i64, usize> = HashMap::new();

    let window_start_str = anchor_date.to_string();
    let window_end_str = window_end_date.to_string();

    for order in &orders {
        let status = WorkOrderStatus::parse(&order.status).unwrap_or(WorkOrderStatus::Scheduled);
        if status.is_terminal() {
            continue;
        }

        let start_iso = order.scheduled_start_at.map(|ts| ts.to_string());
        let end_iso = order.scheduled_end_at.map(|ts| ts.to_string());
        let local_date = order
            .scheduled_start_at
            .and_then(|ts| ts.in_tz(&order.timezone).ok().map(|z| z.date().to_string()))
            .or_else(|| order.scheduled_for.clone());
        let local_start = order
            .scheduled_start_at
            .and_then(|ts| ts.in_tz(&order.timezone).ok().map(|z| z.format("%d/%m %H:%M")));
        let local_end = order
            .scheduled_end_at
            .and_then(|ts| ts.in_tz(&order.timezone).ok().map(|z| z.format("%H:%M")));

        let assigned_name = order
            .assigned_user_id
            .and_then(|uid| user_map.get(&uid).map(|u| u.name.clone()));

        let card = json!({
            "id": order.id,
            "order_number": order.order_number.clone().unwrap_or_else(|| format!("OS-{:04}", order.id)),
            "customer_id": order.customer_id,
            "customer_name": customer_map.get(&order.customer_id).copied().unwrap_or("Cliente"),
            "title": order.title,
            "status": order.status,
            "priority": order.priority,
            "assigned_user_id": order.assigned_user_id,
            "assigned_user_name": assigned_name,
            "scheduled_for": order.scheduled_for,
            "scheduled_start_at": start_iso,
            "scheduled_end_at": end_iso,
            "local_date": local_date,
            "local_window": match (local_start, local_end) {
                (Some(s), Some(e)) => Some(format!("{s} – {e}")),
                _ => None,
            },
            "timezone": order.timezone,
            "conflict_override_reason": order.conflict_override_reason,
            "version": order.version,
        });

        if order.scheduled_start_at.is_none() || order.scheduled_end_at.is_none() || order.assigned_user_id.is_none() {
            unassigned.push(card);
        } else {
            let in_window = local_date
                .as_deref()
                .map(|d| d >= window_start_str.as_str() && d <= window_end_str.as_str())
                .unwrap_or(true);
            if in_window {
                if let Some(uid) = order.assigned_user_id {
                    *tech_counts.entry(uid).or_insert(0) += 1;
                }
                scheduled.push(card);
            }
        }
    }

    let technicians: Vec<serde_json::Value> = memberships
        .iter()
        .filter_map(|m| {
            let u = user_map.get(&m.user_id)?;
            Some(json!({
                "id": u.id,
                "name": u.name,
                "email": u.email,
                "role": m.role,
                "scheduled_count": tech_counts.get(&u.id).copied().unwrap_or(0),
            }))
        })
        .collect();

    Ok(inertia::render(
        "FieldService/Scheduling",
        props! {
            date => anchor_date.to_string(),
            view => view_mode,
            window_start => window_start_str,
            window_end => window_end_str,
            unassigned,
            scheduled,
            technicians,
            can_assign => tenant.can_permission(Permission::SchedulingAssign),
            can_reschedule => tenant.can_permission(Permission::SchedulingReschedule),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Atomically assigns and schedules a work order with row-level lock overlap
/// conflict detection (`409 Conflict`) and audited override (`FIND-014`).
pub async fn dispatch(
    user: Authenticated<User>,
    session: Session,
    order: WorkOrder,
    Valid(input): Valid<DispatchWorkOrder>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    tenant_order(&tenant, &order).await?;

    if !tenant.can_permission(Permission::SchedulingAssign) {
        laravel::abort!(403, "Your role cannot assign or dispatch work orders.");
    }

    let is_reschedule = order.scheduled_start_at.is_some() && order.assigned_user_id.is_some();
    let force_override = input.force_override.unwrap_or(false);
    if (is_reschedule || force_override) && !tenant.can_permission(Permission::SchedulingReschedule) {
        laravel::abort!(
            403,
            "Your role cannot reschedule work orders or override scheduling conflicts."
        );
    }

    let tz = input
        .timezone
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("America/Sao_Paulo")
        .to_string();
    if let Err(msg) = validate_iana_timezone(&tz) {
        laravel::abort!(422, "{msg}");
    }

    let start_ts = match parse_schedule_timestamp(&input.scheduled_start_at, &tz) {
        Ok(ts) => ts,
        Err(msg) => laravel::abort!(422, "{msg}"),
    };
    let end_ts = match parse_schedule_timestamp(&input.scheduled_end_at, &tz) {
        Ok(ts) => ts,
        Err(msg) => laravel::abort!(422, "{msg}"),
    };
    if end_ts <= start_ts {
        laravel::abort!(422, "scheduled_end_at must be strictly after scheduled_start_at.");
    }

    let next_priority = match input.priority.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => match WorkOrderPriority::parse(raw) {
            Some(p) => p.as_str().to_string(),
            None => laravel::abort!(422, "Invalid work order priority."),
        },
        None => order.priority.clone(),
    };

    let org_id = tenant.organization.id;
    let target_tech_id = input.assigned_user_id;
    let is_member = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(org_id) & OrganizationMembership::user_id.eq(target_tech_id),
    )
    .await?
    .is_some();
    if !is_member {
        laravel::abort!(422, "Assigned technician does not belong to this organization.");
    }

    let override_reason = input
        .override_reason
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let scheduled_for_label = start_ts
        .in_tz(&tz)
        .map(|z| z.date().to_string())
        .unwrap_or_else(|_| start_ts.to_string());

    let order_id = order.id;
    let user_id = user.id;

    db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = WorkOrder::query()
            .filter(WorkOrder::id.eq(order_id) & WorkOrder::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        let current_status = WorkOrderStatus::parse(&locked.status).unwrap_or(WorkOrderStatus::Scheduled);
        if current_status.is_terminal() {
            laravel::abort!(422, "Cannot schedule or dispatch a completed or canceled work order.");
        }

        // Lock all scheduled rows for the target technician to prevent double-booking races.
        let tech_orders = WorkOrder::query()
            .filter(
                WorkOrder::organization_id.eq(org_id)
                    & WorkOrder::assigned_user_id.eq(target_tech_id)
                    & WorkOrder::id.ne(order_id),
            )
            .lock_for_update()
            .get()
            .await?;

        let mut conflicting_number: Option<String> = None;
        for existing in &tech_orders {
            let ex_status = WorkOrderStatus::parse(&existing.status).unwrap_or(WorkOrderStatus::Scheduled);
            if ex_status.is_terminal() {
                continue;
            }
            if let (Some(ex_start), Some(ex_end)) = (existing.scheduled_start_at, existing.scheduled_end_at)
                && intervals_overlap(ex_start, ex_end, start_ts, end_ts)
            {
                conflicting_number = Some(
                    existing
                        .order_number
                        .clone()
                        .unwrap_or_else(|| format!("OS-{:04}", existing.id)),
                );
                break;
            }
        }

        let used_override = if let Some(conflict_ref) = conflicting_number {
            if !force_override {
                laravel::abort!(
                    409,
                    "Conflito de agenda: o técnico já possui atendimento sobreposto ({conflict_ref}) nesta janela."
                );
            }
            match override_reason.as_deref() {
                Some(reason) if reason.chars().count() >= 5 => true,
                _ => {
                    laravel::abort!(
                        422,
                        "Sobreposição de agenda exige justificativa de pelo menos 5 caracteres."
                    );
                }
            }
        } else {
            false
        };

        let next_status = match current_status {
            WorkOrderStatus::Draft | WorkOrderStatus::Scheduled => WorkOrderStatus::Assigned.as_str(),
            other => other.as_str(),
        };
        let next_version = locked.version + 1;
        let persisted_override = if used_override { override_reason.clone() } else { None };

        update!(locked {
            assigned_user_id: Some(target_tech_id),
            scheduled_start_at: Some(start_ts),
            scheduled_end_at: Some(end_ts),
            scheduled_for: Some(scheduled_for_label.clone()),
            timezone: tz.clone(),
            priority: next_priority.clone(),
            status: next_status,
            conflict_override_reason: persisted_override,
            version: next_version,
        })
        .await?;

        let event = if used_override {
            "work_order.dispatched_with_conflict_override"
        } else {
            "work_order.dispatched"
        };
        audit::record(Some(user_id), Some(org_id), event, "work_order", Some(order_id)).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::back())
}
