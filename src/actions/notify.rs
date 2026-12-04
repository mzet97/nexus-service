use laravel::model::create;

use crate::models::{AppNotification, NotificationPreference};

/// Categories whose delivery cannot be muted (security-critical).
pub const TRANSACTIONAL: &str = "transactional";

/// Preference.
pub async fn preference(user_id: i64, category: &str) -> laravel::Result<Option<NotificationPreference>> {
    NotificationPreference::first_where(
        NotificationPreference::user_id.eq(user_id) & NotificationPreference::category.eq(category),
    )
    .await
}

/// Records an in-app notification for one user, honoring channel
/// preferences (except transactional) and dedupe keys. Returns true
/// when a notification was actually recorded.
pub async fn notify_user(user_id: i64, organization_id: Option<i64>, title: &str, body: &str) -> laravel::Result<bool> {
    notify_categorized(user_id, organization_id, "operational", title, body, None).await
}

/// Notify categorized.
pub async fn notify_categorized(
    user_id: i64,
    organization_id: Option<i64>,
    category: &str,
    title: &str,
    body: &str,
    dedupe_key: Option<&str>,
) -> laravel::Result<bool> {
    if category != TRANSACTIONAL
        && let Some(pref) = preference(user_id, category).await?
        && !pref.in_app
    {
        return Ok(false);
    }

    if let Some(key) = dedupe_key
        && AppNotification::first_where(AppNotification::user_id.eq(user_id) & AppNotification::dedupe_key.eq(key))
            .await?
            .is_some()
    {
        return Ok(false);
    }

    create!(AppNotification {
        user_id,
        organization_id,
        title,
        body: Some(body.to_string()),
        category,
        dedupe_key,
    })
    .await?;

    Ok(true)
}
