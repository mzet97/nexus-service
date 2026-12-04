use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Organization;

/// One metered consumption event (SPEC-009). The unique idempotency key
/// makes retries safe; counters are the period aggregates.
#[model]
pub struct UsageRecord {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Metric.
    pub metric: String,
    #[default]
    /// Amount.
    pub amount: i64,
    /// Period.
    pub period: String,
    #[serde(skip)]
    /// Idempotency key.
    pub idempotency_key: String,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// Organization.
    pub organization: BelongsTo<Organization>,
}

#[model]
/// Usage counter.
pub struct UsageCounter {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Metric.
    pub metric: String,
    /// Period.
    pub period: String,
    #[default]
    /// Used.
    pub used: i64,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// Organization.
    pub organization: BelongsTo<Organization>,
}
