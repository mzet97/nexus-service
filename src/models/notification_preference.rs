use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Per-user channel preferences per category (SPEC-011). Transactional
/// security notices ignore opt-outs at the producer (see actions::notify).
#[model]
pub struct NotificationPreference {
    /// Unique identifier.
    pub id: i64,
    /// User this record belongs to.
    pub user_id: i64,
    /// Category.
    pub category: String,
    #[default]
    /// In app.
    pub in_app: bool,
    #[default]
    /// Mail.
    pub mail: bool,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// User.
    pub user: BelongsTo<User>,
}
