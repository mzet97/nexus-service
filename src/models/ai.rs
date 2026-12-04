use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Organization, User};

/// Per-organization AI provider configuration (SPEC-023 BYOK).
/// The key is stored AES-256 encrypted and never serialized.
#[model]
pub struct AiProviderConfig {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    #[default]
    /// Provider.
    pub provider: String,
    /// Model.
    pub model: Option<String>,
    #[serde(skip)]
    /// Api key encrypted.
    pub api_key_encrypted: Option<String>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// Organization.
    pub organization: BelongsTo<Organization>,
}

#[model]
/// Ai conversation.
pub struct AiConversation {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// User this record belongs to.
    pub user_id: i64,
    /// Title.
    pub title: String,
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
    #[has_many]
    /// Messages.
    pub messages: HasMany<AiMessage>,
}

#[model]
/// Ai message.
pub struct AiMessage {
    /// Unique identifier.
    pub id: i64,
    /// Ai conversation id.
    pub ai_conversation_id: i64,
    /// Role within the organization (owner/admin/billing/member/viewer).
    pub role: String,
    /// Content.
    pub content: String,
    #[default]
    /// Tokens.
    pub tokens: i64,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// Ai conversation.
    pub ai_conversation: BelongsTo<AiConversation>,
}
