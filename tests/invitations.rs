#![cfg(feature = "pro")]
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::models::{OrganizationMembership, User};

async fn invite(app: &Application, owner: &User, org_id: i64, email: &str) -> String {
    let response = app
        .post(format!("/api/v1/organizations/{org_id}/invitations"))
        .acting_as(owner)
        .json(json!({ "email": email, "role": "member" }))
        .await;
    response.assert_ok();
    response.json()["token"]
        .as_str()
        .expect("token returned once")
        .to_string()
}

#[laravel::test]
async fn invited_user_can_accept_and_join(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitee = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    let token = invite(&app, &owner, organization.id, &invitee.email).await;

    app.post(format!("/invitations/{token}/accept"))
        .acting_as(&invitee)
        .await
        .assert_ok();

    let membership = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(organization.id) & OrganizationMembership::user_id.eq(invitee.id),
    )
    .await?;
    assert!(membership.is_some());

    // Second accept: token already used -> hidden.
    app.post(format!("/invitations/{token}/accept"))
        .acting_as(&invitee)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn invitation_for_another_email_is_forbidden(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    let token = invite(&app, &owner, organization.id, "someone-else@example.com").await;

    app.post(format!("/invitations/{token}/accept"))
        .acting_as(&stranger)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn unknown_tokens_are_hidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/invitations/not-a-real-token/accept")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}
