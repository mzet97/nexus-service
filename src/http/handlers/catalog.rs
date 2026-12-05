//! Commercial catalog handler (products & services — SPEC-005 / R2).

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::quotes::{active_tenant, active_write_tenant};
use crate::models::{CatalogItem, User};
use crate::support::authorization::Permission;
use crate::support::nexus_domain::margin_basis_points;

#[laravel::input]
#[validate(authenticated)]
/// New or updated catalog item payload.
pub struct CatalogItemInput {
    /// product | service.
    pub kind: Option<String>,
    /// Optional unique SKU within the organization.
    pub sku: Option<String>,
    #[validate(required, max_length(255))]
    /// Item display name.
    pub name: String,
    /// Optional commercial description.
    pub description: Option<String>,
    /// Unit of measure (`un`, `h`, `m`, `kit`).
    pub unit: Option<String>,
    /// Unit cost in cents (>= 0).
    pub cost_cents: Option<i64>,
    #[validate(required)]
    /// Selling price in cents (>= 0).
    pub price_cents: i64,
    /// Estimated execution duration in minutes.
    pub estimated_minutes: Option<i32>,
    /// Whether inventory tracks this item.
    pub track_inventory: Option<bool>,
}

/// Lists catalog products and services for the active tenant with server-computed margins.
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::SalesQuotesRead) {
        laravel::abort!(403, "Your role cannot view the commercial catalog.");
    }

    let items = CatalogItem::query()
        .filter(CatalogItem::organization_id.eq(tenant.organization.id))
        .order_by(CatalogItem::id.desc())
        .limit(200)
        .get()
        .await?;

    let rows: Vec<serde_json::Value> = items
        .iter()
        .map(|item| {
            json!({
                "id": item.id,
                "kind": item.kind,
                "sku": item.sku,
                "name": item.name,
                "description": item.description,
                "unit": item.unit,
                "cost_cents": item.cost_cents,
                "price_cents": item.price_cents,
                "currency": item.currency,
                "margin_bps": margin_basis_points(item.price_cents, item.cost_cents),
                "estimated_minutes": item.estimated_minutes,
                "track_inventory": item.track_inventory,
                "active": item.active,
            })
        })
        .collect();

    Ok(inertia::render(
        "Sales/Catalog",
        props! {
            items => rows,
            can_edit => tenant.can_permission(Permission::SalesQuotesCreate),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Creates a product or service in the active tenant's catalog.
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<CatalogItemInput>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::SalesQuotesCreate) {
        laravel::abort!(403, "Your role cannot create catalog items.");
    }

    let cost_cents = input.cost_cents.unwrap_or(0);
    if cost_cents < 0 || input.price_cents < 0 {
        laravel::abort!(422, "Cost and selling price cannot be negative.");
    }

    let kind = match input.kind.as_deref() {
        Some("product") => "product",
        _ => "service",
    };
    let unit = input
        .unit
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("un");
    let sku = input
        .sku
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_uppercase);

    if let Some(ref sku_code) = sku {
        let exists = CatalogItem::first_where(
            CatalogItem::organization_id.eq(tenant.organization.id) & CatalogItem::sku.eq(sku_code.clone()),
        )
        .await?
        .is_some();
        if exists {
            laravel::abort!(422, "An item with this SKU already exists in your catalog.");
        }
    }

    let item = create!(CatalogItem {
        organization_id: tenant.organization.id,
        kind: kind,
        sku: sku,
        name: input.name.trim(),
        description: input
            .description
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        unit: unit,
        cost_cents: cost_cents,
        price_cents: input.price_cents,
        currency: "BRL",
        estimated_minutes: input.estimated_minutes.filter(|&m| m > 0),
        track_inventory: input.track_inventory.unwrap_or(kind == "product"),
        active: true,
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "catalog_item.created",
        "catalog_item",
        Some(item.id),
    )
    .await?;

    Ok(Redirect::route(index, ()))
}

/// Toggles active/inactive status of a catalog item.
pub async fn toggle_active(
    user: Authenticated<User>,
    session: Session,
    mut catalog_item: CatalogItem,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if catalog_item.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::SalesQuotesEdit) {
        laravel::abort!(403, "Your role cannot modify catalog items.");
    }

    let next_active = !catalog_item.active;
    let id = catalog_item.id;
    update!(catalog_item { active: next_active }).await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        if next_active {
            "catalog_item.activated"
        } else {
            "catalog_item.deactivated"
        },
        "catalog_item",
        Some(id),
    )
    .await?;

    Ok(Redirect::route(index, ()))
}

/// Deletes an unused catalog item.
pub async fn destroy(
    user: Authenticated<User>,
    session: Session,
    catalog_item: CatalogItem,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if catalog_item.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::SalesQuotesEdit) {
        laravel::abort!(403, "Your role cannot delete catalog items.");
    }

    let id = catalog_item.id;
    catalog_item.delete().await?;
    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "catalog_item.deleted",
        "catalog_item",
        Some(id),
    )
    .await?;

    Ok(Redirect::route(index, ()))
}
