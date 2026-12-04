#![cfg(feature = "pro")]
use laravel::testing::prelude::*;

use app::actions::{metering, tenancy};
use app::models::User;

#[laravel::test]
async fn consumption_is_idempotent_per_key(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    assert!(metering::consume(organization.id, "api.requests.monthly", 1, "key-1").await?);
    // Same key retried: recorded once, not double-counted.
    assert!(!metering::consume(organization.id, "api.requests.monthly", 1, "key-1").await?);
    assert!(metering::consume(organization.id, "api.requests.monthly", 1, "key-2").await?);

    let used = metering::used_in_period(organization.id, "api.requests.monthly", &metering::current_period()).await?;
    assert_eq!(used, 2);

    Ok(())
}

#[laravel::test]
async fn counters_are_isolated_per_tenant(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let a = User::factory().create().await?;
    let b = User::factory().create().await?;
    let org_a = tenancy::ensure_initial_organization(&a).await?;
    let org_b = tenancy::ensure_initial_organization(&b).await?;

    metering::consume(org_a.id, "api.requests.monthly", 5, "a-1").await?;

    let period = metering::current_period();
    assert_eq!(
        metering::used_in_period(org_a.id, "api.requests.monthly", &period).await?,
        5
    );
    assert_eq!(
        metering::used_in_period(org_b.id, "api.requests.monthly", &period).await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn concurrent_consumption_cannot_jointly_exceed_the_limit(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    let org_id = organization.id;

    // Free plan allows 1000 api.requests.monthly; two concurrent 600-unit
    // consumptions must serialize: exactly one succeeds.
    let first =
        laravel::task::spawn(async move { metering::consume(org_id, "api.requests.monthly", 600, "race-1").await });
    let second =
        laravel::task::spawn(async move { metering::consume(org_id, "api.requests.monthly", 600, "race-2").await });

    let results = [first.await.unwrap(), second.await.unwrap()];
    let succeeded = results.iter().filter(|r| matches!(r, Ok(true))).count();
    assert_eq!(succeeded, 1);

    let used = metering::used_in_period(org_id, "api.requests.monthly", &metering::current_period()).await?;
    assert_eq!(used, 600);

    Ok(())
}
