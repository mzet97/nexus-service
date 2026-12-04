use laravel::model::{BelongsTo, model};
use laravel::time::{Dates, Timestamp};

use crate::models::{Organization, User};

/// A revocable, optionally expiring API key bound to a user and tenant
/// (SPEC-017). `token_hash` never leaves the server.
#[model]
pub struct ApiKey {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// User this record belongs to.
    pub user_id: i64,
    /// Display name.
    pub name: String,
    #[serde(skip)]
    /// Token hash.
    pub token_hash: String,
    /// Scopes.
    pub scopes: Option<String>,
    /// Expires at.
    pub expires_at: Option<Timestamp>,
    /// Last used at.
    pub last_used_at: Option<Timestamp>,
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

impl ApiKey {
    /// Is expired.
    pub fn is_expired(&self) -> bool {
        self.expires_at.is_some_and(|at| at.is_past())
    }

    /// Allows.
    pub fn allows(&self, scope: &str) -> bool {
        match &self.scopes {
            None => true,
            Some(scopes) => scopes.split(',').any(|s| s.trim() == scope || s.trim() == "*"),
        }
    }
}
