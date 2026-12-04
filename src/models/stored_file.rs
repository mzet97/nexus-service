use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Organization, User};

/// A tenant-owned file (SPEC-014). Private by default: the storage key is
/// namespaced per tenant and is never an authorization mechanism by itself.
#[model(table = "files")]
pub struct StoredFile {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// User this record belongs to.
    pub user_id: i64,
    /// Display name.
    pub name: String,
    #[serde(skip)]
    /// Storage key.
    pub storage_key: String,
    #[default]
    /// Size bytes.
    pub size_bytes: i64,
    /// Content type.
    pub content_type: Option<String>,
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
