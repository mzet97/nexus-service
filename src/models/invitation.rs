use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Organization;

#[model]
/// Organization invitation.
pub struct OrganizationInvitation {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// E-mail address.
    pub email: String,
    #[default]
    /// Role within the organization (owner/admin/billing/member/viewer).
    pub role: String,
    #[serde(skip)]
    /// Token hash.
    pub token_hash: String,
    /// Expires at.
    pub expires_at: Timestamp,
    /// Accepted at.
    pub accepted_at: Option<Timestamp>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// Organization.
    pub organization: BelongsTo<Organization>,
}
