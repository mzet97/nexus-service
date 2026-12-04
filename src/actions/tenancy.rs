use laravel::model::{create, update};

use crate::models::organization::roles;
use crate::models::{Organization, OrganizationMembership, Project, User};

/// Community → Pro upgrade for one user (SPEC-001 FR-005).
///
/// Idempotent: returns the existing membership organization when present.
/// Otherwise creates the initial organization owned by the user, grants the
/// owner membership, and backfills the user's Community projects into it.
/// No data is deleted; rollback is a new forward migration/procedure.
pub async fn ensure_initial_organization(user: &User) -> laravel::Result<Organization> {
    if let Some(membership) = OrganizationMembership::first_where(OrganizationMembership::user_id.eq(user.id)).await?
        && let Some(organization) = Organization::find(membership.organization_id).await?
    {
        return Ok(organization);
    }

    let organization = create!(Organization {
        name: format!("{}'s Organization", user.name),
        slug: format!("user-{}", user.id),
        owner: user,
    })
    .await?;

    create!(OrganizationMembership {
        organization: &organization,
        user: user,
        role: roles::OWNER,
    })
    .await?;

    let projects = Project::query()
        .filter(Project::user_id.eq(user.id) & Project::organization_id.is_null())
        .get()
        .await?;

    for project in projects {
        let mut project = project;
        update!(project {
            organization_id: Some(organization.id)
        })
        .await?;
    }

    Ok(organization)
}
