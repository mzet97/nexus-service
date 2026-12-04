use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// In-app notification (SPEC-011). Strictly per-user: listing and
/// read-marking always scope by the authenticated user.
#[model(table = "app_notifications")]
pub struct AppNotification {
    /// Unique identifier.
    pub id: i64,
    /// User this record belongs to.
    pub user_id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: Option<i64>,
    /// Title.
    pub title: String,
    /// Body.
    pub body: Option<String>,
    /// Read at.
    pub read_at: Option<Timestamp>,
    #[default]
    /// Category.
    pub category: String,
    /// Dedupe key.
    pub dedupe_key: Option<String>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// User.
    pub user: BelongsTo<User>,
}
