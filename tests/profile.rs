use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn users_can_update_their_profile_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/profile")
        .from("/profile")
        .acting_as(&user)
        .form([("name", "Renamed User")])
        .await
        .assert_redirect();

    assert_eq!(User::find_or_fail(user.id).await?.name, "Renamed User");

    Ok(())
}

#[laravel::test]
async fn password_change_requires_the_current_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/profile/password")
        .from("/profile")
        .acting_as(&user)
        .form([
            ("current_password", "wrong-current"),
            ("password", "new-password-1"),
            ("password_confirmation", "new-password-1"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    app.post("/profile/password")
        .from("/profile")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-password-1"),
            ("password_confirmation", "new-password-1"),
        ])
        .await
        .assert_redirect();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password-1")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_open_the_profile(app: Application) {
    app.get("/profile").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn locale_preference_persists_and_validates(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/api/v1/profile/locale")
        .acting_as(&user)
        .json(json!({ "locale": "pt-BR", "timezone": "America/Sao_Paulo" }))
        .await
        .assert_ok()
        .assert_json(json!({ "locale": "pt-BR" }));

    app.put("/api/v1/profile/locale")
        .acting_as(&user)
        .json(json!({ "locale": "xx-YY" }))
        .await
        .assert_unprocessable();

    let pref = app::models::UserPreference::first_where(app::models::UserPreference::user_id.eq(user.id)).await?;
    assert_eq!(pref.unwrap().locale, "pt-BR");

    Ok(())
}
