use laravel::model::model;
use laravel::time::Timestamp;

/// A received provider webhook, deduplicated by (provider, event_id).
/// The payload is kept for reconciliation; it must never contain card
/// data (providers never send it) and is excluded from API responses.
#[model]
pub struct IncomingWebhookEvent {
    /// Unique identifier.
    pub id: i64,
    /// Provider.
    pub provider: String,
    /// Event id.
    pub event_id: String,
    /// Event type.
    pub event_type: String,
    #[serde(skip)]
    /// Payload.
    pub payload: String,
    /// Processed at.
    pub processed_at: Option<Timestamp>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,
}
