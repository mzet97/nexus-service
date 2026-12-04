#![cfg(feature = "pro")]
use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::models::{Organization, OrganizationMembership, User};

async fn add_member(org: &Organization, user: &User, role: &str) -> OrganizationMembership {
    create!(OrganizationMembership {
        organization: org,
        user: user,
        role: role,
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn owners_can_change_roles_and_remove_members(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    let membership = add_member(&organization, &member, "member").await;

    app.patch(format!(
        "/api/v1/organizations/{}/members/{}/role",
        organization.id, membership.id
    ))
    .acting_as(&owner)
    .json(json!({ "role": "admin" }))
    .await
    .assert_ok()
    .assert_json(json!({ "role": "admin" }));

    app.delete(format!(
        "/api/v1/organizations/{}/members/{}",
        organization.id, membership.id
    ))
    .acting_as(&owner)
    .await
    .assert_ok();

    assert!(OrganizationMembership::find(membership.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn plain_members_cannot_manage_members(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let target = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    add_member(&organization, &member, "member").await;
    let target_membership = add_member(&organization, &target, "member").await;

    app.patch(format!(
        "/api/v1/organizations/{}/members/{}/role",
        organization.id, target_membership.id
    ))
    .acting_as(&member)
    .json(json!({ "role": "admin" }))
    .await
    .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_last_owner_cannot_be_demoted_or_removed(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    let owner_membership = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(organization.id) & OrganizationMembership::user_id.eq(owner.id),
    )
    .await?
    .unwrap();

    app.patch(format!(
        "/api/v1/organizations/{}/members/{}/role",
        organization.id, owner_membership.id
    ))
    .acting_as(&owner)
    .json(json!({ "role": "member" }))
    .await
    .assert_unprocessable();

    app.delete(format!(
        "/api/v1/organizations/{}/members/{}",
        organization.id, owner_membership.id
    ))
    .acting_as(&owner)
    .await
    .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn ownership_transfer_swaps_roles_and_pointer(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    add_member(&organization, &member, "member").await;

    // Non-owner cannot transfer.
    app.post(format!("/api/v1/organizations/{}/transfer-ownership", organization.id))
        .acting_as(&member)
        .json(json!({ "user_id": member.id }))
        .await
        .assert_forbidden();

    app.post(format!("/api/v1/organizations/{}/transfer-ownership", organization.id))
        .acting_as(&owner)
        .json(json!({ "user_id": member.id }))
        .await
        .assert_ok()
        .assert_json(json!({ "owner_id": member.id }));

    let reloaded = Organization::find_or_fail(organization.id).await?;
    assert_eq!(reloaded.owner_id, member.id);

    let new_owner = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(organization.id) & OrganizationMembership::user_id.eq(member.id),
    )
    .await?
    .unwrap();
    assert_eq!(new_owner.role, "owner");

    let old_owner = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(organization.id) & OrganizationMembership::user_id.eq(owner.id),
    )
    .await?
    .unwrap();
    assert_eq!(old_owner.role, "admin");

    Ok(())
}

#[laravel::test]
async fn memberships_of_other_tenants_are_hidden(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let member = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    let membership = add_member(&organization, &member, "member").await;
    let foreign = tenancy::ensure_initial_organization(&outsider).await?;

    // Membership addressed under a foreign organization id: hidden.
    app.patch(format!(
        "/api/v1/organizations/{}/members/{}/role",
        foreign.id, membership.id
    ))
    .acting_as(&outsider)
    .json(json!({ "role": "admin" }))
    .await
    .assert_not_found();

    Ok(())
}
