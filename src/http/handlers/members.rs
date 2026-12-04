use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::models::organization::roles;
use crate::models::{Organization, OrganizationMembership, User};
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
/// Change role.
pub struct ChangeRole {
    #[validate(required)]
    /// Role within the organization (owner/admin/billing/member/viewer).
    pub role: String,
}

#[laravel::input]
#[validate(authenticated)]
/// Transfer ownership.
pub struct TransferOwnership {
    /// User this record belongs to.
    pub user_id: i64,
}

async fn tenant(user: &User, organization: &Organization) -> laravel::Result<TenantContext> {
    match TenantContext::for_user(user, organization.id).await? {
        Some(tenant) => Ok(tenant),
        None => laravel::abort!(404),
    }
}

fn check_membership_org(membership: &OrganizationMembership, organization: &Organization) -> laravel::Result<()> {
    if membership.organization_id != organization.id {
        laravel::abort!(404);
    }

    Ok(())
}

async fn owner_count(organization_id: i64) -> laravel::Result<i64> {
    let count = OrganizationMembership::query()
        .filter(
            OrganizationMembership::organization_id.eq(organization_id) & OrganizationMembership::role.eq(roles::OWNER),
        )
        .count()
        .await?;

    Ok(count as i64)
}

/// An organization must never be left without a valid owner: the owner
/// membership cannot be demoted or removed while it is the only one.
async fn guard_not_last_owner(organization: &Organization, membership: &OrganizationMembership) -> laravel::Result<()> {
    if membership.role == roles::OWNER && owner_count(organization.id).await? <= 1 {
        laravel::abort!(422, "Transfer ownership before changing the last owner.");
    }

    Ok(())
}

/// Change role.
pub async fn change_role(
    user: Authenticated<User>,
    organization: Organization,
    membership: OrganizationMembership,
    Valid(input): Valid<ChangeRole>,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = tenant(&user, &organization).await?;
    if !tenant.can("members.manage") {
        laravel::abort!(403, "Your role cannot manage members.");
    }
    check_membership_org(&membership, &organization)?;

    if input.role == roles::OWNER {
        laravel::abort!(422, "Use ownership transfer to appoint a new owner.");
    }
    if !matches!(input.role.as_str(), "admin" | "billing" | "member" | "viewer") {
        laravel::abort!(422, "Invalid role.");
    }

    guard_not_last_owner(&organization, &membership).await?;

    let membership_id = membership.id;
    let mut membership = membership;
    update!(membership { role: &input.role }).await?;

    audit::record(
        Some(user.id),
        Some(organization.id),
        "member.role_changed",
        "organization_membership",
        Some(membership_id),
    )
    .await?;

    Ok(Json(json!({ "id": membership_id, "role": input.role })))
}

/// Remove.
pub async fn remove(
    user: Authenticated<User>,
    organization: Organization,
    membership: OrganizationMembership,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = tenant(&user, &organization).await?;
    let is_self = membership.user_id == user.id;
    if !tenant.can("members.manage") && !is_self {
        laravel::abort!(403, "Your role cannot manage members.");
    }
    check_membership_org(&membership, &organization)?;

    guard_not_last_owner(&organization, &membership).await?;

    let membership_id = membership.id;
    let membership = membership;
    membership.delete().await?;

    audit::record(
        Some(user.id),
        Some(organization.id),
        "member.removed",
        "organization_membership",
        Some(membership_id),
    )
    .await?;

    Ok(Json(json!({ "removed": membership_id })))
}

/// Transfer ownership.
pub async fn transfer_ownership(
    user: Authenticated<User>,
    organization: Organization,
    Valid(input): Valid<TransferOwnership>,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = tenant(&user, &organization).await?;
    if tenant.role != roles::OWNER {
        laravel::abort!(403, "Only the current owner can transfer ownership.");
    }

    // The new owner must already be a member of this organization.
    let target = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(organization.id) & OrganizationMembership::user_id.eq(input.user_id),
    )
    .await?;

    let Some(target) = target else {
        laravel::abort!(422, "The new owner must be a member of the organization.");
    };
    if target.user_id == user.id {
        laravel::abort!(422, "You already own this organization.");
    }

    let current = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(organization.id) & OrganizationMembership::user_id.eq(user.id),
    )
    .await?;

    // Swap roles and owner pointer together so the organization always
    // has exactly one valid owner membership matching `owner_id`.
    let mut target = target;
    update!(target { role: roles::OWNER }).await?;

    if let Some(current) = current {
        let mut current = current;
        update!(current { role: roles::ADMIN }).await?;
    }

    let organization_id = organization.id;
    let mut organization = organization;
    update!(organization {
        owner_id: input.user_id
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(organization_id),
        "organization.ownership_transferred",
        "organization",
        Some(organization_id),
    )
    .await?;

    Ok(Json(json!({
        "organization_id": organization_id,
        "owner_id": input.user_id,
    })))
}
