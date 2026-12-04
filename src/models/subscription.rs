use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Organization;

/// Persisted subscription (SPEC-008). Provider states are mapped into the
/// internal status machine; raw provider ids are kept for reconciliation.
#[model]
pub struct Subscription {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Plan slug.
    pub plan_slug: String,
    #[default]
    /// Current lifecycle status.
    pub status: String,
    #[default]
    /// Provider.
    pub provider: String,
    /// Provider customer id.
    pub provider_customer_id: Option<String>,
    /// Provider subscription id.
    pub provider_subscription_id: Option<String>,
    /// Current period end.
    pub current_period_end: Option<Timestamp>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// Organization.
    pub organization: BelongsTo<Organization>,
}
