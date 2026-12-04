//! Stripe provider (SPEC-007): hosted Checkout + Customer Portal over
//! the framework HTTP client (form-encoded API). Secrets come only from
//! the environment and are never logged. The app never touches card
//! data; subscription state is driven by signed webhooks, never by
//! browser redirects.

use laravel::http::client;

use crate::support::billing::{Money, SubscriptionStatus};

/// Stripe provider.
pub struct StripeProvider {
    /// Secret key.
    pub secret_key: String,
    /// Base url.
    pub base_url: String,
}

/// Checkout session.
pub struct CheckoutSession {
    /// Unique identifier.
    pub id: String,
    /// Url.
    pub url: String,
}

impl StripeProvider {
    /// From env.
    pub fn from_env() -> Result<Self, String> {
        let secret_key =
            std::env::var("STRIPE_SECRET_KEY").map_err(|_| "STRIPE_SECRET_KEY is not configured".to_string())?;
        let base_url = std::env::var("STRIPE_BASE_URL").unwrap_or_else(|_| "https://api.stripe.com/v1".to_string());

        Ok(Self { secret_key, base_url })
    }

    fn auth(&self, request: client::PendingRequest) -> client::PendingRequest {
        request.header("authorization", format!("Bearer {}", self.secret_key))
    }

    /// Create customer.
    pub async fn create_customer(&self, email: &str, name: &str) -> laravel::Result<String> {
        let response = self
            .auth(client::post(format!("{}/customers", self.base_url)))
            .form([("email", email), ("name", name)])
            .await?;
        let body: serde_json::Value = response.json()?;

        Ok(body["id"].as_str().unwrap_or_default().to_string())
    }

    /// Hosted Checkout in subscription mode. Prices are created inline
    /// (price_data) so the demo catalog needs no pre-provisioned Stripe
    /// prices; production catalogs should map to real Price ids.
    pub async fn create_checkout_session(
        &self,
        customer_id: &str,
        plan_name: &str,
        price: &Money,
        success_url: &str,
        cancel_url: &str,
        organization_id: i64,
    ) -> laravel::Result<CheckoutSession> {
        let amount = price.minor_units.to_string();
        let response = self
            .auth(client::post(format!("{}/checkout/sessions", self.base_url)))
            .form([
                ("mode", "subscription"),
                ("customer", customer_id),
                ("success_url", success_url),
                ("cancel_url", cancel_url),
                ("line_items[0][quantity]", "1"),
                ("line_items[0][price_data][currency]", &price.currency.to_lowercase()),
                ("line_items[0][price_data][unit_amount]", &amount),
                ("line_items[0][price_data][recurring][interval]", "month"),
                ("line_items[0][price_data][product_data][name]", plan_name),
                ("metadata[organization_id]", &organization_id.to_string()),
                (
                    "subscription_data[metadata][organization_id]",
                    &organization_id.to_string(),
                ),
            ])
            .await?;
        let body: serde_json::Value = response.json()?;

        Ok(CheckoutSession {
            id: body["id"].as_str().unwrap_or_default().to_string(),
            url: body["url"].as_str().unwrap_or_default().to_string(),
        })
    }

    /// Create portal session.
    pub async fn create_portal_session(&self, customer_id: &str, return_url: &str) -> laravel::Result<String> {
        let response = self
            .auth(client::post(format!("{}/billing_portal/sessions", self.base_url)))
            .form([("customer", customer_id), ("return_url", return_url)])
            .await?;
        let body: serde_json::Value = response.json()?;

        Ok(body["url"].as_str().unwrap_or_default().to_string())
    }
}

/// Maps Stripe subscription statuses into the internal state machine
/// (SPEC-008) without losing the provider value (kept on the record).
pub fn map_stripe_status(stripe_status: &str) -> SubscriptionStatus {
    match stripe_status {
        "trialing" => SubscriptionStatus::Trialing,
        "active" => SubscriptionStatus::Active,
        "past_due" | "unpaid" => SubscriptionStatus::PastDue,
        "paused" => SubscriptionStatus::Paused,
        "canceled" | "incomplete_expired" => SubscriptionStatus::Canceled,
        _ => SubscriptionStatus::Expired,
    }
}

/// Checkout urls.
pub fn checkout_urls() -> (String, String) {
    let app_url = laravel::config().app.url.clone();
    (
        format!("{app_url}/dashboard?checkout=success"),
        format!("{app_url}/dashboard?checkout=cancelled"),
    )
}

/// Portal return url.
pub fn portal_return_url() -> String {
    let app_url = laravel::config().app.url.clone();
    format!("{app_url}/dashboard")
}
