#![cfg(feature = "pro")]
//! Security regression tests for the hardened Customer Portal (SPEC-032, FIND-001, AC-PORTAL-001).

use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use app::actions::tenancy;
use app::http::handlers::portal::PORTAL_SESSION_COOKIE;
use app::models::{Customer, OrganizationMembership, PortalToken, Quote, User};

async fn setup_org_with_two_customers() -> laravel::Result<(User, Customer, Customer, i64)> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let customer_a = create!(Customer {
        name: "Customer Alpha",
        organization_id: org.id,
    })
    .await?;
    let customer_b = create!(Customer {
        name: "Customer Beta",
        organization_id: org.id,
    })
    .await?;
    Ok((owner, customer_a, customer_b, org.id))
}

#[laravel::test]
async fn portal_magic_link_requires_post_uses_no_query_string_and_is_single_use(
    app: Application,
) -> laravel::Result<()> {
    let (owner, customer_a, customer_b, org_id) = setup_org_with_two_customers().await?;

    // Issuing a token via GET must never be allowed.
    let get_attempt = app
        .get(format!("/customers/{}/portal-token", customer_a.id))
        .acting_as(&owner)
        .await;
    assert_ne!(get_attempt.status().as_u16(), 200);
    assert_ne!(get_attempt.status().as_u16(), 302);

    // Technician role cannot issue customer portal access (403).
    let tech = User::factory().create().await?;
    create!(OrganizationMembership {
        organization_id: org_id,
        user_id: tech.id,
        role: "technician",
    })
    .await?;
    app.post(format!("/customers/{}/portal-token", customer_a.id))
        .acting_as(&tech)
        .await
        .assert_status(403);

    // Owner issues magic link via POST: redirect has NO secret in query string.
    let issue = app
        .post(format!("/customers/{}/portal-token", customer_a.id))
        .acting_as(&owner)
        .await;
    issue.assert_redirect();
    let location = issue
        .headers()
        .get("location")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    assert_eq!(location, "/customers");
    assert!(!location.contains("portal_token"));
    issue.assert_header("cache-control", "no-store");

    // Follow redirect with same session to read one-time flashed magic link prop.
    let mut magic_link = String::new();
    app.get("/customers")
        .acting_as(&owner)
        .with_cookies_from(&issue)
        .await
        .assert_inertia()
        .component("Crm/Customers")
        .satisfies("portal_magic_link", |link: String| {
            let valid = link.starts_with("/portal/access/") && link.trim_start_matches("/portal/access/").len() >= 48;
            magic_link = link;
            valid
        });

    // Draft quotes must NOT leak into the portal; sent quotes are visible.
    let draft_a = create!(Quote {
        organization_id: org_id,
        customer_id: customer_a.id,
        title: "Internal Draft Quote",
        status: "draft",
        currency: "BRL",
        total_cents: 50_000,
    })
    .await?;
    let sent_a = create!(Quote {
        organization_id: org_id,
        customer_id: customer_a.id,
        title: "Sent Quote Alpha",
        status: "sent",
        currency: "BRL",
        total_cents: 120_000,
    })
    .await?;
    let sent_b = create!(Quote {
        organization_id: org_id,
        customer_id: customer_b.id,
        title: "Sent Quote Beta",
        status: "sent",
        currency: "BRL",
        total_cents: 250_000,
    })
    .await?;
    let _ = draft_a;

    // Redeem magic link -> isolated HttpOnly cookie + redirect to /portal (clean URL).
    let redeem = app.get(&magic_link).await;
    redeem.assert_redirect();
    assert_eq!(
        redeem.headers().get("location").and_then(|v| v.to_str().ok()),
        Some("/portal")
    );
    redeem.assert_header("referrer-policy", "no-referrer");

    // Reusing the same magic link a second time must fail (single-use).
    app.get(&magic_link).await.assert_not_found();

    // Portal view shows only Customer A's non-draft quotes.
    app.get("/portal")
        .with_cookies_from(&redeem)
        .await
        .assert_inertia()
        .component("Portal/Show")
        .has_count("quotes", 1)
        .equals("quotes.0.title", "Sent Quote Alpha");

    // AC-PORTAL-001: Customer A attempting to decide on Customer B's quote gets 404.
    app.post(format!("/portal/quotes/{}/decide", sent_b.id))
        .with_cookies_from(&redeem)
        .form([("decision", "approved")])
        .await
        .assert_not_found();
    let unchanged_b = Quote::find(sent_b.id).await?.expect("quote B");
    assert_eq!(unchanged_b.status, "sent");

    // Customer A approves their own sent quote -> portal approval recorded.
    app.post(format!("/portal/quotes/{}/decide", sent_a.id))
        .with_cookies_from(&redeem)
        .form([("decision", "approved")])
        .await
        .assert_redirect();
    let approved_a = Quote::find(sent_a.id).await?.expect("quote A");
    assert_eq!(approved_a.status, "approved");
    assert_eq!(approved_a.approval_channel.as_deref(), Some("portal"));
    assert!(approved_a.approved_at.is_some());

    // Logout revokes the portal session and expires the cookie.
    let logout = app.post("/portal/logout").with_cookies_from(&redeem).await;
    logout.assert_redirect();
    logout.assert_cookie_expired(PORTAL_SESSION_COOKIE);
    app.get("/portal").with_cookies_from(&redeem).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn legacy_and_expired_portal_tokens_are_rejected(app: Application) -> laravel::Result<()> {
    let (_owner, customer_a, _customer_b, org_id) = setup_org_with_two_customers().await?;

    use sha2::{Digest, Sha256};
    let legacy_plain = "legacy_predictable_token_12345678901234567890";
    create!(PortalToken {
        organization_id: org_id,
        customer_id: customer_a.id,
        token_hash: hex::encode(Sha256::digest(legacy_plain.as_bytes())),
        expires_at: None,
    })
    .await?;
    app.get(format!("/portal/access/{legacy_plain}"))
        .await
        .assert_not_found();

    let expired_plain = "expired_token_12345678901234567890123456789012";
    create!(PortalToken {
        organization_id: org_id,
        customer_id: customer_a.id,
        token_hash: hex::encode(Sha256::digest(expired_plain.as_bytes())),
        expires_at: Some((laravel::now() - 5.minutes()).timestamp()),
    })
    .await?;
    app.get(format!("/portal/access/{expired_plain}"))
        .await
        .assert_not_found();

    Ok(())
}
