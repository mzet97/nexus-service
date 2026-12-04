//! Customers handler (Nexus CRM, SPEC-004). Tenant-scoped web CRUD:
//! every query is filtered by the membership-proven organization, and
//! foreign customers answer 404 (never 403, never data).

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::actions::audit;
use crate::models::{Customer, User};
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
/// New customer.
pub struct NewCustomer {
    #[validate(required, max_length(255))]
    /// Display name.
    pub name: String,
    /// company | individual.
    pub kind: Option<String>,
    /// E-mail address.
    pub email: Option<String>,
    /// Phone number.
    pub phone: Option<String>,
    /// CPF/CNPJ or other tax id.
    pub document: Option<String>,
}

/// Customers list for the active tenant.
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can("crm.read") {
        laravel::abort!(403, "Your role cannot view customers.");
    }
    let customers = Customer::query()
        .filter(Customer::organization_id.eq(tenant.organization.id))
        .order_by(Customer::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Crm/Customers",
        props! { customers, organization => &tenant.organization, "locale" => crate::http::handlers::profile::locale_for(&user).await },
    ))
}

/// Create a customer in the active tenant.
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewCustomer>,
) -> laravel::Result<Redirect> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can("crm.write") {
        laravel::abort!(403, "Your role cannot create customers.");
    }

    let kind = match input.kind.as_deref() {
        Some("individual") => "individual",
        _ => "company",
    };

    let customer = create!(Customer {
        organization_id: tenant.organization.id,
        name: input.name.clone(),
        kind: kind,
        email: input.email.clone(),
        phone: input.phone.clone(),
        document: input.document.clone(),
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "customer.created",
        "customer",
        Some(customer.id),
    )
    .await?;

    Ok(Redirect::route(index, ()))
}

/// Delete a customer of the active tenant (foreign ids are 404).
pub async fn destroy(user: Authenticated<User>, session: Session, customer: Customer) -> laravel::Result<Redirect> {
    let tenant = active_tenant(&user, &session).await?;
    if customer.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can("crm.write") {
        laravel::abort!(403, "Your role cannot delete customers.");
    }

    let id = customer.id;
    customer.delete().await?;
    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "customer.deleted",
        "customer",
        Some(id),
    )
    .await?;

    Ok(Redirect::route(index, ()))
}

async fn active_tenant(user: &User, session: &Session) -> laravel::Result<TenantContext> {
    let active: Option<i64> = session.get(crate::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY);
    TenantContext::active_for_user(user, active).await
}
