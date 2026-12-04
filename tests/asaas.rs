#![cfg(feature = "pro")]
use laravel::http::client;
use laravel::testing::prelude::*;

use app::models::User;
use app::support::asaas::AsaasProvider;
use app::support::billing::Money;

#[test]
fn asaas_refuses_to_run_without_a_key() {
    // The test environment carries no ASAAS_API_KEY.
    assert!(AsaasProvider::from_env().is_err());
}

#[laravel::test]
async fn pix_charge_flows_through_the_provider_boundary(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("*/customers", json!({ "id": "cus_123", "name": "Maria Silva" }))
        .with("*/payments", json!({ "id": "pay_456", "status": "PENDING" }));

    let provider = AsaasProvider {
        base_url: "https://sandbox.asaas.com/api/v3".to_string(),
        api_key: "test-key".to_string(),
    };

    let charge = provider
        .create_pix_charge("Maria Silva", "maria@example.com", &Money::new(1999, "BRL"))
        .await?;

    assert_eq!(charge.id, "pay_456");
    assert_eq!(charge.status, "PENDING");

    Ok(())
}

#[laravel::test]
async fn pix_endpoint_refuses_without_configuration(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.post("/api/v1/billing/asaas/pix")
        .acting_as(&owner)
        .json(json!({
            "customer_name": "Maria Silva",
            "customer_email": "maria@example.com",
            "value_cents": 1999
        }))
        .await
        .assert_status(503);

    Ok(())
}
