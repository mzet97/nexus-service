//! Preventive maintenance plans and idempotent work-order generator (SPEC-011 / R4).
//!
//! Each generation cycle locks the plan inside `db::transaction_with_attempts(3)`,
//! writes `(preventive_plan_id, preventive_period_key)` protected by PostgreSQL
//! `UNIQUE`, copies the linked versioned `ServiceTemplate` checklist snapshot,
//! and advances `next_run_on` by `frequency_days`.

use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::{Dates, ToSpan, civil};
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::quotes::{active_tenant, active_write_tenant, tenant_customer};
use crate::http::handlers::work_orders::next_order_number;
use crate::models::{
    Customer, CustomerAsset, OrganizationMembership, PreventivePlan, ServiceContract, ServiceTemplate, User, WorkOrder,
    WorkOrderChecklistItem,
};
use crate::support::authorization::Permission;
use crate::support::nexus_domain::{WorkOrderStatus, parse_template_checklist};

#[laravel::input]
#[validate(authenticated)]
/// Payload for creating a recurring preventive maintenance plan.
pub struct NewPreventivePlan {
    #[validate(required)]
    /// Customer id (must belong to the active organization).
    pub customer_id: i64,
    /// Optional linked equipment/asset id.
    pub asset_id: Option<i64>,
    /// Optional linked recurring contract id.
    pub contract_id: Option<i64>,
    /// Optional versioned service template id.
    pub service_template_id: Option<i64>,
    /// Optional default technician user id.
    pub assigned_user_id: Option<i64>,
    #[validate(required, max_length(160))]
    /// Plan title.
    pub title: String,
    /// Recurrence interval in days (>= 7, defaults to 30).
    pub frequency_days: Option<i32>,
    #[validate(required)]
    /// Next execution date (`YYYY-MM-DD`).
    pub next_run_on: String,
}

/// Lists preventive maintenance plans and due indicators (`GET /preventive`).
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    let can_read = tenant.can_permission(Permission::PreventiveManage)
        || tenant.can_permission(Permission::FieldOrdersReadAll)
        || tenant.can_permission(Permission::SchedulingRead);
    if !can_read {
        laravel::abort!(403, "Your role cannot view preventive maintenance plans.");
    }

    let org_id = tenant.organization.id;
    let plans = PreventivePlan::query()
        .filter(PreventivePlan::organization_id.eq(org_id))
        .order_by(PreventivePlan::active.desc())
        .order_by(PreventivePlan::next_run_on.asc())
        .limit(200)
        .get()
        .await?;
    let customers = Customer::query()
        .filter(Customer::organization_id.eq(org_id))
        .order_by(Customer::name.asc())
        .limit(200)
        .get()
        .await?;
    let assets = CustomerAsset::query()
        .filter(CustomerAsset::organization_id.eq(org_id))
        .order_by(CustomerAsset::asset_tag.asc())
        .limit(200)
        .get()
        .await?;
    let contracts = ServiceContract::query()
        .filter(ServiceContract::organization_id.eq(org_id))
        .order_by(ServiceContract::contract_number.asc())
        .limit(200)
        .get()
        .await?;
    let templates = ServiceTemplate::query()
        .filter(ServiceTemplate::organization_id.eq(org_id) & ServiceTemplate::active.eq(true))
        .order_by(ServiceTemplate::code.asc())
        .limit(100)
        .get()
        .await?;

    let customer_map: HashMap<i64, &str> = customers.iter().map(|c| (c.id, c.name.as_str())).collect();
    let asset_map: HashMap<i64, String> = assets
        .iter()
        .map(|a| (a.id, format!("{} · {}", a.asset_tag, a.name)))
        .collect();
    let template_map: HashMap<i64, String> = templates
        .iter()
        .map(|t| (t.id, format!("{} v{}", t.code, t.version)))
        .collect();

    let today_str = today_br_date().to_string();
    let mut due_count = 0_usize;

    let rows: Vec<serde_json::Value> = plans
        .iter()
        .map(|p| {
            let is_due = p.active && p.next_run_on.as_str() <= today_str.as_str();
            if is_due {
                due_count += 1;
            }
            json!({
                "id": p.id,
                "title": p.title,
                "customer_id": p.customer_id,
                "customer_name": customer_map.get(&p.customer_id).copied().unwrap_or("Cliente"),
                "asset_label": p.asset_id.and_then(|aid| asset_map.get(&aid).cloned()),
                "template_label": p.service_template_id.and_then(|tid| template_map.get(&tid).cloned()),
                "frequency_days": p.frequency_days,
                "next_run_on": p.next_run_on,
                "last_generated_on": p.last_generated_on,
                "last_work_order_id": p.last_work_order_id,
                "active": p.active,
                "is_due": is_due,
            })
        })
        .collect();

    Ok(inertia::render(
        "FieldService/Preventive",
        props! {
            plans => rows,
            customers,
            assets,
            contracts,
            templates,
            today => today_str,
            due_count,
            can_manage => tenant.can_permission(Permission::PreventiveManage),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Creates a new preventive maintenance plan (`POST /preventive`).
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewPreventivePlan>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::PreventiveManage) {
        laravel::abort!(403, "Your role cannot manage preventive maintenance plans.");
    }

    let customer = tenant_customer(&tenant, input.customer_id).await?;
    let org_id = tenant.organization.id;

    let frequency_days = input.frequency_days.unwrap_or(30);
    if !(7..=730).contains(&frequency_days) {
        laravel::abort!(422, "Preventive frequency must be between 7 and 730 days.");
    }
    if input.next_run_on.trim().parse::<civil::Date>().is_err() {
        laravel::abort!(422, "next_run_on must be a valid YYYY-MM-DD date.");
    }

    let (asset_id, service_location_id) = if let Some(aid) = input.asset_id {
        let Some(asset) = CustomerAsset::first_where(
            CustomerAsset::id.eq(aid)
                & CustomerAsset::organization_id.eq(org_id)
                & CustomerAsset::customer_id.eq(customer.id),
        )
        .await?
        else {
            laravel::abort!(422, "Selected asset does not belong to this customer.");
        };
        (Some(asset.id), asset.service_location_id)
    } else {
        (None, None)
    };

    let contract_id = if let Some(cid) = input.contract_id {
        let valid = ServiceContract::first_where(
            ServiceContract::id.eq(cid)
                & ServiceContract::organization_id.eq(org_id)
                & ServiceContract::customer_id.eq(customer.id),
        )
        .await?
        .is_some();
        if !valid {
            laravel::abort!(422, "Selected contract does not belong to this customer.");
        }
        Some(cid)
    } else {
        None
    };

    let template_id = if let Some(tid) = input.service_template_id {
        let valid =
            ServiceTemplate::first_where(ServiceTemplate::id.eq(tid) & ServiceTemplate::organization_id.eq(org_id))
                .await?
                .is_some();
        if !valid {
            laravel::abort!(422, "Selected service template does not belong to this organization.");
        }
        Some(tid)
    } else {
        None
    };

    let assigned_user_id = if let Some(uid) = input.assigned_user_id {
        let valid = OrganizationMembership::first_where(
            OrganizationMembership::organization_id.eq(org_id) & OrganizationMembership::user_id.eq(uid),
        )
        .await?
        .is_some();
        if !valid {
            laravel::abort!(422, "Assigned technician does not belong to this organization.");
        }
        Some(uid)
    } else {
        None
    };

    let created = create!(PreventivePlan {
        organization_id: org_id,
        customer_id: customer.id,
        service_location_id: service_location_id,
        asset_id: asset_id,
        contract_id: contract_id,
        service_template_id: template_id,
        assigned_user_id: assigned_user_id,
        title: input.title.trim(),
        frequency_days: frequency_days,
        next_run_on: input.next_run_on.trim(),
        active: true,
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(org_id),
        "preventive_plan.created",
        "preventive_plan",
        Some(created.id),
    )
    .await?;

    Ok(Redirect::back())
}

/// Toggles active state on a preventive maintenance plan (`POST /preventive/{id}/toggle`).
pub async fn toggle(
    user: Authenticated<User>,
    session: Session,
    mut plan: PreventivePlan,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if plan.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::PreventiveManage) {
        laravel::abort!(403, "Your role cannot manage preventive maintenance plans.");
    }

    let next_active = !plan.active;
    update!(plan { active: next_active }).await?;
    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        if next_active {
            "preventive_plan.activated"
        } else {
            "preventive_plan.paused"
        },
        "preventive_plan",
        Some(plan.id),
    )
    .await?;

    Ok(Redirect::back())
}

/// Generates a preventive work order for a single plan idempotently (`POST /preventive/{id}/generate`).
pub async fn generate(user: Authenticated<User>, session: Session, plan: PreventivePlan) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if plan.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::PreventiveManage) {
        laravel::abort!(403, "Your role cannot generate preventive work orders.");
    }

    generate_for_plan(plan.id, tenant.organization.id, Some(user.id)).await?;
    Ok(Redirect::back())
}

/// Runs due preventive plans for the active organization (`POST /preventive/run-due`).
pub async fn run_due(user: Authenticated<User>, session: Session) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::PreventiveManage) {
        laravel::abort!(403, "Your role cannot run preventive maintenance generation.");
    }

    let today_str = today_br_date().to_string();
    let due_plans = PreventivePlan::query()
        .filter(
            PreventivePlan::organization_id.eq(tenant.organization.id)
                & PreventivePlan::active.eq(true)
                & PreventivePlan::next_run_on.le(today_str.as_str()),
        )
        .limit(100)
        .get()
        .await?;

    for plan in due_plans {
        generate_for_plan(plan.id, tenant.organization.id, Some(user.id)).await?;
    }

    Ok(Redirect::back())
}

/// Scheduled batch entrypoint invoked daily from `src/console/mod.rs` to generate
/// all due preventive maintenance work orders across every organization.
pub async fn run_all_due_scheduled() -> laravel::Result<usize> {
    let today_str = today_br_date().to_string();
    let due_plans = PreventivePlan::query()
        .filter(PreventivePlan::active.eq(true) & PreventivePlan::next_run_on.le(today_str.as_str()))
        .limit(500)
        .get()
        .await?;

    let mut generated = 0_usize;
    for plan in due_plans {
        if generate_for_plan(plan.id, plan.organization_id, None).await? {
            generated += 1;
        }
    }
    Ok(generated)
}

/// Core idempotent transactional generator for one preventive plan cycle (`INV-011-01`).
/// Returns `Ok(true)` when a new work order was created, or `Ok(false)` on idempotent skip.
pub async fn generate_for_plan(plan_id: i64, org_id: i64, actor_user_id: Option<i64>) -> laravel::Result<bool> {
    db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = PreventivePlan::query()
            .filter(PreventivePlan::id.eq(plan_id) & PreventivePlan::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        if !locked.active {
            return Ok(false);
        }

        let period_key = locked.next_run_on.clone();

        // Idempotency guard backed by DB UNIQUE(preventive_plan_id, preventive_period_key).
        let already = WorkOrder::first_where(
            WorkOrder::preventive_plan_id.eq(plan_id) & WorkOrder::preventive_period_key.eq(period_key.as_str()),
        )
        .await?;
        if already.is_some() {
            return Ok(false);
        }

        let order_number = next_order_number(org_id).await?;
        let wo = create!(WorkOrder {
            organization_id: org_id,
            customer_id: locked.customer_id,
            service_location_id: locked.service_location_id,
            asset_id: locked.asset_id,
            contract_id: locked.contract_id,
            service_template_id: locked.service_template_id,
            preventive_plan_id: Some(plan_id),
            preventive_period_key: Some(period_key.clone()),
            order_number: Some(order_number),
            priority: "normal",
            title: format!("[Preventiva] {}", locked.title),
            status: WorkOrderStatus::Scheduled.as_str(),
            scheduled_for: Some(period_key.clone()),
            timezone: "America/Sao_Paulo",
            assigned_user_id: locked.assigned_user_id,
        })
        .await?;

        if let Some(tpl_id) = locked.service_template_id
            && let Some(tpl) = ServiceTemplate::first_where(
                ServiceTemplate::id.eq(tpl_id) & ServiceTemplate::organization_id.eq(org_id),
            )
            .await?
            && let Ok(items) = parse_template_checklist(&tpl.checklist_json)
        {
            for item in items {
                create!(WorkOrderChecklistItem {
                    organization_id: org_id,
                    work_order_id: wo.id,
                    label: item.label,
                    required: item.required,
                    done: false,
                })
                .await?;
            }
        }

        let next_date = period_key
            .parse::<civil::Date>()
            .unwrap_or_else(|_| today_br_date())
            .plus(i64::from(locked.frequency_days).days())
            .to_string();

        update!(locked {
            last_generated_on: Some(period_key.clone()),
            last_work_order_id: Some(wo.id),
            next_run_on: next_date,
        })
        .await?;

        audit::record(
            actor_user_id,
            Some(org_id),
            "preventive_plan.work_order_generated",
            "preventive_plan",
            Some(plan_id),
        )
        .await?;

        Ok(true)
    })
    .await
}

fn today_br_date() -> civil::Date {
    laravel::now()
        .in_tz("America/Sao_Paulo")
        .map(|z| z.date())
        .unwrap_or_else(|_| laravel::now().date())
}
