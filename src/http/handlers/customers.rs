//! Customers handler (Nexus CRM, SPEC-004, SPEC-032).
//!
//! Full tenant-scoped CRM: PF/PJ with Brazilian CPF/CNPJ check-digit validation,
//! server-side search/filter/pagination, edit & soft-archive preserving history,
//! tabbed detail page (`/customers/{customer}`), and formula-safe CSV export.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::portal::PORTAL_MAGIC_LINK_FLASH_KEY;
use crate::models::{Customer, CustomerContact, Quote, SalesOpportunity, ServiceLocation, User, WorkOrder};
use crate::support::authorization::Permission;
use crate::support::nexus_domain::{csv_safe_cell, validate_br_document};
use crate::support::tenancy::TenantContext;

#[laravel::query]
/// Query filters and pagination for the CRM list.
pub struct CustomerListQuery {
    #[serde(default)]
    /// Optional search query (name, document, email).
    pub q: String,
    #[serde(default)]
    /// Status filter: `active` (default) | `archived` | `all`.
    pub status: String,
    /// 1-based page number.
    pub page: Option<u64>,
    /// Items per page (clamped 5..=50, default 20).
    pub per_page: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
/// New or updated customer payload.
pub struct NewCustomer {
    #[validate(required, max_length(255))]
    /// Commercial display name.
    pub name: String,
    /// Optional legal name (razão social).
    pub legal_name: Option<String>,
    /// company | individual.
    pub kind: Option<String>,
    /// E-mail address.
    pub email: Option<String>,
    /// Phone number.
    pub phone: Option<String>,
    /// CPF/CNPJ (validated with check digits when provided).
    pub document: Option<String>,
    /// Comma-separated tags.
    pub tags: Option<String>,
    /// Internal CRM notes.
    pub notes: Option<String>,
}

/// Paginated, searchable, tenant-scoped CRM customers list.
pub async fn index(
    user: Authenticated<User>,
    session: Session,
    Query(query): Query<CustomerListQuery>,
) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::CrmCustomersRead) {
        laravel::abort!(403, "Your role cannot view customers.");
    }

    let org_id = tenant.organization.id;
    let search = query.q.trim().to_string();
    let status_filter = match query.status.as_str() {
        "archived" => "archived",
        "all" => "all",
        _ => "active",
    };
    let per_page = query.per_page.unwrap_or(20).clamp(5, 50);
    let page = query.page.unwrap_or(1).max(1);
    let offset = (page - 1).saturating_mul(per_page);

    let mut base = Customer::query().filter(Customer::organization_id.eq(org_id));
    if status_filter != "all" {
        base = base.filter(Customer::status.eq(status_filter));
    }
    if !search.is_empty() {
        base = base.filter(
            Customer::name.contains(&search) | Customer::document.contains(&search) | Customer::email.contains(&search),
        );
    }

    let total = base.clone().count().await?;
    let last_page = (total.div_ceil(per_page)).max(1);
    let customers = base
        .order_by(Customer::id.desc())
        .limit(per_page)
        .offset(offset)
        .get()
        .await?;

    let customer_ids: Vec<i64> = customers.iter().map(|c| c.id).collect();
    let (contacts, locations) = if customer_ids.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        tokio::try_join!(
            async {
                CustomerContact::query()
                    .filter(
                        CustomerContact::organization_id.eq(org_id)
                            & CustomerContact::customer_id.is_in(customer_ids.clone()),
                    )
                    .order_by(CustomerContact::id.desc())
                    .get()
                    .await
            },
            async {
                ServiceLocation::query()
                    .filter(
                        ServiceLocation::organization_id.eq(org_id)
                            & ServiceLocation::customer_id.is_in(customer_ids.clone()),
                    )
                    .order_by(ServiceLocation::id.desc())
                    .get()
                    .await
            },
        )?
    };

    let portal_magic_link: Option<String> = session.get(PORTAL_MAGIC_LINK_FLASH_KEY);

    Ok(inertia::render(
        "Crm/Customers",
        props! {
            customers,
            contacts,
            locations,
            portal_magic_link,
            filters => json!({ "q": search, "status": status_filter }),
            pagination => json!({
                "page": page,
                "per_page": per_page,
                "total": total,
                "last_page": last_page,
            }),
            can_manage_portal => tenant.can_permission(Permission::PortalAccessManage),
            can_archive => tenant.can_permission(Permission::CrmCustomersArchive),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Tabbed customer detail page (`/customers/{customer}`): summary, contacts,
/// locations, quotes, work orders, pipeline opportunities, and portal access.
pub async fn show(user: Authenticated<User>, session: Session, customer: Customer) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if customer.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::CrmCustomersRead) {
        laravel::abort!(403, "Your role cannot view customers.");
    }

    let org_id = tenant.organization.id;
    let cid = customer.id;
    let (contacts, locations, quotes, orders, opportunities) = tokio::try_join!(
        async {
            CustomerContact::query()
                .filter(CustomerContact::organization_id.eq(org_id) & CustomerContact::customer_id.eq(cid))
                .order_by(CustomerContact::id.desc())
                .get()
                .await
        },
        async {
            ServiceLocation::query()
                .filter(ServiceLocation::organization_id.eq(org_id) & ServiceLocation::customer_id.eq(cid))
                .order_by(ServiceLocation::id.desc())
                .get()
                .await
        },
        async {
            Quote::query()
                .filter(Quote::organization_id.eq(org_id) & Quote::customer_id.eq(cid))
                .order_by(Quote::id.desc())
                .limit(50)
                .get()
                .await
        },
        async {
            WorkOrder::query()
                .filter(WorkOrder::organization_id.eq(org_id) & WorkOrder::customer_id.eq(cid))
                .order_by(WorkOrder::id.desc())
                .limit(50)
                .get()
                .await
        },
        async {
            SalesOpportunity::query()
                .filter(SalesOpportunity::organization_id.eq(org_id) & SalesOpportunity::customer_id.eq(cid))
                .order_by(SalesOpportunity::id.desc())
                .limit(50)
                .get()
                .await
        },
    )?;

    let portal_magic_link: Option<String> = session.get(PORTAL_MAGIC_LINK_FLASH_KEY);

    Ok(inertia::render(
        "Crm/CustomerShow",
        props! {
            customer,
            contacts,
            locations,
            quotes,
            orders,
            opportunities,
            portal_magic_link,
            can_manage_portal => tenant.can_permission(Permission::PortalAccessManage),
            can_edit => tenant.can_permission(Permission::CrmCustomersUpdate),
            can_archive => tenant.can_permission(Permission::CrmCustomersArchive),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Create a customer in the active tenant with CPF/CNPJ check-digit validation.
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

    let document = match validate_br_document(input.document.as_deref(), kind) {
        Ok(doc) => doc,
        Err(msg) => laravel::abort!(422, "{msg}"),
    };

    let customer = create!(Customer {
        organization_id: tenant.organization.id,
        name: input.name.trim(),
        legal_name: clean_opt(input.legal_name.as_deref()),
        kind: kind,
        status: "active",
        email: clean_opt(input.email.as_deref()),
        phone: clean_opt(input.phone.as_deref()),
        document: document,
        tags: clean_opt(input.tags.as_deref()),
        notes: clean_opt(input.notes.as_deref()),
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

/// Update an existing customer of the active tenant.
pub async fn update_customer(
    user: Authenticated<User>,
    session: Session,
    mut customer: Customer,
    Valid(input): Valid<NewCustomer>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if customer.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::CrmCustomersUpdate) {
        laravel::abort!(403, "Your role cannot update customers.");
    }

    let kind = match input.kind.as_deref() {
        Some("individual") => "individual",
        _ => "company",
    };
    let document = match validate_br_document(input.document.as_deref(), kind) {
        Ok(doc) => doc,
        Err(msg) => laravel::abort!(422, "{msg}"),
    };

    let cid = customer.id;
    update!(customer {
        name: input.name.trim(),
        legal_name: clean_opt(input.legal_name.as_deref()),
        kind: kind,
        email: clean_opt(input.email.as_deref()),
        phone: clean_opt(input.phone.as_deref()),
        document: document,
        tags: clean_opt(input.tags.as_deref()),
        notes: clean_opt(input.notes.as_deref()),
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "customer.updated",
        "customer",
        Some(cid),
    )
    .await?;

    Ok(Redirect::to(format!("/customers/{cid}")))
}

/// Soft-archive a customer without losing historical quotes or work orders.
pub async fn archive(user: Authenticated<User>, session: Session, mut customer: Customer) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if customer.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::CrmCustomersArchive) {
        laravel::abort!(403, "Your role cannot archive customers.");
    }

    let cid = customer.id;
    update!(customer {
        status: "archived",
        archived_at: Some(laravel::now().timestamp()),
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "customer.archived",
        "customer",
        Some(cid),
    )
    .await?;

    Ok(Redirect::back())
}

/// Restore an archived customer back to `active`.
pub async fn restore(user: Authenticated<User>, session: Session, mut customer: Customer) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if customer.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::CrmCustomersArchive) {
        laravel::abort!(403, "Your role cannot restore customers.");
    }

    let cid = customer.id;
    update!(customer {
        status: "active",
        archived_at: None,
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "customer.restored",
        "customer",
        Some(cid),
    )
    .await?;

    Ok(Redirect::back())
}

/// Authorized CSV export for tenant customers with Formula Injection protection.
pub async fn export_csv(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::CrmCustomersRead) {
        laravel::abort!(403, "Your role cannot export customers.");
    }

    let customers = Customer::query()
        .filter(Customer::organization_id.eq(tenant.organization.id))
        .order_by(Customer::id.asc())
        .limit(5_000)
        .get()
        .await?;

    let mut csv = String::from("id,nome,razao_social,tipo,status,documento,email,telefone,tags\n");
    for c in customers {
        let cols = [
            c.id.to_string(),
            csv_safe_cell(&c.name),
            csv_safe_cell(c.legal_name.as_deref().unwrap_or("")),
            csv_safe_cell(&c.kind),
            csv_safe_cell(&c.status),
            csv_safe_cell(c.document.as_deref().unwrap_or("")),
            csv_safe_cell(c.email.as_deref().unwrap_or("")),
            csv_safe_cell(c.phone.as_deref().unwrap_or("")),
            csv_safe_cell(c.tags.as_deref().unwrap_or("")),
        ];
        csv.push_str(&cols.join(","));
        csv.push('\n');
    }

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "customer.exported_csv",
        "customer",
        None,
    )
    .await?;

    let mut response = Response::new(csv);
    response
        .headers_mut()
        .insert("content-type", "text/csv; charset=utf-8".parse().expect("valid header"));
    response.headers_mut().insert(
        "content-disposition",
        "attachment; filename=\"clientes-nexus.csv\""
            .parse()
            .expect("valid header"),
    );
    Ok(response)
}

/// Delete a customer of the active tenant (foreign ids are 404).
/// Refuses deletion if the customer has quotes or work orders (use archive instead).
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
        laravel::abort!(
            422,
            "Cannot delete a customer with existing quotes or work orders; archive instead."
        );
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

fn clean_opt(value: Option<&str>) -> Option<String> {
    value.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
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
    create!(CustomerContact {
        organization_id: tenant.organization.id,
        customer_id: customer.id,
        name: input.name.trim(),
        email: clean_opt(input.email.as_deref()),
        phone: clean_opt(input.phone.as_deref()),
        role: clean_opt(input.role.as_deref()),
    })
    .await?;
    Ok(Redirect::back())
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
    create!(ServiceLocation {
        organization_id: tenant.organization.id,
        customer_id: customer.id,
        label: input.label.trim(),
        address: input.address.trim(),
        city: clean_opt(input.city.as_deref()),
    })
    .await?;
    Ok(Redirect::back())
}
