#![cfg(feature = "pro")]
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use app::models::{OrganizationMembership, User};
use app::workflows::onboard_user::OnboardUser;

#[laravel::test]
async fn onboarding_provisions_an_organization_then_sleeps(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let run = app.workflow(OnboardUser { user_id: user.id }).await;

    run.assert_step_ran("provision initial organization");
    run.assert_sleeping();

    let memberships = OrganizationMembership::query()
        .filter(OrganizationMembership::user_id.eq(user.id))
        .get()
        .await?;
    assert_eq!(memberships.len(), 1);
    assert_eq!(memberships[0].role, "owner");

    app.travel(3.days());
    run.advance().await;

    run.assert_step_ran("count projects");
    run.assert_step_ran("flag getting-started tips");
    run.assert_completed();

    Ok(())
}
