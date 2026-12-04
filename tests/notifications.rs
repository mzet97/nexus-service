#![cfg(feature = "pro")]
use laravel::mail;
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::jobs::send_invitation_email::SendInvitationEmail;
use app::mail::member_invited::MemberInvited;
use app::models::User;

#[laravel::test]
async fn invitation_email_job_sends_the_accept_link(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let mail = mail::fake();

    SendInvitationEmail {
        email: "invitee@example.com".to_string(),
        organization_name: "Acme".to_string(),
        role: "member".to_string(),
        accept_url: "http://127.0.0.1:8000/invitations/token123/accept".to_string(),
        locale: "en-US".to_string(),
    }
    .handle()
    .await?;

    mail.assert_sent_where::<MemberInvited>(|sent| {
        sent.has_to("invitee@example.com") && sent.text().unwrap_or_default().contains("/invitations/token123/accept")
    });

    Ok(())
}

#[laravel::test]
async fn creating_an_invitation_dispatches_the_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    app.post(format!("/api/v1/organizations/{}/invitations", organization.id))
        .acting_as(&owner)
        .json(json!({ "email": "new-member@example.com", "role": "member" }))
        .await
        .assert_ok();

    // Queue runs sync in tests, so the dispatched job has already sent.
    mail.assert_sent::<MemberInvited>();

    Ok(())
}

#[laravel::test]
async fn notification_center_is_per_user_and_marks_read(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;

    app::actions::notify::notify_user(owner.id, None, "Hello", "First notification").await?;

    let listed = app.get("/api/v1/notifications").acting_as(&owner).await;
    listed.assert_ok();
    let body = listed.json();
    assert_eq!(body["unread"], 1);
    let notification_id = body["notifications"][0]["id"].as_i64().unwrap();

    // Another user sees nothing and cannot mark it read.
    let foreign = app.get("/api/v1/notifications").acting_as(&other).await;
    assert_eq!(foreign.json()["unread"], 0);

    app.post(format!("/api/v1/notifications/{notification_id}/read"))
        .acting_as(&other)
        .await
        .assert_not_found();

    app.post(format!("/api/v1/notifications/{notification_id}/read"))
        .acting_as(&owner)
        .await
        .assert_ok();

    let after = app.get("/api/v1/notifications").acting_as(&owner).await;
    assert_eq!(after.json()["unread"], 0);

    Ok(())
}

#[laravel::test]
async fn preferences_mute_operational_but_never_transactional(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/api/v1/notifications/preferences")
        .acting_as(&user)
        .json(json!({ "category": "operational", "in_app": false, "mail": false }))
        .await
        .assert_ok()
        .assert_json(json!({ "in_app": false }));

    // Operational is muted by preference...
    assert!(!app::actions::notify::notify_categorized(user.id, None, "operational", "Muted", "body", None,).await?);

    // ...but transactional security notices always land.
    assert!(
        app::actions::notify::notify_categorized(
            user.id,
            None,
            app::actions::notify::TRANSACTIONAL,
            "Security notice",
            "body",
            None,
        )
        .await?
    );

    let listed = app.get("/api/v1/notifications").acting_as(&user).await;
    assert_eq!(listed.json()["unread"], 1);

    Ok(())
}

#[laravel::test]
async fn dedupe_keys_record_a_notification_once(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let user = User::factory().create().await?;

    assert!(
        app::actions::notify::notify_categorized(user.id, None, "operational", "Once", "body", Some("evt-42"),).await?
    );
    assert!(
        !app::actions::notify::notify_categorized(user.id, None, "operational", "Once again", "body", Some("evt-42"),)
            .await?
    );

    Ok(())
}

#[laravel::test]
async fn invitation_email_uses_the_inviters_locale(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let mail = mail::fake();

    SendInvitationEmail {
        email: "convidado@example.com".to_string(),
        organization_name: "Acme".to_string(),
        role: "member".to_string(),
        accept_url: "http://127.0.0.1:8000/invitations/tok/accept".to_string(),
        locale: "pt-BR".to_string(),
    }
    .handle()
    .await?;

    mail.assert_sent_where::<MemberInvited>(|sent| {
        sent.mailable().locale == "pt-BR"
            && sent
                .text()
                .unwrap_or_default()
                .contains("Aceite o convite em até 7 dias")
    });

    Ok(())
}
