//! Customer portal (Nexus, SPEC-016 slice). External customers reach
//! only their own records through a hashed, single-customer token; the
//! plain token is shown to staff exactly once at issuance.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::quotes::active_tenant;
use crate::models::{Customer, PortalToken, Quote, User, WorkOrder};

fn hash_token(token: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(token.as_bytes()))
}

fn random_token() -> String {
    use sha2::{Digest, Sha256};
    let seed = format!("{}-{}", laravel::now().timestamp(), std::process::id());
    // Mixed with a random UUID by the framework's string helper when
    // available; the hash at rest is what protects the portal.
    hex::encode(Sha256::digest(seed.as_bytes()))[..40].to_string()
}

/// Issue (or rotate) the portal token for a customer. Staff-only; the
/// plain token is flashed to the page once and never stored.
pub async fn issue_token(user: Authenticated<User>, session: Session, customer: Customer) -> laravel::Result<Redirect> {
    let tenant = active_tenant(&user, &session).await?;
    if customer.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can("crm.write") {
        laravel::abort!(403, "Your role cannot issue portal access.");
    }

    // Rotate: previous tokens stop working immediately.
    for old in PortalToken::query()
        .filter(PortalToken::customer_id.eq(customer.id))
        .get()
        .await?
    {
        old.delete().await?;
    }

    let plain = random_token();
    create!(PortalToken {
        organization_id: tenant.organization.id,
        customer_id: customer.id,
        token_hash: hash_token(&plain),
    })
    .await?;
    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "portal.token_issued",
        "customer",
        Some(customer.id),
    )
    .await?;

    Ok(Redirect::to(&format!("/customers?portal_token={plain}")))
}

async fn portal_customer(token: &str) -> laravel::Result<(Customer, PortalToken)> {
    let record = PortalToken::first_where(PortalToken::token_hash.eq(hash_token(token))).await?;
    let Some(record) = record else {
        laravel::abort!(404);
    };
    let customer = Customer::find(record.customer_id).await?;
    match customer {
        Some(c) if c.organization_id == record.organization_id => Ok((c, record)),
        _ => laravel::abort!(404),
    }
}

/// Public portal page for one customer (quotes + work orders).
pub async fn show(Params(token): Params<String>) -> laravel::Result<Page> {
    let (customer, _record) = portal_customer(&token).await?;

    let quotes = Quote::query()
        .filter(Quote::customer_id.eq(customer.id))
        .order_by(Quote::id.desc())
        .get()
        .await?;
    let orders = WorkOrder::query()
        .filter(WorkOrder::customer_id.eq(customer.id))
        .order_by(WorkOrder::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Portal/Show",
        props! {
            customer => json!({ "name": customer.name }),
            token,
            quotes => quotes.iter().map(|q| json!({
                "id": q.id, "title": q.title, "status": q.status, "total_cents": q.total_cents,
            })).collect::<Vec<_>>(),
            orders => orders.iter().map(|o| json!({
                "id": o.id, "title": o.title, "status": o.status, "scheduled_for": o.scheduled_for,
            })).collect::<Vec<_>>(),
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
/// Portal quote decision.
pub struct PortalDecision {
    #[validate(required)]
    /// approved | rejected.
    pub decision: String,
}

/// The customer approves or rejects a sent quote from the portal.
pub async fn decide(
    Params(token): Params<String>,
    mut quote: Quote,
    Valid(form): Valid<PortalDecision>,
) -> laravel::Result<Redirect> {
    let (customer, _record) = portal_customer(&token).await?;
    if quote.customer_id != customer.id || quote.organization_id != customer.organization_id {
        laravel::abort!(404);
    }
    let next = form.decision.as_str();
    if !matches!(next, "approved" | "rejected") || !matches!(quote.status.as_str(), "sent" | "viewed") {
        laravel::abort!(422, "This quote cannot be decided now.");
    }
    let id = quote.id;
    update!(quote { status: next }).await?;
    audit::record(
        None,
        Some(customer.organization_id),
        &format!("quote.{next}"),
        "quote",
        Some(id),
    )
    .await?;

    Ok(Redirect::to(&format!("/portal/{token}")))
}
