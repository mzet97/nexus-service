use laravel::model::model;
use laravel::time::Timestamp;

/// Append-only audit trail (SPEC-015 slice). Never stores secrets,
/// passwords, tokens, or unnecessary financial/personal data.
#[model]
pub struct AuditLog {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: Option<i64>,
    /// User this record belongs to.
    pub user_id: Option<i64>,
    /// Action.
    pub action: String,
    /// Resource type.
    pub resource_type: String,
    /// Resource id.
    pub resource_id: Option<i64>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,
}
