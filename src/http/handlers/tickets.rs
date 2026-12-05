//! Service desk tickets and SLA handler (SPEC-007 / R4).
//!
//! Opens customer support incidents with automatic UTC SLA deadlines derived
//! from active service contracts (or priority fallbacks), tracks transitions,
//! and atomically/idempotently escalates tickets into field Work Orders.

use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::{Dates, ToSpan};
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::quotes::{active_tenant, active_write_tenant, tenant_customer};
use crate::http::handlers::work_orders::next_order_number;
use crate::models::{Customer, CustomerAsset, ServiceContract, ServiceTicket, User, WorkOrder};
use crate::support::authorization::Permission;
use crate::support::nexus_domain::{
    ContractStatus, TicketStatus, WorkOrderPriority, WorkOrderStatus, sla_hours_for_priority,
};

#[laravel::input]
#[validate(authenticated)]
/// Payload for opening a new service desk ticket.
pub struct NewTicket {
    #[validate(required)]
    /// Customer id (must belong to the active organization).
    pub customer_id: i64,
    /// Optional linked equipment/asset id.
    pub asset_id: Option<i64>,
    /// Optional linked recurring contract id (drives SLA deadlines when active).
    pub contract_id: Option<i64>,
    #[validate(required, max_length(200))]
    /// Incident summary.
    pub title: String,
    /// Detailed description.
    pub description: Option<String>,
    /// Priority (`low` | `normal` | `high` | `urgent`).
    pub priority: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
/// Payload for transitioning a service desk ticket's status.
pub struct TransitionTicket {
    #[validate(required)]
    /// Target status (`triaged` | `in_progress` | `waiting_customer` | `resolved` | `closed` | `canceled`).
    pub to: String,
}

/// Lists service desk tickets with live SLA health (`GET /tickets`).
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::ServiceDeskRead) {
        laravel::abort!(403, "Your role cannot view service desk tickets.");
    }

    let org_id = tenant.organization.id;
    let tickets = ServiceTicket::query()
        .filter(ServiceTicket::organization_id.eq(org_id))
        .order_by(ServiceTicket::id.desc())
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
        .filter(
            ServiceContract::organization_id.eq(org_id) & ServiceContract::status.eq(ContractStatus::Active.as_str()),
        )
        .order_by(ServiceContract::contract_number.asc())
        .limit(200)
        .get()
        .await?;

    let customer_map: HashMap<i64, &str> = customers.iter().map(|c| (c.id, c.name.as_str())).collect();
    let asset_map: HashMap<i64, String> = assets
        .iter()
        .map(|a| (a.id, format!("{} · {}", a.asset_tag, a.name)))
        .collect();
    let now_ts = laravel::now().timestamp();

    let mut open_count = 0_usize;
    let mut breached_count = 0_usize;

    let rows: Vec<serde_json::Value> = tickets
        .iter()
        .map(|t| {
            let status = TicketStatus::parse(&t.status).unwrap_or(TicketStatus::Open);
            let is_active = !matches!(
                status,
                TicketStatus::Resolved | TicketStatus::Closed | TicketStatus::Canceled
            );
            if is_active {
                open_count += 1;
            }
            let sla_state = if !is_active {
                "met"
            } else if let Some(due) = t.sla_resolution_due_at {
                if now_ts > due {
                    breached_count += 1;
                    "breached"
                } else if due.diff_in_hours(&now_ts).abs() <= 2 {
                    "warning"
                } else {
                    "ok"
                }
            } else {
                "ok"
            };
            let due_local = t
                .sla_resolution_due_at
                .and_then(|ts| ts.in_tz("America/Sao_Paulo").ok().map(|z| z.format("%d/%m %H:%M")));

            json!({
                "id": t.id,
                "ticket_number": t.ticket_number,
                "title": t.title,
                "description": t.description,
                "priority": t.priority,
                "status": t.status,
                "customer_id": t.customer_id,
                "customer_name": customer_map.get(&t.customer_id).copied().unwrap_or("Cliente"),
                "asset_label": t.asset_id.and_then(|aid| asset_map.get(&aid).cloned()),
                "contract_id": t.contract_id,
                "work_order_id": t.work_order_id,
                "sla_state": sla_state,
                "sla_resolution_due": due_local,
            })
        })
        .collect();

    Ok(inertia::render(
        "ServiceDesk/Tickets",
        props! {
            tickets => rows,
            customers,
            assets,
            contracts,
            open_count,
            breached_count,
            can_manage => tenant.can_permission(Permission::ServiceDeskManage),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Opens a new service desk ticket with server-computed UTC SLA deadlines (`POST /tickets`).
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewTicket>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::ServiceDeskManage) {
        laravel::abort!(403, "Your role cannot open service desk tickets.");
    }

    let customer = tenant_customer(&tenant, input.customer_id).await?;
    let org_id = tenant.organization.id;

    let priority = match input.priority.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => match WorkOrderPriority::parse(raw) {
            Some(p) => p,
            None => laravel::abort!(422, "Invalid ticket priority."),
        },
        None => WorkOrderPriority::Normal,
    };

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

    let (contract_id, resp_hours, res_hours) = if let Some(cid) = input.contract_id {
        let Some(contract) = ServiceContract::first_where(
            ServiceContract::id.eq(cid)
                & ServiceContract::organization_id.eq(org_id)
                & ServiceContract::customer_id.eq(customer.id),
        )
        .await?
        else {
            laravel::abort!(422, "Selected contract does not belong to this customer.");
        };
        (
            Some(contract.id),
            contract.sla_response_hours,
            contract.sla_resolution_hours,
        )
    } else {
        let (r1, r2) = sla_hours_for_priority(priority);
        (None, r1, r2)
    };

    let now = laravel::now();
    let sla_response_due_at = now.plus(i64::from(resp_hours).hours()).timestamp();
    let sla_resolution_due_at = now.plus(i64::from(res_hours).hours()).timestamp();

    let title = input.title.trim().to_string();
    let description = input
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let user_id = user.id;

    db::transaction_with_attempts(3, async |_| {
        let count = ServiceTicket::query()
            .filter(ServiceTicket::organization_id.eq(org_id))
            .count()
            .await?;
        let ticket_number = format!("CHM-{:04}", count + 1);

        let created = create!(ServiceTicket {
            organization_id: org_id,
            customer_id: customer.id,
            service_location_id: service_location_id,
            asset_id: asset_id,
            contract_id: contract_id,
            opened_by_user_id: Some(user_id),
            ticket_number: ticket_number,
            title: title.clone(),
            description: description.clone(),
            priority: priority.as_str(),
            status: TicketStatus::Open.as_str(),
            sla_response_due_at: Some(sla_response_due_at),
            sla_resolution_due_at: Some(sla_resolution_due_at),
        })
        .await?;

        audit::record(
            Some(user_id),
            Some(org_id),
            "ticket.created",
            "service_ticket",
            Some(created.id),
        )
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::back())
}

/// Transitions a service desk ticket (`POST /tickets/{id}/transition`).
pub async fn transition(
    user: Authenticated<User>,
    session: Session,
    ticket: ServiceTicket,
    Valid(input): Valid<TransitionTicket>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if ticket.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::ServiceDeskManage) {
        laravel::abort!(403, "Your role cannot transition service desk tickets.");
    }

    let Some(next) = TicketStatus::parse(&input.to) else {
        laravel::abort!(422, "Invalid ticket status.");
    };

    let org_id = tenant.organization.id;
    let ticket_id = ticket.id;
    let user_id = user.id;
    let now_ts = laravel::now().timestamp();

    db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = ServiceTicket::query()
            .filter(ServiceTicket::id.eq(ticket_id) & ServiceTicket::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        let current = TicketStatus::parse(&locked.status).unwrap_or(TicketStatus::Open);
        if !current.can_transition_to(next) {
            laravel::abort!(422, "Invalid ticket status transition.");
        }

        let first_responded_at = locked.first_responded_at.or(Some(now_ts));
        let resolved_at = if next == TicketStatus::Resolved {
            Some(now_ts)
        } else {
            locked.resolved_at
        };
        let next_version = locked.version + 1;

        update!(locked {
            status: next.as_str(),
            first_responded_at: first_responded_at,
            resolved_at: resolved_at,
            version: next_version,
        })
        .await?;

        audit::record(
            Some(user_id),
            Some(org_id),
            &format!("ticket.{}", next.as_str()),
            "service_ticket",
            Some(ticket_id),
        )
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::back())
}

/// Atomically and idempotently escalates a ticket into a field Work Order (`POST /tickets/{id}/escalate`).
pub async fn escalate(user: Authenticated<User>, session: Session, ticket: ServiceTicket) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if ticket.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::ServiceDeskManage) || !tenant.can_permission(Permission::FieldOrdersCreate) {
        laravel::abort!(403, "Your role cannot escalate tickets into work orders.");
    }

    let org_id = tenant.organization.id;
    let ticket_id = ticket.id;
    let user_id = user.id;
    let now_ts = laravel::now().timestamp();

    db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = ServiceTicket::query()
            .filter(ServiceTicket::id.eq(ticket_id) & ServiceTicket::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        // Idempotent replay: already escalated to a work order.
        if locked.work_order_id.is_some() {
            return Ok(());
        }

        let current = TicketStatus::parse(&locked.status).unwrap_or(TicketStatus::Open);
        if current.is_terminal() {
            laravel::abort!(422, "Cannot escalate a closed or canceled ticket.");
        }

        let order_number = next_order_number(org_id).await?;
        let wo = create!(WorkOrder {
            organization_id: org_id,
            customer_id: locked.customer_id,
            service_location_id: locked.service_location_id,
            asset_id: locked.asset_id,
            contract_id: locked.contract_id,
            order_number: Some(order_number),
            priority: locked.priority.clone(),
            title: format!("[{}] {}", locked.ticket_number, locked.title),
            status: WorkOrderStatus::Scheduled.as_str(),
            timezone: "America/Sao_Paulo",
        })
        .await?;

        let first_responded_at = locked.first_responded_at.or(Some(now_ts));
        let next_version = locked.version + 1;
        update!(locked {
            work_order_id: Some(wo.id),
            status: TicketStatus::InProgress.as_str(),
            first_responded_at: first_responded_at,
            version: next_version,
        })
        .await?;

        audit::record(
            Some(user_id),
            Some(org_id),
            "ticket.escalated_to_work_order",
            "service_ticket",
            Some(ticket_id),
        )
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::back())
}
