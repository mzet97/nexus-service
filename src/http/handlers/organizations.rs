use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::actions::audit;
use crate::http::handlers::dashboard;
use crate::models::organization::roles;
use crate::models::{Organization, OrganizationMembership, User};
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
/// New organization.
pub struct NewOrganization {
    #[validate(required, max_length(255))]
    /// Display name.
    pub name: String,
}

/// A c t i v e  o r g a n i z a t i o n  k e y.
pub const ACTIVE_ORGANIZATION_KEY: &str = "active_organization_id";

/// Switch.
pub async fn switch(
    user: Authenticated<User>,
    organization: Organization,
    session: Session,
) -> laravel::Result<Redirect> {
    // Membership is the only proof accepted; foreign tenants stay hidden.
    if crate::support::tenancy::TenantContext::for_user(&user, organization.id)
        .await?
        .is_none()
    {
        laravel::abort!(404);
    }

    session.put(ACTIVE_ORGANIZATION_KEY, organization.id);

    audit::record(
        Some(user.id),
        Some(organization.id),
        "organization.switched",
        "organization",
        Some(organization.id),
    )
    .await?;

    Ok(Redirect::route(dashboard::show, ()))
}

/// Index.
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let memberships = OrganizationMembership::query()
        .filter(OrganizationMembership::user_id.eq(user.id))
        .order_by(OrganizationMembership::id.asc())
        .get()
        .await?;

    // Only organizations the user belongs to — never list other tenants.
    let organization_ids: Vec<i64> = memberships.iter().map(|m| m.organization_id).collect();
    let organizations = Organization::query()
        .filter(Organization::id.is_in(organization_ids))
        .order_by(Organization::id.asc())
        .get()
        .await?;

    let active_organization_id: Option<i64> = session.get(ACTIVE_ORGANIZATION_KEY);

    Ok(inertia::render(
        "Organizations/Index",
        props! { memberships, organizations, active_organization_id, "locale" => crate::http::handlers::profile::locale_for(&user).await },
    ))
}

/// Store.
pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewOrganization>) -> laravel::Result<Redirect> {
    let slug = format!("{}-{}", input.name.slug(), laravel::str::random(6).to_lowercase());

    let organization = create!(Organization {
        name: &input.name,
        slug: slug,
        owner: &*user,
    })
    .await?;

    create!(OrganizationMembership {
        organization: &organization,
        user: &*user,
        role: roles::OWNER,
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(organization.id),
        "organization.created",
        "organization",
        Some(organization.id),
    )
    .await?;

    Ok(Redirect::route(index, ()))
}

/// Request deletion.
pub async fn request_deletion(
    user: Authenticated<User>,
    organization: Organization,
) -> laravel::Result<Json<serde_json::Value>> {
    let Some(tenant) = TenantContext::for_user(&user, organization.id).await? else {
        laravel::abort!(404);
    };
    if tenant.role != crate::models::organization::roles::OWNER {
        laravel::abort!(403, "Only the owner can delete the organization.");
    }

    let organization_id = organization.id;
    let mut organization = organization;
    laravel::model::update!(organization {
        deletion_requested_at: Some(laravel::now().timestamp())
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(organization_id),
        "organization.deletion_requested",
        "organization",
        Some(organization_id),
    )
    .await?;

    crate::workflows::delete_organization::DeleteOrganization { organization_id }
        .start()
        .unique(format!("delete-org.{organization_id}"))
        .await?;

    Ok(Json(serde_json::json!({
        "organization_id": organization_id,
        "grace_days": 7,
    })))
}

/// Export data.
pub async fn export_data(
    user: Authenticated<User>,
    organization: Organization,
) -> laravel::Result<Json<serde_json::Value>> {
    let Some(_tenant) = TenantContext::for_user(&user, organization.id).await? else {
        laravel::abort!(404);
    };

    crate::workflows::export_organization_data::ExportOrganizationData {
        organization_id: organization.id,
        user_id: user.id,
    }
    .start()
    .await?;

    Ok(Json(serde_json::json!({
        "organization_id": organization.id,
        "status": "export_started",
    })))
}
