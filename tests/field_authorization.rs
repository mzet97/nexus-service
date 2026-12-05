#![cfg(feature = "pro")]
//! Authorization regression tests for technicians, RBAC roles, and completed
//! work orders (SPEC-032, FIND-002, FIND-003, AC-FIELD-001, AC-FIELD-003).

use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::models::{Customer, OrganizationMembership, User, WorkOrder, WorkOrderChecklistItem};

#[laravel::test]
async fn technician_sees_and_operates_only_assigned_work_orders(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let customer = create!(Customer {
        name: "Condomínio Horizonte",
        organization_id: org.id,
    })
    .await?;

    let tech_a = User::factory().create().await?;
    let tech_b = User::factory().create().await?;
    let billing_user = User::factory().create().await?;

    for (u, role) in [
        (&tech_a, "technician"),
        (&tech_b, "technician"),
        (&billing_user, "billing"),
    ] {
        create!(OrganizationMembership {
            organization_id: org.id,
            user_id: u.id,
            role: role,
        })
        .await?;
    }

    let order_a = create!(WorkOrder {
        organization_id: org.id,
        customer_id: customer.id,
        title: "OS Técnico A",
        status: "in_progress",
        assigned_user_id: Some(tech_a.id),
    })
    .await?;
    let item_a = create!(WorkOrderChecklistItem {
        organization_id: org.id,
        work_order_id: order_a.id,
        label: "Item obrigatório A",
        required: true,
        done: false,
    })
    .await?;

    let order_b = create!(WorkOrder {
        organization_id: org.id,
        customer_id: customer.id,
        title: "OS Técnico B",
        status: "in_progress",
        assigned_user_id: Some(tech_b.id),
    })
    .await?;
    let item_b = create!(WorkOrderChecklistItem {
        organization_id: org.id,
        work_order_id: order_b.id,
        label: "Item obrigatório B",
        required: true,
        done: false,
    })
    .await?;

    // Another tenant's work order must answer 404 (never 403).
    let foreign_owner = User::factory().create().await?;
    let foreign_org = tenancy::ensure_initial_organization(&foreign_owner).await?;
    let foreign_customer = create!(Customer {
        name: "Foreign Customer",
        organization_id: foreign_org.id,
    })
    .await?;
    let foreign_order = create!(WorkOrder {
        organization_id: foreign_org.id,
        customer_id: foreign_customer.id,
        title: "OS Outro Tenant",
        status: "in_progress",
        assigned_user_id: Some(foreign_owner.id),
    })
    .await?;

    // AC-FIELD-001: Technician A on /field sees ONLY order_a.
    app.get("/field")
        .acting_as(&tech_a)
        .await
        .assert_inertia()
        .component("Field/Index")
        .has_count("orders", 1)
        .equals("orders.0.id", order_a.id);

    // Technician A cannot read report, transition, or update checklist of Technician B's order.
    app.get(format!("/work-orders/{}/report", order_b.id))
        .acting_as(&tech_a)
        .await
        .assert_status(403);
    app.post(format!("/work-orders/{}/transition", order_b.id))
        .acting_as(&tech_a)
        .form([("to", "paused")])
        .await
        .assert_status(403);
    app.post(format!("/checklist/{}/toggle", item_b.id))
        .acting_as(&tech_a)
        .form([("completed", "true")])
        .await
        .assert_status(403);

    // Cross-tenant order answers 404.
    app.get(format!("/work-orders/{}/report", foreign_order.id))
        .acting_as(&tech_a)
        .await
        .assert_not_found();

    // Billing role has no access to field views or work orders.
    app.get("/field").acting_as(&billing_user).await.assert_status(403);
    app.get("/work-orders")
        .acting_as(&billing_user)
        .await
        .assert_status(403);
    app.get(format!("/work-orders/{}/report", order_a.id))
        .acting_as(&billing_user)
        .await
        .assert_status(403);

    // Technician A finishes checklist and completes their own order with a report.
    app.post(format!("/checklist/{}/toggle", item_a.id))
        .acting_as(&tech_a)
        .form([("completed", "true"), ("operation_id", "op-finish-a")])
        .await
        .assert_redirect();
    app.post(format!("/work-orders/{}/transition", order_a.id))
        .acting_as(&tech_a)
        .form([("to", "completed"), ("report", "Instalação concluída sem pendências.")])
        .await
        .assert_redirect();

    // AC-FIELD-003: Completed order locks checklist edits and blocks non-privileged reopen.
    app.post(format!("/checklist/{}/toggle", item_a.id))
        .acting_as(&tech_a)
        .form([("completed", "false")])
        .await
        .assert_status(422);
    app.post(format!("/work-orders/{}/transition", order_a.id))
        .acting_as(&tech_a)
        .form([("to", "in_progress")])
        .await
        .assert_status(403);

    // Owner (FieldOrdersReopen) can reopen and existing report is preserved when omitted (`FIND-020`).
    app.post(format!("/work-orders/{}/transition", order_a.id))
        .acting_as(&owner)
        .form([("to", "in_progress")])
        .await
        .assert_redirect();
    let reopened = WorkOrder::find(order_a.id).await?.expect("reopened order");
    assert_eq!(reopened.status, "in_progress");
    assert_eq!(reopened.report.as_deref(), Some("Instalação concluída sem pendências."));

    Ok(())
}
