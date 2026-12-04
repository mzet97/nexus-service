use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{AppNotification, NotificationPreference, User};

/// Index.
pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let notifications = AppNotification::query()
        .filter(AppNotification::user_id.eq(user.id))
        .order_by(AppNotification::id.desc())
        .limit(50)
        .get()
        .await?;

    let unread = AppNotification::query()
        .filter(AppNotification::user_id.eq(user.id) & AppNotification::read_at.is_null())
        .count()
        .await?;

    Ok(Json(json!({
        "notifications": notifications,
        "unread": unread,
    })))
}

/// Mark read.
pub async fn mark_read(
    user: Authenticated<User>,
    notification: AppNotification,
) -> laravel::Result<Json<serde_json::Value>> {
    // Another user's notification is hidden, never disclosed.
    if notification.user_id != user.id {
        laravel::abort!(404);
    }

    let notification_id = notification.id;
    let mut notification = notification;
    if notification.read_at.is_none() {
        update!(notification {
            read_at: Some(laravel::now().timestamp())
        })
        .await?;
    }

    Ok(Json(json!({ "read": notification_id })))
}

#[laravel::input]
#[validate(authenticated)]
/// Update preference.
pub struct UpdatePreference {
    #[validate(required)]
    /// Category.
    pub category: String,
    /// In app.
    pub in_app: bool,
    /// Mail.
    pub mail: bool,
}

/// Preferences.
pub async fn preferences(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let prefs = NotificationPreference::query()
        .filter(NotificationPreference::user_id.eq(user.id))
        .order_by(NotificationPreference::category.asc())
        .get()
        .await?;

    Ok(Json(json!({ "preferences": prefs })))
}

/// Update preference.
pub async fn update_preference(
    user: Authenticated<User>,
    Valid(input): Valid<UpdatePreference>,
) -> laravel::Result<Json<serde_json::Value>> {
    if !matches!(input.category.as_str(), "operational" | "transactional" | "promotional") {
        laravel::abort!(422, "Unknown notification category.");
    }

    let existing = NotificationPreference::first_where(
        NotificationPreference::user_id.eq(user.id) & NotificationPreference::category.eq(input.category.clone()),
    )
    .await?;

    let preference = match existing {
        Some(mut pref) => {
            laravel::model::update!(pref {
                in_app: input.in_app,
                mail: input.mail,
            })
            .await?;
            pref
        }
        None => {
            laravel::model::create!(NotificationPreference {
                user: &*user,
                category: &input.category,
                in_app: input.in_app,
                mail: input.mail,
            })
            .await?
        }
    };

    Ok(Json(json!({
        "category": preference.category,
        "in_app": preference.in_app,
        "mail": preference.mail,
    })))
}

// ---- Web page ----

/// Web page.
pub async fn web_page(user: Authenticated<User>) -> laravel::Result<laravel::inertia::Page> {
    let notifications = AppNotification::query()
        .filter(AppNotification::user_id.eq(user.id))
        .order_by(AppNotification::id.desc())
        .limit(50)
        .get()
        .await?;
    let unread = AppNotification::query()
        .filter(AppNotification::user_id.eq(user.id) & AppNotification::read_at.is_null())
        .count()
        .await?;

    Ok(inertia::render("Notifications/Index", props! { notifications, unread }))
}

/// Web mark read.
pub async fn web_mark_read(user: Authenticated<User>, notification: AppNotification) -> laravel::Result<Redirect> {
    if notification.user_id != user.id {
        laravel::abort!(404);
    }

    let mut notification = notification;
    if notification.read_at.is_none() {
        update!(notification {
            read_at: Some(laravel::now().timestamp())
        })
        .await?;
    }

    Ok(Redirect::back())
}
