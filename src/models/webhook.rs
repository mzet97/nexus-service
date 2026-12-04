use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Organization, User};

#[model]
/// Webhook endpoint.
pub struct WebhookEndpoint {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// User this record belongs to.
    pub user_id: i64,
    /// Url.
    pub url: String,
    #[serde(skip)]
    /// Secret.
    pub secret: String,
    /// Events.
    pub events: Option<String>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// Organization.
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    /// User.
    pub user: BelongsTo<User>,
}

impl WebhookEndpoint {
    /// Subscribes to.
    pub fn subscribes_to(&self, event: &str) -> bool {
        match &self.events {
            None => true,
            Some(events) => events.split(',').any(|e| e.trim() == event || e.trim() == "*"),
        }
    }
}

#[model]
/// Webhook delivery.
pub struct WebhookDelivery {
    /// Unique identifier.
    pub id: i64,
    /// Webhook endpoint id.
    pub webhook_endpoint_id: i64,
    /// Event.
    pub event: String,
    #[serde(skip)]
    /// Payload.
    pub payload: String,
    #[default]
    /// Current lifecycle status.
    pub status: String,
    #[default]
    /// Attempts.
    pub attempts: i32,
    /// Response code.
    pub response_code: Option<i32>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// Webhook endpoint.
    pub webhook_endpoint: BelongsTo<WebhookEndpoint>,
}
