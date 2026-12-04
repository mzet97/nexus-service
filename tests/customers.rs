#![cfg(feature = "pro")]

use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::models::{Customer, Organization, User};

#[laravel::test]
async fn customers_are_tenant_scoped_and_foreign_ones_are_hidden(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    let mine = create!(Customer {
        name: "My Customer",
        organization_id: organization.id,
    })
    .await?;

    let foreign_org = create!(Organization {
        name: "Foreign Org",
        slug: "foreign-org",
        owner: User::factory(),
    })
    .await?;
    let foreign = create!(Customer {
        name: "Foreign Customer",
        organization_id: foreign_org.id,
    })
    .await?;

    let customers = Customer::query()
        .filter(Customer::organization_id.eq(organization.id))
        .get()
        .await?;
    assert!(customers.iter().any(|c| c.id == mine.id));
    assert!(!customers.iter().any(|c| c.id == foreign.id));

    app.get("/customers").acting_as(&owner).await.assert_ok();

    // Foreign customers are invisible: 404, never 403, never data.
    app.delete(format!("/customers/{}", foreign.id))
        .acting_as(&owner)
        .await
        .assert_not_found();
    assert!(Customer::find(foreign.id).await?.is_some());

    // Creating through the UI path stores inside the tenant.
    app.post("/customers")
        .acting_as(&owner)
        .form([("name", "Second Customer"), ("kind", "individual")])
        .await
        .assert_redirect();
    let stored = Customer::query()
        .filter(Customer::organization_id.eq(organization.id) & Customer::name.eq("Second Customer"))
        .get()
        .await?;
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].kind, "individual");

    Ok(())
}
