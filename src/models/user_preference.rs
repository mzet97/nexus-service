use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Per-user locale and timezone (SPEC-024). Locale defaults to en-US;
/// timestamps stay UTC in storage and format per locale at the edge.
#[model]
pub struct UserPreference {
    /// Unique identifier.
    pub id: i64,
    /// User this record belongs to.
    pub user_id: i64,
    #[default]
    /// Locale.
    pub locale: String,
    #[default]
    /// Timezone.
    pub timezone: String,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// User.
    pub user: BelongsTo<User>,
}

impl UserPreference {
    /// Is supported locale.
    pub fn is_supported_locale(locale: &str) -> bool {
        matches!(locale, "en-US" | "pt-BR" | "es-ES")
    }
}
