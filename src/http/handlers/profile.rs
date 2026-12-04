use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{User, UserPreference};

#[laravel::input(fills = User)]
#[validate(authenticated)]
/// Edit profile.
pub struct EditProfile {
    #[validate(required, max_length(255))]
    /// Display name.
    pub name: String,
}

#[laravel::input]
#[validate(authenticated)]
/// Update password.
pub struct UpdatePassword {
    #[validate(required, current_password)]
    /// Current password.
    pub current_password: Password,
    #[validate(required, password, confirmed)]
    /// Hashed password (never stored or logged in plain text).
    pub password: Password,
}

/// Show.
pub async fn show(user: Authenticated<User>) -> Page {
    inertia::render("Profile", props! { "name" => &user.name, "email" => &user.email })
}

/// Update.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<EditProfile>,
) -> laravel::Result<Redirect> {
    let mut user = user;
    update!(user { name: &input.name }).await?;

    Ok(Redirect::back().with("status", "Profile updated."))
}

/// Update password.
pub async fn update_password(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back().with("status", "Password updated."))
}

#[laravel::input]
#[validate(authenticated)]
/// Update locale.
pub struct UpdateLocale {
    #[validate(required)]
    /// Locale.
    pub locale: String,
    /// Timezone.
    pub timezone: Option<String>,
}

/// Update locale.
pub async fn update_locale(
    user: Authenticated<User>,
    Valid(input): Valid<UpdateLocale>,
) -> laravel::Result<Json<serde_json::Value>> {
    if !UserPreference::is_supported_locale(&input.locale) {
        laravel::abort!(422, "Unsupported locale.");
    }

    let timezone = input.timezone.clone().unwrap_or_else(|| "UTC".to_string());

    let existing = UserPreference::first_where(UserPreference::user_id.eq(user.id)).await?;
    let preference = match existing {
        Some(mut preference) => {
            update!(preference {
                locale: &input.locale,
                timezone: &timezone,
            })
            .await?;
            preference
        }
        None => {
            laravel::model::create!(UserPreference {
                user: &*user,
                locale: &input.locale,
                timezone: &timezone,
            })
            .await?
        }
    };

    Ok(Json(serde_json::json!({
        "locale": preference.locale,
        "timezone": preference.timezone,
    })))
}

/// Locale for.
pub async fn locale_for(user: &User) -> String {
    UserPreference::first_where(UserPreference::user_id.eq(user.id))
        .await
        .ok()
        .flatten()
        .map(|pref| pref.locale)
        .unwrap_or_else(|| "en-US".to_string())
}
