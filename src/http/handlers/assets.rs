//! Customer equipment/assets handler with authorized QR resolution (SPEC-010 / R4).
//!
//! Tracks installed equipment per customer/location, assigns sequential tags
//! (`ATV-0001`) and CSPRNG QR codes, serves scannable pure-Rust QR SVGs, and
//! enforces strict authenticated multi-tenant resolution on `/assets/qr/{code}`.

use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::quotes::{active_tenant, active_write_tenant, tenant_customer};
use crate::models::{Customer, CustomerAsset, PreventivePlan, ServiceLocation, User, WorkOrder};
use crate::support::authorization::Permission;
use crate::support::nexus_domain::AssetStatus;
use crate::support::qr::render_qr_svg;

#[laravel::input]
#[validate(authenticated)]
/// Payload for registering a new installed customer equipment/asset.
pub struct NewAsset {
    #[validate(required)]
    /// Customer id (must belong to the active organization).
    pub customer_id: i64,
    /// Optional service location id (must belong to the same customer and tenant).
    pub service_location_id: Option<i64>,
    /// Category (`cctv_camera`, `nvr_dvr`, `access_control`, `network_switch`, `ups_power`, `alarm_panel`, `other`).
    pub category: Option<String>,
    #[validate(required, max_length(160))]
    /// Equipment display name.
    pub name: String,
    /// Manufacturer / brand.
    pub manufacturer: Option<String>,
    /// Model identifier.
    pub model: Option<String>,
    /// Hardware serial number.
    pub serial_number: Option<String>,
    /// Installation date (`YYYY-MM-DD`).
    pub installed_at: Option<String>,
    /// Warranty expiration date (`YYYY-MM-DD`).
    pub warranty_until: Option<String>,
    /// Technical notes.
    pub notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
/// Payload for changing an asset's operational status.
pub struct UpdateAssetStatus {
    #[validate(required)]
    /// Target status (`active` | `maintenance` | `retired`).
    pub status: String,
}

/// Lists all registered assets for the active organization (`GET /assets`).
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::AssetsRead) {
        laravel::abort!(403, "Your role cannot view customer assets.");
    }

    let org_id = tenant.organization.id;
    let assets = CustomerAsset::query()
        .filter(CustomerAsset::organization_id.eq(org_id))
        .order_by(CustomerAsset::id.desc())
        .limit(200)
        .get()
        .await?;
    let customers = Customer::query()
        .filter(Customer::organization_id.eq(org_id))
        .order_by(Customer::name.asc())
        .limit(200)
        .get()
        .await?;
    let locations = ServiceLocation::query()
        .filter(ServiceLocation::organization_id.eq(org_id))
        .order_by(ServiceLocation::label.asc())
        .limit(300)
        .get()
        .await?;

    let customer_map: HashMap<i64, &str> = customers.iter().map(|c| (c.id, c.name.as_str())).collect();
    let location_map: HashMap<i64, &str> = locations.iter().map(|l| (l.id, l.label.as_str())).collect();

    let rows: Vec<serde_json::Value> = assets
        .iter()
        .map(|a| {
            json!({
                "id": a.id,
                "asset_tag": a.asset_tag,
                "qr_code": a.qr_code,
                "qr_path": format!("/assets/qr/{}", a.qr_code),
                "category": a.category,
                "name": a.name,
                "manufacturer": a.manufacturer,
                "model": a.model,
                "serial_number": a.serial_number,
                "installed_at": a.installed_at,
                "warranty_until": a.warranty_until,
                "status": a.status,
                "customer_id": a.customer_id,
                "customer_name": customer_map.get(&a.customer_id).copied().unwrap_or("Cliente"),
                "location_label": a.service_location_id.and_then(|lid| location_map.get(&lid).copied()),
            })
        })
        .collect();

    Ok(inertia::render(
        "Assets/Index",
        props! {
            assets => rows,
            customers,
            locations,
            can_manage => tenant.can_permission(Permission::AssetsManage),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Registers a new customer equipment/asset with sequential tag and CSPRNG QR code.
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewAsset>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::AssetsManage) {
        laravel::abort!(403, "Your role cannot register customer assets.");
    }

    let customer = tenant_customer(&tenant, input.customer_id).await?;
    let org_id = tenant.organization.id;

    let location_id = if let Some(lid) = input.service_location_id {
        let valid_loc = ServiceLocation::first_where(
            ServiceLocation::id.eq(lid)
                & ServiceLocation::organization_id.eq(org_id)
                & ServiceLocation::customer_id.eq(customer.id),
        )
        .await?
        .is_some();
        if !valid_loc {
            laravel::abort!(422, "Service location does not belong to the selected customer.");
        }
        Some(lid)
    } else {
        None
    };

    let category = match input.category.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(c)
            if matches!(
                c,
                "cctv_camera" | "nvr_dvr" | "access_control" | "network_switch" | "ups_power" | "alarm_panel" | "other"
            ) =>
        {
            c.to_string()
        }
        None => "cctv_camera".to_string(),
        Some(_) => laravel::abort!(422, "Invalid equipment category."),
    };

    let name = input.name.trim().to_string();
    let manufacturer = clean_opt(input.manufacturer.as_deref());
    let model = clean_opt(input.model.as_deref());
    let serial_number = clean_opt(input.serial_number.as_deref());
    let installed_at = clean_opt(input.installed_at.as_deref());
    let warranty_until = clean_opt(input.warranty_until.as_deref());
    let notes = clean_opt(input.notes.as_deref());
    let qr_code = laravel::str::random(24);
    let user_id = user.id;

    db::transaction_with_attempts(3, async |_| {
        let count = CustomerAsset::query()
            .filter(CustomerAsset::organization_id.eq(org_id))
            .count()
            .await?;
        let asset_tag = format!("ATV-{:04}", count + 1);

        let created = create!(CustomerAsset {
            organization_id: org_id,
            customer_id: customer.id,
            service_location_id: location_id,
            asset_tag: asset_tag,
            qr_code: qr_code.clone(),
            category: category.clone(),
            name: name.clone(),
            manufacturer: manufacturer.clone(),
            model: model.clone(),
            serial_number: serial_number.clone(),
            installed_at: installed_at.clone(),
            warranty_until: warranty_until.clone(),
            status: AssetStatus::Active.as_str(),
            notes: notes.clone(),
        })
        .await?;

        audit::record(
            Some(user_id),
            Some(org_id),
            "asset.created",
            "customer_asset",
            Some(created.id),
        )
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::back())
}

/// Asset detail page with service history, preventive plans, and scannable QR label (`GET /assets/{id}`).
pub async fn show(user: Authenticated<User>, session: Session, asset: CustomerAsset) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if asset.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::AssetsRead) {
        laravel::abort!(403, "Your role cannot view customer assets.");
    }

    let customer = Customer::find(asset.customer_id).await?;
    let location = if let Some(lid) = asset.service_location_id {
        ServiceLocation::find(lid).await?
    } else {
        None
    };

    let work_orders = WorkOrder::query()
        .filter(WorkOrder::organization_id.eq(tenant.organization.id) & WorkOrder::asset_id.eq(asset.id))
        .order_by(WorkOrder::id.desc())
        .limit(50)
        .get()
        .await?;
    let plans = PreventivePlan::query()
        .filter(PreventivePlan::organization_id.eq(tenant.organization.id) & PreventivePlan::asset_id.eq(asset.id))
        .order_by(PreventivePlan::id.desc())
        .limit(20)
        .get()
        .await?;

    Ok(inertia::render(
        "Assets/Show",
        props! {
            asset => json!({
                "id": asset.id,
                "asset_tag": asset.asset_tag,
                "qr_code": asset.qr_code,
                "qr_path": format!("/assets/qr/{}", asset.qr_code),
                "qr_svg_url": format!("/assets/{}/qr.svg", asset.id),
                "category": asset.category,
                "name": asset.name,
                "manufacturer": asset.manufacturer,
                "model": asset.model,
                "serial_number": asset.serial_number,
                "installed_at": asset.installed_at,
                "warranty_until": asset.warranty_until,
                "status": asset.status,
                "notes": asset.notes,
                "customer_id": asset.customer_id,
                "customer_name": customer.map(|c| c.name).unwrap_or_else(|| "Cliente".to_string()),
                "location_label": location.map(|l| format!("{} — {}", l.label, l.address)),
            }),
            work_orders => work_orders.iter().map(|o| json!({
                "id": o.id,
                "order_number": o.order_number.clone().unwrap_or_else(|| format!("OS-{:04}", o.id)),
                "title": o.title,
                "status": o.status,
                "scheduled_for": o.scheduled_for,
            })).collect::<Vec<_>>(),
            preventive_plans => plans.iter().map(|p| json!({
                "id": p.id,
                "title": p.title,
                "frequency_days": p.frequency_days,
                "next_run_on": p.next_run_on,
                "active": p.active,
            })).collect::<Vec<_>>(),
            can_manage => tenant.can_permission(Permission::AssetsManage),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Authorized QR code resolver (`GET /assets/qr/{code}`).
/// Enforces authentication (`Authenticated<User>`) and tenant scoping (`404`
/// for cross-tenant codes) so scanned labels never expose customer data publicly.
pub async fn resolve_qr(
    user: Authenticated<User>,
    session: Session,
    Params(code): Params<String>,
) -> laravel::Result<Redirect> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::AssetsRead) {
        laravel::abort!(403, "Your role cannot access equipment QR records.");
    }

    let Some(asset) = CustomerAsset::first_where(
        CustomerAsset::organization_id.eq(tenant.organization.id) & CustomerAsset::qr_code.eq(code.as_str()),
    )
    .await?
    else {
        laravel::abort!(404);
    };

    Ok(Redirect::to(format!("/assets/{}", asset.id)))
}

/// Streams a crisp pure-Rust ISO/IEC 18004 QR Code SVG for an asset (`GET /assets/{id}/qr.svg`).
pub async fn qr_svg(user: Authenticated<User>, session: Session, asset: CustomerAsset) -> laravel::Result<Response> {
    let tenant = active_tenant(&user, &session).await?;
    if asset.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::AssetsRead) {
        laravel::abort!(403, "Your role cannot access equipment QR labels.");
    }

    let qr_payload = format!("/assets/qr/{}", asset.qr_code);
    let svg = render_qr_svg(&qr_payload);

    let mut response = Response::new(svg.into_bytes());
    response.headers_mut().insert(
        "content-type",
        "image/svg+xml; charset=utf-8".parse().expect("valid header"),
    );
    response
        .headers_mut()
        .insert("cache-control", "private, no-store".parse().expect("valid header"));
    Ok(response)
}

/// Updates an equipment asset's operational status (`active` | `maintenance` | `retired`).
pub async fn update_status(
    user: Authenticated<User>,
    session: Session,
    mut asset: CustomerAsset,
    Valid(input): Valid<UpdateAssetStatus>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if asset.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::AssetsManage) {
        laravel::abort!(403, "Your role cannot update equipment status.");
    }

    let Some(next) = AssetStatus::parse(&input.status) else {
        laravel::abort!(422, "Invalid equipment status.");
    };

    update!(asset { status: next.as_str() }).await?;
    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        &format!("asset.{}", next.as_str()),
        "customer_asset",
        Some(asset.id),
    )
    .await?;

    Ok(Redirect::back())
}

fn clean_opt(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}
