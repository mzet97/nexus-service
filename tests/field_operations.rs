#![cfg(feature = "pro")]
//! Feature tests for R3 Field Operations (SPEC-008, SPEC-009, SPEC-017):
//! - Scheduling & dispatch with UTC+IANA overlap conflict detection (`409`),
//!   adjacent slot allowance, and audited conflict override (`FIND-014`).
//! - Versioned service templates (`v1 -> v2`) preserving existing OS checklists.
//! - Private work-order evidences (`laravel::storage`), MIME/path-traversal
//!   validation, technician object-level auth (`403`), and cross-tenant `404`.
//! - Real PWA `manifest.webmanifest`, safe static-only `sw.js`, and PNG icons (`FIND-008`).

use base64::Engine;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::models::{
    AuditLog, Customer, OrganizationMembership, ServiceTemplate, User, WorkOrder, WorkOrderChecklistItem,
    WorkOrderEvidence,
};

const TINY_PNG: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, b'I', b'H', b'D', b'R', 0x00, 0x00, 0x00,
    0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0a, b'I',
    b'D', b'A', b'T', 0x78, 0x9c, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0d, 0x0a, 0x2d, 0xb4, 0x00, 0x00,
    0x00, 0x00, b'I', b'E', b'N', b'D', 0xae, 0x42, 0x60, 0x82,
];

#[laravel::test]
async fn scheduling_detects_overlap_allows_adjacent_and_audits_override(app: Application) -> laravel::Result<()> {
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
        name: "Condomínio Solar",
        organization_id: org.id,
    })
    .await?;

    let os1 = create!(WorkOrder {
        organization_id: org.id,
        customer_id: customer.id,
        order_number: Some("OS-0001".to_string()),
        title: "Instalação Câmeras Bloco A",
        status: "scheduled",
    })
    .await?;
    let os2 = create!(WorkOrder {
        organization_id: org.id,
        customer_id: customer.id,
        order_number: Some("OS-0002".to_string()),
        title: "Manutenção NVR Bloco B",
        status: "scheduled",
    })
    .await?;
    let os3 = create!(WorkOrder {
        organization_id: org.id,
        customer_id: customer.id,
        order_number: Some("OS-0003".to_string()),
        title: "Emergência Portaria VIP",
        status: "scheduled",
    })
    .await?;

    let tech_id = tech.id.to_string();

    // 1. Invalid window (end <= start) -> 422
    app.post(format!("/scheduling/work-orders/{}/dispatch", os1.id))
        .acting_as(&owner)
        .form([
            ("assigned_user_id", tech_id.as_str()),
            ("scheduled_start_at", "2026-12-10T11:00:00Z"),
            ("scheduled_end_at", "2026-12-10T10:00:00Z"),
            ("timezone", "America/Sao_Paulo"),
        ])
        .await
        .assert_status(422);

    // 2. Invalid IANA timezone -> 422
    app.post(format!("/scheduling/work-orders/{}/dispatch", os1.id))
        .acting_as(&owner)
        .form([
            ("assigned_user_id", tech_id.as_str()),
            ("scheduled_start_at", "2026-12-10T09:00:00Z"),
            ("scheduled_end_at", "2026-12-10T11:00:00Z"),
            ("timezone", "Mars/Olympus"),
        ])
        .await
        .assert_status(422);

    // 3. Technician cannot dispatch -> 403
    app.post(format!("/scheduling/work-orders/{}/dispatch", os1.id))
        .acting_as(&tech)
        .form([
            ("assigned_user_id", tech_id.as_str()),
            ("scheduled_start_at", "2026-12-10T09:00:00Z"),
            ("scheduled_end_at", "2026-12-10T11:00:00Z"),
            ("timezone", "America/Sao_Paulo"),
        ])
        .await
        .assert_status(403);

    // 4. Valid dispatch for OS 1: 09:00Z – 11:00Z
    app.post(format!("/scheduling/work-orders/{}/dispatch", os1.id))
        .acting_as(&owner)
        .form([
            ("assigned_user_id", tech_id.as_str()),
            ("scheduled_start_at", "2026-12-10T09:00:00Z"),
            ("scheduled_end_at", "2026-12-10T11:00:00Z"),
            ("timezone", "America/Sao_Paulo"),
            ("priority", "high"),
        ])
        .await
        .assert_redirect();

    let reloaded1 = WorkOrder::find(os1.id).await?.expect("os1 exists");
    assert_eq!(reloaded1.status, "assigned");
    assert_eq!(reloaded1.priority, "high");
    assert_eq!(reloaded1.assigned_user_id, Some(tech.id));
    assert!(reloaded1.scheduled_start_at.is_some());

    // 5. AC-009-01: Overlapping dispatch (10:00Z – 12:00Z) without override -> 409 Conflict
    app.post(format!("/scheduling/work-orders/{}/dispatch", os2.id))
        .acting_as(&owner)
        .form([
            ("assigned_user_id", tech_id.as_str()),
            ("scheduled_start_at", "2026-12-10T10:00:00Z"),
            ("scheduled_end_at", "2026-12-10T12:00:00Z"),
            ("timezone", "America/Sao_Paulo"),
        ])
        .await
        .assert_status(409);

    // 6. Override without reason -> 422
    app.post(format!("/scheduling/work-orders/{}/dispatch", os2.id))
        .acting_as(&owner)
        .form([
            ("assigned_user_id", tech_id.as_str()),
            ("scheduled_start_at", "2026-12-10T10:00:00Z"),
            ("scheduled_end_at", "2026-12-10T12:00:00Z"),
            ("timezone", "America/Sao_Paulo"),
            ("force_override", "true"),
            ("override_reason", ""),
        ])
        .await
        .assert_status(422);

    // 7. AC-009-02: Adjacent slot (11:00Z – 13:00Z) succeeds without conflict
    app.post(format!("/scheduling/work-orders/{}/dispatch", os2.id))
        .acting_as(&owner)
        .form([
            ("assigned_user_id", tech_id.as_str()),
            ("scheduled_start_at", "2026-12-10T11:00:00Z"),
            ("scheduled_end_at", "2026-12-10T13:00:00Z"),
            ("timezone", "America/Sao_Paulo"),
        ])
        .await
        .assert_redirect();

    // 8. AC-009-03: Audited conflict override succeeds, persists reason, writes AuditLog
    app.post(format!("/scheduling/work-orders/{}/dispatch", os3.id))
        .acting_as(&owner)
        .form([
            ("assigned_user_id", tech_id.as_str()),
            ("scheduled_start_at", "2026-12-10T09:30:00Z"),
            ("scheduled_end_at", "2026-12-10T10:30:00Z"),
            ("timezone", "America/Sao_Paulo"),
            ("priority", "urgent"),
            ("force_override", "true"),
            ("override_reason", "Emergência contratual cliente VIP"),
        ])
        .await
        .assert_redirect();

    let reloaded3 = WorkOrder::find(os3.id).await?.expect("os3 exists");
    assert_eq!(
        reloaded3.conflict_override_reason.as_deref(),
        Some("Emergência contratual cliente VIP")
    );
    let override_audit = AuditLog::query()
        .filter(
            AuditLog::organization_id.eq(org.id) & AuditLog::action.eq("work_order.dispatched_with_conflict_override"),
        )
        .count()
        .await?;
    assert_eq!(override_audit, 1);

    // 9. Cross-tenant dispatch returns 404
    let other_user = User::factory().create().await?;
    let _other_org = tenancy::ensure_initial_organization(&other_user).await?;
    app.post(format!("/scheduling/work-orders/{}/dispatch", os1.id))
        .acting_as(&other_user)
        .form([
            ("assigned_user_id", other_user.id.to_string().as_str()),
            ("scheduled_start_at", "2026-12-10T14:00:00Z"),
            ("scheduled_end_at", "2026-12-10T15:00:00Z"),
        ])
        .await
        .assert_not_found();

    // 10. Scheduling board Inertia page returns 3 scheduled orders in window
    app.get("/scheduling?date=2026-12-10&view=week")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("FieldService/Scheduling")
        .has_count("scheduled", 3)
        .has_count("unassigned", 0);

    Ok(())
}

#[laravel::test]
async fn service_template_versioning_preserves_existing_work_order_checklists(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let customer = create!(Customer {
        name: "Indústria Alfa",
        organization_id: org.id,
    })
    .await?;

    // 1. Publish v1 with 2 checklist items
    app.post("/service-templates")
        .acting_as(&owner)
        .form([
            ("code", "CFTV-PREV"),
            ("name", "Preventiva CFTV"),
            ("estimated_minutes", "90"),
            ("checklist_lines", "Limpar lentes\n? Testar backup em nuvem"),
        ])
        .await
        .assert_redirect();

    let v1 = ServiceTemplate::first_where(
        ServiceTemplate::organization_id.eq(org.id)
            & ServiceTemplate::code.eq("CFTV-PREV")
            & ServiceTemplate::version.eq(1),
    )
    .await?
    .expect("v1 template created");
    assert!(v1.active);

    // 2. Create OS #1 from v1 -> 2 items, OS-0001
    let cust_id = customer.id.to_string();
    let v1_id = v1.id.to_string();
    app.post("/work-orders")
        .acting_as(&owner)
        .form([
            ("customer_id", cust_id.as_str()),
            ("title", "OS Preventiva v1"),
            ("service_template_id", v1_id.as_str()),
            ("priority", "high"),
        ])
        .await
        .assert_redirect();

    let os1 = WorkOrder::first_where(WorkOrder::organization_id.eq(org.id) & WorkOrder::title.eq("OS Preventiva v1"))
        .await?
        .expect("os1 created");
    assert_eq!(os1.order_number.as_deref(), Some("OS-0001"));
    let os1_items_before = WorkOrderChecklistItem::query()
        .filter(WorkOrderChecklistItem::work_order_id.eq(os1.id))
        .get()
        .await?;
    assert_eq!(os1_items_before.len(), 2);
    assert!(os1_items_before[0].required);
    assert!(!os1_items_before[1].required);

    // 3. Publish v2 with 4 items -> v1 deactivated, v2 active, OS #1 untouched (INV-008-01)
    app.post(format!("/service-templates/{}/version", v1.id))
        .acting_as(&owner)
        .form([
            ("name", "Preventiva CFTV Ampliada"),
            ("estimated_minutes", "120"),
            (
                "checklist_lines",
                "Limpar lentes\nConferir retenção NVR\nMedir tensão fontes\nValidar acesso remoto",
            ),
        ])
        .await
        .assert_redirect();

    let v1_after = ServiceTemplate::find(v1.id).await?.expect("v1 still exists");
    assert!(!v1_after.active);

    let v2 = ServiceTemplate::first_where(
        ServiceTemplate::organization_id.eq(org.id)
            & ServiceTemplate::code.eq("CFTV-PREV")
            & ServiceTemplate::version.eq(2),
    )
    .await?
    .expect("v2 template created");
    assert!(v2.active);

    // OS #1 still has exact 2 checklist items from v1
    let os1_items_after = WorkOrderChecklistItem::query()
        .filter(WorkOrderChecklistItem::work_order_id.eq(os1.id))
        .count()
        .await?;
    assert_eq!(os1_items_after, 2);

    // 4. New OS #2 from v2 receives 4 items and OS-0002
    let v2_id = v2.id.to_string();
    app.post("/work-orders")
        .acting_as(&owner)
        .form([
            ("customer_id", cust_id.as_str()),
            ("title", "OS Preventiva v2"),
            ("service_template_id", v2_id.as_str()),
        ])
        .await
        .assert_redirect();

    let os2 = WorkOrder::first_where(WorkOrder::organization_id.eq(org.id) & WorkOrder::title.eq("OS Preventiva v2"))
        .await?
        .expect("os2 created");
    assert_eq!(os2.order_number.as_deref(), Some("OS-0002"));
    let os2_items = WorkOrderChecklistItem::query()
        .filter(WorkOrderChecklistItem::work_order_id.eq(os2.id))
        .count()
        .await?;
    assert_eq!(os2_items, 4);

    Ok(())
}

#[laravel::test]
async fn work_order_evidences_enforce_storage_mime_and_object_level_rbac(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let tech_a = User::factory().create().await?;
    let tech_b = User::factory().create().await?;
    for tech in [&tech_a, &tech_b] {
        create!(OrganizationMembership {
            organization_id: org.id,
            user_id: tech.id,
            role: "technician",
        })
        .await?;
    }

    let customer = create!(Customer {
        name: "Shopping Norte",
        organization_id: org.id,
    })
    .await?;
    let order = create!(WorkOrder {
        organization_id: org.id,
        customer_id: customer.id,
        order_number: Some("OS-0001".to_string()),
        title: "Câmera Estacionamento",
        status: "scheduled",
        assigned_user_id: Some(tech_a.id),
    })
    .await?;

    // Full mobile field transition flow: scheduled -> en_route -> on_site -> in_progress
    for next in ["en_route", "on_site", "in_progress"] {
        app.post(format!("/work-orders/{}/transition", order.id))
            .acting_as(&tech_a)
            .form([("to", next)])
            .await
            .assert_redirect();
    }
    let started = WorkOrder::find(order.id).await?.expect("order exists");
    assert_eq!(started.status, "in_progress");
    assert!(started.started_at.is_some());

    let png_b64 = base64::engine::general_purpose::STANDARD.encode(TINY_PNG);

    // 1. Disallowed MIME -> 422
    app.post(format!("/work-orders/{}/evidences", order.id))
        .acting_as(&tech_a)
        .form([
            ("filename", "evil.html"),
            ("mime_type", "text/html"),
            ("content_base64", png_b64.as_str()),
        ])
        .await
        .assert_status(422);

    // 2. Path traversal filename -> 422
    app.post(format!("/work-orders/{}/evidences", order.id))
        .acting_as(&tech_a)
        .form([
            ("filename", "../escape.png"),
            ("mime_type", "image/png"),
            ("content_base64", png_b64.as_str()),
        ])
        .await
        .assert_status(422);

    // 3. Unassigned Tech B cannot upload -> 403
    app.post(format!("/work-orders/{}/evidences", order.id))
        .acting_as(&tech_b)
        .form([
            ("filename", "foto.png"),
            ("mime_type", "image/png"),
            ("content_base64", png_b64.as_str()),
        ])
        .await
        .assert_status(403);

    // 4. Assigned Tech A uploads valid PNG -> 303 + stored privately
    app.post(format!("/work-orders/{}/evidences", order.id))
        .acting_as(&tech_a)
        .form([
            ("filename", "rack-instalado.png"),
            ("mime_type", "image/png"),
            ("content_base64", png_b64.as_str()),
            ("kind", "photo"),
            ("caption", "Rack organizado"),
        ])
        .await
        .assert_redirect();

    let ev = WorkOrderEvidence::first_where(
        WorkOrderEvidence::organization_id.eq(org.id) & WorkOrderEvidence::work_order_id.eq(order.id),
    )
    .await?
    .expect("evidence row persisted");
    assert_eq!(ev.mime_type, "image/png");
    assert_eq!(ev.size_bytes as usize, TINY_PNG.len());
    disk.assert_exists(&ev.storage_key).await;

    // 5. Assigned Tech A downloads -> 200 + private no-store + image/png
    let download = app
        .get(format!("/work-orders/{}/evidences/{}", order.id, ev.id))
        .acting_as(&tech_a)
        .await;
    download.assert_ok();
    assert_eq!(
        download.headers().get("content-type").and_then(|v| v.to_str().ok()),
        Some("image/png")
    );
    let cache_ctrl = download
        .headers()
        .get("cache-control")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(cache_ctrl.contains("private") && cache_ctrl.contains("no-store"));
    assert!(download.text().contains("PNG"));

    // 6. Unassigned Tech B cannot download -> 403
    app.get(format!("/work-orders/{}/evidences/{}", order.id, ev.id))
        .acting_as(&tech_b)
        .await
        .assert_status(403);

    // 7. Cross-tenant user gets 404
    let foreign = User::factory().create().await?;
    let _foreign_org = tenancy::ensure_initial_organization(&foreign).await?;
    app.get(format!("/work-orders/{}/evidences/{}", order.id, ev.id))
        .acting_as(&foreign)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn pwa_manifest_service_worker_and_icons_are_real_and_safe(app: Application) -> laravel::Result<()> {
    let manifest = app.get("/manifest.webmanifest").await;
    manifest.assert_ok();
    let manifest_ct = manifest
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(manifest_ct.contains("application/manifest+json"));
    let manifest_json: serde_json::Value = manifest.json();
    assert_eq!(manifest_json["start_url"], "/field");
    assert_eq!(manifest_json["display"], "standalone");
    assert_eq!(manifest_json["icons"].as_array().map(|a| a.len()), Some(2));

    let sw = app.get("/sw.js").await;
    sw.assert_ok();
    let sw_ct = sw
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(sw_ct.contains("javascript"));
    let sw_cc = sw
        .headers()
        .get("cache-control")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(sw_cc.contains("no-cache"));
    let sw_body = sw.text();
    assert!(sw_body.contains("isSafeStaticRequest"));
    assert!(sw_body.contains("X-Inertia"));

    for path in ["/icons/icon-192.png", "/icons/icon-512.png"] {
        let icon = app.get(path).await;
        icon.assert_ok();
        assert_eq!(
            icon.headers().get("content-type").and_then(|v| v.to_str().ok()),
            Some("image/png")
        );
        assert!(icon.text().contains("PNG"));
    }

    Ok(())
}
