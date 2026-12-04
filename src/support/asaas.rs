//! Asaas provider (SPEC-007 T-005, optional Brazil integration).
//!
//! Talks to the Asaas API over the framework HTTP client. Base URL comes
//! from `ASAAS_BASE_URL` (sandbox: https://sandbox.asaas.com/api/v3) and
//! the key from `ASAAS_API_KEY`; without a key the provider refuses to
//! run instead of pretending. Amounts stay integer minor units in our
//! domain and convert to Asaas decimal strings at the boundary only.

use laravel::http::client;
use serde_json::json;

use crate::support::billing::Money;

/// Asaas provider.
pub struct AsaasProvider {
    /// Base url.
    pub base_url: String,
    /// Api key.
    pub api_key: String,
}

/// Pix charge.
pub struct PixCharge {
    /// Unique identifier.
    pub id: String,
    /// Current lifecycle status.
    pub status: String,
}

impl AsaasProvider {
    /// From env.
    pub fn from_env() -> Result<Self, String> {
        let api_key = std::env::var("ASAAS_API_KEY").map_err(|_| "ASAAS_API_KEY is not configured".to_string())?;
        let base_url =
            std::env::var("ASAAS_BASE_URL").unwrap_or_else(|_| "https://sandbox.asaas.com/api/v3".to_string());

        Ok(Self { base_url, api_key })
    }

    /// Creates (or reuses) a customer, then a Pix charge for `value`.
    pub async fn create_pix_charge(
        &self,
        customer_name: &str,
        customer_email: &str,
        value: &Money,
    ) -> laravel::Result<PixCharge> {
        let customer = client::post(format!("{}/customers", self.base_url))
            .header("access_token", &self.api_key)
            .json(json!({ "name": customer_name, "email": customer_email }))
            .await?;
        let customer: serde_json::Value = customer.json()?;
        let customer_id = customer["id"].as_str().unwrap_or_default().to_string();

        // Boundary conversion: minor units -> decimal string (never float math).
        let decimal = format!("{}.{:02}", value.minor_units / 100, (value.minor_units % 100).abs());

        let charge = client::post(format!("{}/payments", self.base_url))
            .header("access_token", &self.api_key)
            .json(json!({
                "customer": customer_id,
                "billingType": "PIX",
                "value": decimal,
                "dueDate": laravel::time::today().to_string(),
            }))
            .await?;
        let charge: serde_json::Value = charge.json()?;

        Ok(PixCharge {
            id: charge["id"].as_str().unwrap_or_default().to_string(),
            status: charge["status"].as_str().unwrap_or_default().to_string(),
        })
    }
}
