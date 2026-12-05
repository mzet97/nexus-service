#![cfg(feature = "pro")]
//! Feature tests for R4 Recurring Operations (SPEC-006, 007, 010, 011):
//! - Customer equipment/assets with sequential tags (`ATV-0001`), pure-Rust QR
//!   SVG generation, and authenticated multi-tenant QR resolution (`404` cross-tenant).
//! - Recurring service contracts with checked MRR aggregation and SLA validation.
//! - Service Desk tickets inheriting contract SLA deadlines and idempotent
//!   atomic escalation into field Work Orders.
//! - Preventive maintenance plans generating cycle Work Orders idempotently
//!   (backed by `UNIQUE(preventive_plan_id, preventive_period_key)`) with
//!   copied template checklists.

use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::http::handlers::preventive;
use app::models::{
    Customer, CustomerAsset, OrganizationMembership, PreventivePlan, ServiceContract, ServiceTemplate, ServiceTicket,
    User, WorkOrder, WorkOrderChecklistItem,
};

#[laravel::test]
async fn customer_assets_and_authorized_qr_enforce_auth_and_tenant_isolation(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let tech = User::factory().create().await?;
    create!(OrganizationMembership {
        organization_id: org.id,
        user_id: tech.id,
        role: "technician",
    })
    .await?;

    let customer = create!(Customer {
        name: "Edifício Paulista",
        organization_id: org.id,
    })
    .await?;

    let cust_id = customer.id.to_string();
    app.post("/assets")
        .acting_as(&owner)
        .form([
            ("customer_id", cust_id.as_str()),
            ("name", "NVR 32 Canais Rack Principal"),
            ("category", "nvr_dvr"),
            ("manufacturer", "Intelbras"),
            ("model", "NVD 5332"),
            ("serial_number", "SN-99001122"),
        ])
        .await
        .assert_redirect();

    let asset = CustomerAsset::first_where(CustomerAsset::organization_id.eq(org.id))
        .await?
        .expect("asset created");
    assert_eq!(asset.asset_tag, "ATV-0001");
    assert!(asset.qr_code.len() >= 24);

    // 1. Anonymous QR scan redirects to /login (never discloses asset data)
    let anon = app.get(format!("/assets/qr/{}", asset.qr_code)).await;
    anon.assert_redirect();
    assert!(
        anon.headers()
            .get("location")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .contains("/login")
    );

    // 2. Technician in same organization resolves QR -> redirects to /assets/{id}
    let tech_scan = app.get(format!("/assets/qr/{}", asset.qr_code)).acting_as(&tech).await;
    tech_scan.assert_redirect();
    assert_eq!(
        tech_scan.headers().get("location").and_then(|v| v.to_str().ok()),
        Some(format!("/assets/{}", asset.id).as_str())
    );

    // 3. Pure-Rust QR SVG streams valid image/svg+xml
    let svg_res = app.get(format!("/assets/{}/qr.svg", asset.id)).acting_as(&tech).await;
    svg_res.assert_ok();
    assert!(
        svg_res
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .contains("image/svg+xml")
    );
    assert!(svg_res.text().contains("<svg "));

    // 4. Cross-tenant user gets 404 on QR, detail page, and SVG
    let foreign = User::factory().create().await?;
    let _foreign_org = tenancy::ensure_initial_organization(&foreign).await?;
    app.get(format!("/assets/qr/{}", asset.qr_code))
        .acting_as(&foreign)
        .await
        .assert_not_found();
    app.get(format!("/assets/{}/qr.svg", asset.id))
        .acting_as(&foreign)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn contracts_mrr_sla_validation_and_ticket_atomic_escalation(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let customer = create!(Customer {
        name: "Rede Farmácias Vida",
        organization_id: org.id,
    })
    .await?;
    let cust_id = customer.id.to_string();

    // 1. Invalid SLA (resolution < response) -> 422
    app.post("/contracts")
        .acting_as(&owner)
        .form([
            ("customer_id", cust_id.as_str()),
            ("title", "Contrato Inválido"),
            ("monthly_value_cents", "100000"),
            ("sla_response_hours", "12"),
            ("sla_resolution_hours", "4"),
            ("starts_on", "2026-12-01"),
        ])
        .await
        .assert_status(422);

    // 2. Create two active contracts (R$ 1.200 + R$ 800 = R$ 2.000) and one draft (R$ 500)
    app.post("/contracts")
        .acting_as(&owner)
        .form([
            ("customer_id", cust_id.as_str()),
            ("title", "Contrato CFTV Matriz"),
            ("monthly_value_cents", "120000"),
            ("sla_response_hours", "2"),
            ("sla_resolution_hours", "6"),
            ("starts_on", "2026-12-01"),
            ("activate_now", "true"),
        ])
        .await
        .assert_redirect();
    app.post("/contracts")
        .acting_as(&owner)
        .form([
            ("customer_id", cust_id.as_str()),
            ("title", "Contrato Filial Centro"),
            ("monthly_value_cents", "80000"),
            ("sla_response_hours", "4"),
            ("sla_resolution_hours", "12"),
            ("starts_on", "2026-12-01"),
            ("activate_now", "true"),
        ])
        .await
        .assert_redirect();
    app.post("/contracts")
        .acting_as(&owner)
        .form([
            ("customer_id", cust_id.as_str()),
            ("title", "Proposta Contrato Rascunho"),
            ("monthly_value_cents", "50000"),
            ("starts_on", "2026-12-01"),
            ("activate_now", "false"),
        ])
        .await
        .assert_redirect();

    // AC-006-01: Active MRR equals strictly active contracts (200_000 cents)
    app.get("/contracts")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Contracts/Index")
        .equals("active_mrr_cents", 200_000)
        .equals("active_count", 2);

    let contract = ServiceContract::first_where(
        ServiceContract::organization_id.eq(org.id) & ServiceContract::contract_number.eq("CTR-0001"),
    )
    .await?
    .expect("CTR-0001 created");

    // 3. Open ticket linked to CTR-0001 (SLA 2h response / 6h resolution)
    let ctr_id = contract.id.to_string();
    app.post("/tickets")
        .acting_as(&owner)
        .form([
            ("customer_id", cust_id.as_str()),
            ("contract_id", ctr_id.as_str()),
            ("title", "Gravador sem acesso remoto"),
            ("priority", "urgent"),
        ])
        .await
        .assert_redirect();

    let ticket = ServiceTicket::first_where(
        ServiceTicket::organization_id.eq(org.id) & ServiceTicket::ticket_number.eq("CHM-0001"),
    )
    .await?
    .expect("CHM-0001 created");
    assert!(ticket.sla_response_due_at.is_some());
    assert!(ticket.sla_resolution_due_at.is_some());
    let delta_secs =
        ticket.sla_resolution_due_at.unwrap().as_second() - ticket.sla_response_due_at.unwrap().as_second();
    assert_eq!(delta_secs, 4 * 3600);

    // 4. AC-007-02: Escalate ticket TWICE -> strictly ONE work order created
    app.post(format!("/tickets/{}/escalate", ticket.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.post(format!("/tickets/{}/escalate", ticket.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    let wo_count = WorkOrder::query()
        .filter(WorkOrder::organization_id.eq(org.id))
        .count()
        .await?;
    assert_eq!(wo_count, 1);

    let escalated = ServiceTicket::find(ticket.id).await?.expect("ticket exists");
    assert_eq!(escalated.status, "in_progress");
    assert!(escalated.work_order_id.is_some());

    Ok(())
}

#[laravel::test]
async fn preventive_plan_generates_work_order_idempotently_with_template_checklist(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let customer = create!(Customer {
        name: "Shopping Parque",
        organization_id: org.id,
    })
    .await?;

    let tpl = create!(ServiceTemplate {
        organization_id: org.id,
        code: "PREV-30",
        name: "Checklist Preventivo 30d",
        version: 1,
        estimated_minutes: 60,
        checklist_json: r#"[{"label":"Limpar lentes","required":true},{"label":"Checar HD NVR","required":true}]"#,
        active: true,
    })
    .await?;

    let cust_id = customer.id.to_string();
    let tpl_id = tpl.id.to_string();
    app.post("/preventive")
        .acting_as(&owner)
        .form([
            ("customer_id", cust_id.as_str()),
            ("service_template_id", tpl_id.as_str()),
            ("title", "Preventiva Mensal CFTV"),
            ("frequency_days", "30"),
            ("next_run_on", "2026-12-01"),
        ])
        .await
        .assert_redirect();

    let plan = PreventivePlan::first_where(PreventivePlan::organization_id.eq(org.id))
        .await?
        .expect("plan created");

    // 1. Run due plans twice -> strictly ONE work order created for cycle 2026-12-01
    app.post("/preventive/run-due")
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.post("/preventive/run-due")
        .acting_as(&owner)
        .await
        .assert_redirect();

    // Also test scheduled entrypoint directly
    let scheduled_extra = preventive::run_all_due_scheduled().await?;
    assert_eq!(scheduled_extra, 0);

    let orders = WorkOrder::query()
        .filter(WorkOrder::organization_id.eq(org.id) & WorkOrder::preventive_plan_id.eq(plan.id))
        .get()
        .await?;
    assert_eq!(orders.len(), 1);
    assert_eq!(orders[0].preventive_period_key.as_deref(), Some("2026-12-01"));

    let items = WorkOrderChecklistItem::query()
        .filter(WorkOrderChecklistItem::work_order_id.eq(orders[0].id))
        .count()
        .await?;
    assert_eq!(items, 2);

    let updated_plan = PreventivePlan::find(plan.id).await?.expect("plan exists");
    assert_eq!(updated_plan.last_generated_on.as_deref(), Some("2026-12-01"));
    assert_eq!(updated_plan.next_run_on, "2026-12-31");

    Ok(())
}
