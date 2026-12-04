//! Quotes handler (Nexus, SPEC-005). State machine:
//! draft -> sent -> viewed -> approved | rejected | expired, and
//! approved -> converted. Conversion is idempotent: converting twice
//! returns the same work order, never a second one.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::models::{Customer, Quote, QuoteItem, User, WorkOrder};
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
/// New quote.
pub struct NewQuote {
    #[validate(required)]
    /// Customer id.
    pub customer_id: i64,
    #[validate(required, max_length(255))]
    /// Title.
    pub title: String,
    #[validate(required, max_length(500))]
    /// First item description.
    pub item_description: String,
    /// Quantity.
    pub quantity: Option<i32>,
    #[validate(required)]
    /// Unit price in cents (integer minor units).
    pub unit_price_cents: i64,
}

/// Quotes list for the active tenant.
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can("crm.read") {
        laravel::abort!(403, "Your role cannot view quotes.");
    }
    let quotes = Quote::query()
        .filter(Quote::organization_id.eq(tenant.organization.id))
        .order_by(Quote::id.desc())
        .get()
        .await?;
    let customers = Customer::query()
        .filter(Customer::organization_id.eq(tenant.organization.id))
        .order_by(Customer::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Sales/Quotes",
        props! { quotes, customers, organization => &tenant.organization, "locale" => crate::http::handlers::profile::locale_for(&user).await },
    ))
}

/// Create a draft quote with its first item; total is computed server-side.
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewQuote>,
) -> laravel::Result<Redirect> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can("crm.write") {
        laravel::abort!(403, "Your role cannot create quotes.");
    }
    let customer = tenant_customer(&tenant, input.customer_id).await?;

    let quantity = input.quantity.unwrap_or(1).max(1);
    let total = quantity as i64 * input.unit_price_cents.max(0);

    let quote = create!(Quote {
        organization_id: tenant.organization.id,
        customer_id: customer.id,
        title: input.title.clone(),
        status: "draft",
        total_cents: total,
    })
    .await?;
    create!(QuoteItem {
        organization_id: tenant.organization.id,
        quote_id: quote.id,
        description: input.item_description.clone(),
        quantity: quantity,
        unit_price_cents: input.unit_price_cents.max(0),
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "quote.created",
        "quote",
        Some(quote.id),
    )
    .await?;
    Ok(Redirect::route(index, ()))
}

/// Move a quote through its state machine (sent/approved/rejected/expired).
pub async fn transition(
    user: Authenticated<User>,
    session: Session,
    mut quote: Quote,
    Valid(form): Valid<TransitionForm>,
) -> laravel::Result<Redirect> {
    let tenant = active_tenant(&user, &session).await?;
    tenant_quote(&tenant, &quote).await?;
    if !tenant.can("crm.write") {
        laravel::abort!(403, "Your role cannot change quotes.");
    }

    let next = form.to.as_str();
    let allowed: &[&str] = match quote.status.as_str() {
        "draft" => &["sent", "canceled"],
        "sent" | "viewed" => &["approved", "rejected", "expired", "canceled"],
        _ => &[],
    };
    if !allowed.contains(&next) {
        laravel::abort!(422, "Invalid quote transition.");
    }

    let id = quote.id;
    update!(quote { status: next }).await?;
    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        &format!("quote.{next}"),
        "quote",
        Some(id),
    )
    .await?;
    Ok(Redirect::route(index, ()))
}

#[laravel::input]
#[validate(authenticated)]
/// Quote transition.
pub struct TransitionForm {
    #[validate(required)]
    /// Target status.
    pub to: String,
}

/// Convert an approved quote into a work order. Idempotent: a second
/// call returns the existing conversion instead of creating a new one.
pub async fn convert(user: Authenticated<User>, session: Session, mut quote: Quote) -> laravel::Result<Redirect> {
    let tenant = active_tenant(&user, &session).await?;
    tenant_quote(&tenant, &quote).await?;
    if !tenant.can("crm.write") {
        laravel::abort!(403, "Your role cannot convert quotes.");
    }
    if quote.converted_work_order_id.is_some() {
        return Ok(Redirect::route(index, ()));
    }
    if quote.status != "approved" {
        laravel::abort!(422, "Only approved quotes can be converted.");
    }

    let work_order = create!(WorkOrder {
        organization_id: tenant.organization.id,
        customer_id: quote.customer_id,
        quote_id: Some(quote.id),
        title: quote.title.clone(),
        status: "scheduled",
    })
    .await?;

    let quote_id = quote.id;
    update!(quote {
        status: "converted",
        converted_work_order_id: Some(work_order.id),
    })
    .await?;
    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "quote.converted",
        "quote",
        Some(quote_id),
    )
    .await?;

    Ok(Redirect::to("/work-orders"))
}

/// Tenant customer or 404.
pub async fn tenant_customer(tenant: &TenantContext, customer_id: i64) -> laravel::Result<Customer> {
    let customer = Customer::find(customer_id).await?;
    match customer {
        Some(c) if c.organization_id == tenant.organization.id => Ok(c),
        _ => laravel::abort!(404),
    }
}

/// Assert the quote belongs to the tenant (404 otherwise).
pub async fn tenant_quote(tenant: &TenantContext, quote: &Quote) -> laravel::Result<()> {
    if quote.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    Ok(())
}

/// Active tenant from session.
pub async fn active_tenant(user: &User, session: &Session) -> laravel::Result<TenantContext> {
    let active: Option<i64> = session.get(crate::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY);
    TenantContext::active_for_user(user, active).await
}

/// Quote as JSON for portal/API reuse.
pub fn quote_json(quote: &Quote) -> serde_json::Value {
    json!({
        "id": quote.id,
        "title": quote.title,
        "status": quote.status,
        "total_cents": quote.total_cents,
    })
}
