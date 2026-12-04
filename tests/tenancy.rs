#![cfg(feature = "pro")]
use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::models::{Project, User};
use app::support::tenancy::TenantContext;

#[laravel::test]
async fn community_projects_are_backfilled_into_the_initial_organization(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let user = User::factory().create().await?;
    let project = create!(Project {
        name: "Community Project",
        user: &user,
    })
    .await?;
    assert!(project.organization_id.is_none());

    let organization = tenancy::ensure_initial_organization(&user).await?;

    let reloaded = Project::find_or_fail(project.id).await?;
    assert_eq!(reloaded.organization_id, Some(organization.id));

    // Idempotent: a second run returns the same organization.
    let again = tenancy::ensure_initial_organization(&user).await?;
    assert_eq!(again.id, organization.id);

    Ok(())
}

#[laravel::test]
async fn tenant_context_hides_other_tenants(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let owner = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    assert!(TenantContext::for_user(&owner, organization.id).await?.is_some());
    assert!(TenantContext::for_user(&outsider, organization.id).await?.is_none());

    Ok(())
}
