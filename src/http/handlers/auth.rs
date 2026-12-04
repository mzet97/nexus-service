use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::models::User;
#[cfg(feature = "pro")]
use crate::workflows::onboard_user::OnboardUser;

#[laravel::input]
#[validate(anyone)]
/// Login form.
pub struct LoginForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    /// E-mail address.
    pub email: String,
    #[validate(required)]
    /// Hashed password (never stored or logged in plain text).
    pub password: Password,
    #[serde(default)]
    /// Remember.
    pub remember: bool,
}

#[laravel::input]
#[validate(anyone)]
/// Register form.
pub struct RegisterForm {
    #[validate(required, max_length(255))]
    /// Display name.
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    /// E-mail address.
    pub email: String,
    #[validate(required, password, confirmed)]
    /// Hashed password (never stored or logged in plain text).
    pub password: Password,
}

#[laravel::auth::page(login)]
/// Show login.
pub async fn show_login() -> Page {
    inertia::render("auth/Login", props! {})
}

/// Login.
pub async fn login(auth: Auth<User>, form: Valid<LoginForm>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

/// Show register.
pub async fn show_register() -> Page {
    inertia::render("auth/Register", props! {})
}

/// Register.
pub async fn register(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    form: Valid<RegisterForm>,
) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    verification.send_link(&user).await?;

    // Durable onboarding (SPEC-013, Pro): unique per user so duplicate
    // submissions never start a second run.
    #[cfg(feature = "pro")]
    OnboardUser { user_id: user.id }
        .start()
        .unique(format!("onboard.{}", user.id))
        .await?;

    Ok(redirect!(dashboard::show))
}

/// Logout.
pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
