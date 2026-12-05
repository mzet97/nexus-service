//! Customers handler (Nexus CRM, SPEC-004, SPEC-032). Tenant-scoped web CRUD:
//! every query is filtered by the membership-proven organization, foreign
//! customers answer 404 (never 403, never data), writes enforce strict tenant
//! resolution and typed permissions, and deletion refuses customers that have
//! commercial or operational history.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::actions::audit;
use crate::http::handlers::portal::PORTAL_MAGIC_LINK_FLASH_KEY;
use crate::models::{Customer, Quote, User, WorkOrder};
use crate::support::authorization::Permission;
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

/// Customers list for the active tenant (paginated / bounded).
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::CrmCustomersRead) {
        laravel::abort!(403, "Your role cannot view customers.");
    }
    let customers = Customer::query()
        .filter(Customer::organization_id.eq(tenant.organization.id))
        .order_by(Customer::id.desc())
        .limit(100)
        .get()
        .await?;
    let contacts = crate::models::CustomerContact::query()
        .filter(crate::models::CustomerContact::organization_id.eq(tenant.organization.id))
        .order_by(crate::models::CustomerContact::id.desc())
        .limit(300)
        .get()
        .await?;
    let locations = crate::models::ServiceLocation::query()
        .filter(crate::models::ServiceLocation::organization_id.eq(tenant.organization.id))
        .order_by(crate::models::ServiceLocation::id.desc())
        .limit(300)
        .get()
        .await?;

    // One-time magic link flashed by `portal::issue_token` (never in query strings).
    let portal_magic_link: Option<String> = session.get(PORTAL_MAGIC_LINK_FLASH_KEY);

    Ok(inertia::render(
        "Crm/Customers",
        props! {
            customers,
            contacts,
            locations,
            portal_magic_link,
            can_manage_portal => tenant.can_permission(Permission::PortalAccessManage),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Create a customer in the active tenant.
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewCustomer>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::CrmCustomersCreate) {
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
/// Refuses deletion if the customer has quotes or work orders (preserves history).
pub async fn destroy(user: Authenticated<User>, session: Session, customer: Customer) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if customer.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::CrmCustomersArchive) {
        laravel::abort!(403, "Your role cannot delete or archive customers.");
    }

    let has_quotes = Quote::query()
        .filter(Quote::customer_id.eq(customer.id) & Quote::organization_id.eq(tenant.organization.id))
        .count()
        .await?
        > 0;
    let has_orders = WorkOrder::query()
        .filter(WorkOrder::customer_id.eq(customer.id) & WorkOrder::organization_id.eq(tenant.organization.id))
        .count()
        .await?
        > 0;
    if has_quotes || has_orders {
        laravel::abort!(422, "Cannot delete a customer with existing quotes or work orders.");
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

async fn active_write_tenant(user: &User, session: &Session) -> laravel::Result<TenantContext> {
    let active: Option<i64> = session.get(crate::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY);
    TenantContext::active_for_write(user, active).await
}

#[laravel::input]
#[validate(authenticated)]
/// New customer contact.
pub struct NewContact {
    #[validate(required, max_length(255))]
    /// Display name.
    pub name: String,
    /// E-mail address.
    pub email: Option<String>,
    /// Phone number.
    pub phone: Option<String>,
    /// Role at the customer.
    pub role: Option<String>,
}

/// Add a contact to a tenant customer.
pub async fn store_contact(
    user: Authenticated<User>,
    session: Session,
    customer: Customer,
    Valid(input): Valid<NewContact>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if customer.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::CrmCustomersUpdate) {
        laravel::abort!(403, "Your role cannot edit customers.");
    }
    create!(crate::models::CustomerContact {
        organization_id: tenant.organization.id,
        customer_id: customer.id,
        name: input.name.clone(),
        email: input.email.clone(),
        phone: input.phone.clone(),
        role: input.role.clone(),
    })
    .await?;
    Ok(Redirect::route(index, ()))
}

#[laravel::input]
#[validate(authenticated)]
/// New service location.
pub struct NewLocation {
    #[validate(required, max_length(255))]
    /// Label.
    pub label: String,
    #[validate(required, max_length(500))]
    /// Street address.
    pub address: String,
    /// City.
    pub city: Option<String>,
}

/// Add a service location to a tenant customer.
pub async fn store_location(
    user: Authenticated<User>,
    session: Session,
    customer: Customer,
    Valid(input): Valid<NewLocation>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if customer.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::CrmCustomersUpdate) {
        laravel::abort!(403, "Your role cannot edit customers.");
    }
    create!(crate::models::ServiceLocation {
        organization_id: tenant.organization.id,
        customer_id: customer.id,
        label: input.label.clone(),
        address: input.address.clone(),
        city: input.city.clone(),
    })
    .await?;
    Ok(Redirect::route(index, ()))
}
