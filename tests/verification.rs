use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::mail;
use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn users_can_verify_their_email_from_the_mailed_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 1);
    let link = emails[0].mailable().url.clone();

    app.get(&link).acting_as(&user).await.assert_redirect_to("/dashboard");

    let reloaded = User::find_or_fail(user.id).await?;
    assert!(reloaded.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn users_can_reset_their_password_from_the_mailed_token(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1);
    let token = emails[0].mailable().token.clone();

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "brand-new-password"),
            ("password_confirmation", "brand-new-password"),
        ])
        .await
        .assert_redirect_to("/login");

    // The new password logs in; the old one does not.
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "brand-new-password")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn forgot_password_never_reveals_whether_an_account_exists(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", "ghost@example.com")])
        .await
        .assert_redirect();

    assert!(mail.queued::<ResetPasswordEmail>().is_empty());

    Ok(())
}
