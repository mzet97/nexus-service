//! Recurring service contracts handler (SPEC-006 / R4).
//!
//! Manages customer SLA/maintenance contracts with sequential numbering
//! (`CTR-0001`), checked integer-cent MRR aggregation, and validated status
//! transitions.

use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::quotes::{active_tenant, active_write_tenant, tenant_customer};
use crate::models::{Customer, ServiceContract, User};
use crate::support::authorization::Permission;
use crate::support::nexus_domain::ContractStatus;

#[laravel::input]
#[validate(authenticated)]
/// Payload for creating a recurring service contract.
pub struct NewContract {
    #[validate(required)]
    /// Customer id (must belong to the active tenant).
    pub customer_id: i64,
    #[validate(required, max_length(160))]
    /// Contract display title.
    pub title: String,
    /// Billing cycle (`monthly` | `quarterly` | `semiannual` | `annual`).
    pub billing_cycle: Option<String>,
    /// Recurring monthly value in integer minor units (>= 0).
    pub monthly_value_cents: Option<i64>,
    /// First-response SLA target in hours (>= 1, defaults to 4).
    pub sla_response_hours: Option<i32>,
    /// Resolution SLA target in hours (>= sla_response_hours, defaults to 24).
    pub sla_resolution_hours: Option<i32>,
    /// Included preventive/support visits per month (>= 0, defaults to 1).
    pub included_visits_per_month: Option<i32>,
    #[validate(required)]
    /// Start date (`YYYY-MM-DD`).
    pub starts_on: String,
    /// Optional end date (`YYYY-MM-DD`).
    pub ends_on: Option<String>,
    /// Whether the contract starts active immediately (`true`) or as draft (`false`).
    pub activate_now: Option<bool>,
    /// Optional notes.
    pub notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
/// Payload for transitioning a contract's lifecycle status.
pub struct TransitionContract {
    #[validate(required)]
    /// Target status (`active` | `paused` | `expired` | `canceled`).
    pub to: String,
}

/// Lists recurring contracts and checked active MRR (`GET /contracts`).
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::ContractsRead) {
        laravel::abort!(403, "Your role cannot view service contracts.");
    }

    let org_id = tenant.organization.id;
    let contracts = ServiceContract::query()
        .filter(ServiceContract::organization_id.eq(org_id))
        .order_by(ServiceContract::id.desc())
        .limit(200)
        .get()
        .await?;
    let customers = Customer::query()
        .filter(Customer::organization_id.eq(org_id))
        .order_by(Customer::name.asc())
        .limit(200)
        .get()
        .await?;

    let customer_map: HashMap<i64, &str> = customers.iter().map(|c| (c.id, c.name.as_str())).collect();

    let mut active_mrr_cents = 0_i64;
    let mut active_count = 0_usize;
    for c in &contracts {
        if c.status == ContractStatus::Active.as_str() {
            active_count += 1;
            active_mrr_cents = active_mrr_cents.checked_add(c.monthly_value_cents).unwrap_or(i64::MAX);
        }
    }

    let rows: Vec<serde_json::Value> = contracts
        .iter()
        .map(|c| {
            json!({
                "id": c.id,
                "contract_number": c.contract_number,
                "title": c.title,
                "status": c.status,
                "billing_cycle": c.billing_cycle,
                "monthly_value_cents": c.monthly_value_cents,
                "currency": c.currency,
                "sla_response_hours": c.sla_response_hours,
                "sla_resolution_hours": c.sla_resolution_hours,
                "included_visits_per_month": c.included_visits_per_month,
                "starts_on": c.starts_on,
                "ends_on": c.ends_on,
                "auto_renew": c.auto_renew,
                "notes": c.notes,
                "customer_id": c.customer_id,
                "customer_name": customer_map.get(&c.customer_id).copied().unwrap_or("Cliente"),
            })
        })
        .collect();

    Ok(inertia::render(
        "Contracts/Index",
        props! {
            contracts => rows,
            customers,
            active_mrr_cents,
            active_count,
            can_manage => tenant.can_permission(Permission::ContractsManage),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Creates a new recurring contract (`POST /contracts`).
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewContract>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::ContractsManage) {
        laravel::abort!(403, "Your role cannot create service contracts.");
    }

    let customer = tenant_customer(&tenant, input.customer_id).await?;
    let monthly_value_cents = input.monthly_value_cents.unwrap_or(0);
    if monthly_value_cents < 0 {
        laravel::abort!(422, "Monthly contract value cannot be negative.");
    }
    let sla_response_hours = input.sla_response_hours.unwrap_or(4);
    let sla_resolution_hours = input.sla_resolution_hours.unwrap_or(24);
    if sla_response_hours < 1 || sla_resolution_hours < sla_response_hours {
        laravel::abort!(422, "SLA resolution hours must be >= SLA response hours (>= 1).");
    }
    let included_visits = input.included_visits_per_month.unwrap_or(1);
    if included_visits < 0 {
        laravel::abort!(422, "Included monthly visits cannot be negative.");
    }

    let billing_cycle = match input.billing_cycle.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(c) if matches!(c, "monthly" | "quarterly" | "semiannual" | "annual") => c.to_string(),
        None => "monthly".to_string(),
        Some(_) => laravel::abort!(422, "Invalid billing cycle."),
    };

    let initial_status = if input.activate_now.unwrap_or(true) {
        ContractStatus::Active.as_str()
    } else {
        ContractStatus::Draft.as_str()
    };

    let org_id = tenant.organization.id;
    let user_id = user.id;
    let title = input.title.trim().to_string();
    let starts_on = input.starts_on.trim().to_string();
    let ends_on = input
        .ends_on
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let notes = input
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    db::transaction_with_attempts(3, async |_| {
        let count = ServiceContract::query()
            .filter(ServiceContract::organization_id.eq(org_id))
            .count()
            .await?;
        let contract_number = format!("CTR-{:04}", count + 1);

        let created = create!(ServiceContract {
            organization_id: org_id,
            customer_id: customer.id,
            contract_number: contract_number,
            title: title.clone(),
            status: initial_status,
            billing_cycle: billing_cycle.clone(),
            monthly_value_cents: monthly_value_cents,
            currency: "BRL",
            sla_response_hours: sla_response_hours,
            sla_resolution_hours: sla_resolution_hours,
            included_visits_per_month: included_visits,
            starts_on: starts_on.clone(),
            ends_on: ends_on.clone(),
            auto_renew: true,
            notes: notes.clone(),
        })
        .await?;

        audit::record(
            Some(user_id),
            Some(org_id),
            "contract.created",
            "service_contract",
            Some(created.id),
        )
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::back())
}

/// Transitions a recurring contract through its typed lifecycle (`POST /contracts/{id}/status`).
pub async fn transition(
    user: Authenticated<User>,
    session: Session,
    mut contract: ServiceContract,
    Valid(input): Valid<TransitionContract>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if contract.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::ContractsManage) {
        laravel::abort!(403, "Your role cannot transition service contracts.");
    }

    let Some(next) = ContractStatus::parse(&input.to) else {
        laravel::abort!(422, "Invalid contract status.");
    };
    let current = ContractStatus::parse(&contract.status).unwrap_or(ContractStatus::Draft);
    if !current.can_transition_to(next) {
        laravel::abort!(422, "Invalid contract lifecycle transition.");
    }

    update!(contract { status: next.as_str() }).await?;
    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        &format!("contract.{}", next.as_str()),
        "service_contract",
        Some(contract.id),
    )
    .await?;

    Ok(Redirect::back())
}
