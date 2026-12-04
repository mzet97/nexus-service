use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::auth;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
/// Forgot password.
pub struct ForgotPassword {
    #[validate(required, email)]
    /// E-mail address.
    pub email: String,
}

#[laravel::input]
#[validate(anyone)]
/// Reset password.
pub struct ResetPassword {
    #[validate(required)]
    /// Token.
    pub token: String,
    #[validate(required, email)]
    /// E-mail address.
    pub email: String,
    #[validate(required, password, confirmed)]
    /// Hashed password (never stored or logged in plain text).
    pub password: Password,
}

#[laravel::query]
/// Reset link.
pub struct ResetLink {
    #[serde(default)]
    /// E-mail address.
    pub email: String,
}

/// Show forgot password.
pub async fn show_forgot_password() -> Page {
    inertia::render("auth/ForgotPassword", props! {})
}

/// Send reset link.
pub async fn send_reset_link(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPassword>,
) -> laravel::Result<Redirect> {
    // Identical response whether or not the account exists (no enumeration).
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with("status", "If that email has an account, we've sent it a reset link."))
}

#[laravel::auth::page(reset_password)]
/// Show reset password.
pub async fn show_reset_password(Params(token): Params<String>, Query(link): Query<ResetLink>) -> Page {
    inertia::render("auth/ResetPassword", props! { token, "email" => link.email })
}

/// Reset password.
pub async fn reset_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(auth::show_login).with("status", "Your password has been reset."))
}
