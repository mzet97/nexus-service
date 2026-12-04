#![cfg(feature = "pro")]
use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::models::{Organization, OrganizationMembership, User};
use app::support::tenancy::TenantContext;

#[laravel::test]
async fn active_context_honors_session_org_only_with_membership(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let user = User::factory().create().await?;
    let initial = tenancy::ensure_initial_organization(&user).await?;

    let second = create!(Organization {
        name: "Second Co",
        slug: "second-co",
        owner: &user,
    })
    .await?;
    create!(OrganizationMembership {
        organization: &second,
        user: &user,
        role: "admin",
    })
    .await?;

    // Member of both: session choice wins.
    let active = TenantContext::active_for_user(&user, Some(second.id)).await?;
    assert_eq!(active.organization.id, second.id);
    assert_eq!(active.role, "admin");

    // Not a member (foreign id): falls back to the initial organization.
    let outsider = User::factory().create().await?;
    let foreign = tenancy::ensure_initial_organization(&outsider).await?;
    let fallback = TenantContext::active_for_user(&user, Some(foreign.id)).await?;
    assert_eq!(fallback.organization.id, initial.id);

    Ok(())
}

#[laravel::test]
async fn switching_to_a_foreign_organization_is_hidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let foreign = tenancy::ensure_initial_organization(&outsider).await?;

    app.post(format!("/organizations/{}/switch", foreign.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn members_can_switch_organizations(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&user).await?;

    app.post(format!("/organizations/{}/switch", organization.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}
