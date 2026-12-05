//! Customer portal (SPEC-016, SPEC-032 / FIND-001).
//!
//! External customers authenticate via a short-lived, single-use CSPRNG magic
//! link (`laravel::str::random(48)`, ~285 bits of entropy) exchanged for an
//! isolated `PortalSession` carried in an encrypted `HttpOnly` cookie.
//! Credentials are never issued via `GET`, never placed in redirect query
//! strings, and never expose draft quotes, internal costs, or other customers' data.

use laravel::auth::Authenticated;
use laravel::cookie::{Cookie, SameSite};
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::quotes::{active_write_tenant, build_quote_pdf_response};
use crate::models::{Customer, Organization, PortalSession, PortalToken, Quote, User, WorkOrder};
use crate::support::authorization::Permission;
use crate::support::nexus_domain::QuoteStatus;

/// Encrypted `HttpOnly` cookie holding the external portal session secret.
pub const PORTAL_SESSION_COOKIE: &str = "nexus_portal_session";

/// Session flash key delivering a freshly issued magic link exactly once to staff.
pub const PORTAL_MAGIC_LINK_FLASH_KEY: &str = "portal_magic_link";

fn hash_secret(secret: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(secret.as_bytes()))
}

/// Cryptographically secure random secret (~285 bits via OS CSPRNG).
fn secure_secret() -> String {
    laravel::str::random(48)
}

/// Issue (or rotate) a short-lived, single-use portal magic link for a customer.
/// Staff-only (`POST` + CSRF + `Permission::PortalAccessManage`); executes
/// revocation and issuance atomically in one transaction and flashes the link
/// to the session once (never in a query string).
pub async fn issue_token(user: Authenticated<User>, session: Session, customer: Customer) -> laravel::Result<Response> {
    let tenant = active_write_tenant(&user, &session).await?;
    if customer.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::PortalAccessManage) {
        laravel::abort!(403, "Your role cannot issue customer portal access.");
    }

    let plain = secure_secret();
    let token_hash = hash_secret(&plain);
    let now = laravel::now();
    let now_ts = now.timestamp();
    let expires_at = (now + 15.minutes()).timestamp();
    let org_id = tenant.organization.id;
    let customer_id = customer.id;
    let user_id = user.id;

    db::transaction(async |_| {
        // Rotate: revoke any previously active magic links and sessions for this customer.
        for mut old in PortalToken::query()
            .filter(PortalToken::customer_id.eq(customer_id) & PortalToken::revoked_at.is_null())
            .get()
            .await?
        {
            update!(old {
                revoked_at: Some(now_ts),
            })
            .await?;
        }

        for mut old_session in PortalSession::query()
            .filter(PortalSession::customer_id.eq(customer_id) & PortalSession::revoked_at.is_null())
            .get()
            .await?
        {
            update!(old_session {
                revoked_at: Some(now_ts),
            })
            .await?;
        }

        create!(PortalToken {
            organization_id: org_id,
            customer_id: customer_id,
            token_hash: token_hash.clone(),
            expires_at: Some(expires_at),
            scope: "portal.read_decide",
            created_by_user_id: Some(user_id),
        })
        .await?;

        audit::record(
            Some(user_id),
            Some(org_id),
            "portal.magic_link_issued",
            "customer",
            Some(customer_id),
        )
        .await?;

        Ok(())
    })
    .await?;

    let access_path = format!("/portal/access/{plain}");
    session.flash(PORTAL_MAGIC_LINK_FLASH_KEY, &access_path);

    let mut response = Redirect::to("/customers").into_response();
    response
        .headers_mut()
        .insert("cache-control", "no-store".parse().expect("valid header"));
    response
        .headers_mut()
        .insert("referrer-policy", "no-referrer".parse().expect("valid header"));

    Ok(response)
}

/// Redeems a single-use magic link atomically and establishes an isolated
/// `PortalSession` cookie, then redirects to `/portal` (removing the token
/// from browser history/URL).
pub async fn redeem(Params(token): Params<String>) -> laravel::Result<Response> {
    if token.len() < 32 {
        laravel::abort!(404);
    }

    let token_hash = hash_secret(&token);
    let now = laravel::now();
    let now_ts = now.timestamp();
    let session_expires_at = (now + 8.hours()).timestamp();
    let session_secret = secure_secret();
    let session_hash = hash_secret(&session_secret);

    let redeemed = db::transaction_with_attempts(3, async |_| {
        let Some(mut record) = PortalToken::query()
            .filter(PortalToken::token_hash.eq(token_hash.clone()))
            .lock_for_update()
            .first()
            .await?
        else {
            return Ok(None);
        };

        // Reject legacy tokens without expiry, already-used tokens, revoked tokens, or expired tokens.
        let Some(expires_at) = record.expires_at else {
            return Ok(None);
        };
        if record.used_at.is_some() || record.revoked_at.is_some() || expires_at <= now_ts {
            return Ok(None);
        }

        let Some(customer) = Customer::find(record.customer_id).await? else {
            return Ok(None);
        };
        if customer.organization_id != record.organization_id {
            return Ok(None);
        }

        let org_id = record.organization_id;
        let customer_id = record.customer_id;
        let scope = record.scope.clone();

        update!(record { used_at: Some(now_ts) }).await?;

        create!(PortalSession {
            organization_id: org_id,
            customer_id: customer_id,
            token_hash: session_hash.clone(),
            scope: scope,
            expires_at: session_expires_at,
            last_seen_at: Some(now_ts),
        })
        .await?;

        audit::record(
            None,
            Some(org_id),
            "portal.session_started",
            "customer",
            Some(customer_id),
        )
        .await?;

        Ok(Some(()))
    })
    .await?;

    if redeemed.is_none() {
        laravel::abort!(404);
    }

    let cookie = Cookie::new(PORTAL_SESSION_COOKIE, session_secret)
        .path("/portal")
        .max_age(8.hours())
        .http_only(true)
        .same_site(SameSite::Lax);

    let mut response = Redirect::to("/portal").with_cookie(cookie).into_response();
    response
        .headers_mut()
        .insert("cache-control", "no-store".parse().expect("valid header"));
    response
        .headers_mut()
        .insert("referrer-policy", "no-referrer".parse().expect("valid header"));
    Ok(response)
}

async fn resolve_portal_session(request: &Request) -> laravel::Result<(Customer, PortalSession)> {
    let Some(secret) = request.cookie(PORTAL_SESSION_COOKIE) else {
        laravel::abort!(404);
    };
    if secret.len() < 32 {
        laravel::abort!(404);
    }

    let now_ts = laravel::now().timestamp();
    let Some(session_record) = PortalSession::first_where(PortalSession::token_hash.eq(hash_secret(&secret))).await?
    else {
        laravel::abort!(404);
    };

    if session_record.revoked_at.is_some() || session_record.expires_at <= now_ts {
        laravel::abort!(404);
    }

    let Some(customer) = Customer::find(session_record.customer_id).await? else {
        laravel::abort!(404);
    };
    if customer.organization_id != session_record.organization_id {
        laravel::abort!(404);
    }

    Ok((customer, session_record))
}

/// Authenticated external customer portal view (quotes + work orders).
/// Draft quotes and internal operational details are intentionally excluded.
pub async fn show(request: Request) -> laravel::Result<Page> {
    let (customer, _portal_session) = resolve_portal_session(&request).await?;

    let quotes = Quote::query()
        .filter(
            Quote::customer_id.eq(customer.id)
                & Quote::organization_id.eq(customer.organization_id)
                & Quote::status.ne("draft"),
        )
        .order_by(Quote::id.desc())
        .get()
        .await?;

    let orders = WorkOrder::query()
        .filter(WorkOrder::customer_id.eq(customer.id) & WorkOrder::organization_id.eq(customer.organization_id))
        .order_by(WorkOrder::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Portal/Show",
        props! {
            customer => json!({ "name": customer.name }),
            quotes => quotes.iter().map(|q| json!({
                "id": q.id,
                "quote_number": q.quote_number,
                "revision": q.revision,
                "title": q.title,
                "status": q.status,
                "currency": q.currency,
                "total_cents": q.total_cents,
            })).collect::<Vec<_>>(),
            orders => orders.iter().map(|o| json!({
                "id": o.id,
                "title": o.title,
                "status": o.status,
                "scheduled_for": o.scheduled_for,
                "timezone": o.timezone,
            })).collect::<Vec<_>>(),
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
/// Portal quote decision.
pub struct PortalDecision {
    #[validate(required)]
    /// approved | rejected.
    pub decision: String,
}

/// Allows an authenticated portal customer to approve or reject one of their
/// own sent/viewed quotes. Foreign customer/tenant quotes return 404.
pub async fn decide(quote: Quote, form: ValidRequest<PortalDecision>) -> laravel::Result<Redirect> {
    let (customer, _portal_session) = resolve_portal_session(form.request()).await?;
    if quote.customer_id != customer.id || quote.organization_id != customer.organization_id {
        laravel::abort!(404);
    }

    let Some(next) = QuoteStatus::parse(&form.decision) else {
        laravel::abort!(422, "Invalid quote decision.");
    };

    let quote_id = quote.id;
    let org_id = customer.organization_id;
    let customer_id = customer.id;
    let now_ts = laravel::now().timestamp();

    db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = Quote::query()
            .filter(Quote::id.eq(quote_id) & Quote::customer_id.eq(customer_id) & Quote::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        let current = QuoteStatus::parse(&locked.status).unwrap_or(QuoteStatus::Draft);
        if !current.can_customer_decide(next) {
            laravel::abort!(422, "This quote cannot be decided now.");
        }

        let next_version = locked.version + 1;
        let approved_at = if next == QuoteStatus::Approved {
            Some(now_ts)
        } else {
            locked.approved_at
        };
        let approval_channel = if next == QuoteStatus::Approved {
            Some("portal".to_string())
        } else {
            locked.approval_channel.clone()
        };

        update!(locked {
            status: next.as_str(),
            version: next_version,
            approved_at: approved_at,
            approval_channel: approval_channel,
        })
        .await?;

        audit::record(
            None,
            Some(org_id),
            &format!("quote.portal_{}", next.as_str()),
            "quote",
            Some(quote_id),
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(Redirect::to("/portal"))
}

/// Streams the PDF 1.4 commercial proposal to an authenticated portal customer.
/// Draft proposals and foreign customers unconditionally answer 404; internal
/// costs and margins are never included in the generated document.
pub async fn quote_pdf(quote: Quote, request: Request) -> laravel::Result<Response> {
    let (customer, _portal_session) = resolve_portal_session(&request).await?;
    if quote.customer_id != customer.id || quote.organization_id != customer.organization_id || quote.status == "draft"
    {
        laravel::abort!(404);
    }

    let org_name = Organization::find(customer.organization_id)
        .await?
        .map(|o| o.name)
        .unwrap_or_else(|| "Nexus Service".to_string());

    build_quote_pdf_response(&org_name, &quote).await
}

/// Logs out the external customer portal session and expires its cookie.
pub async fn logout(request: Request) -> laravel::Result<Response> {
    if let Some(secret) = request.cookie(PORTAL_SESSION_COOKIE)
        && let Some(mut session_record) =
            PortalSession::first_where(PortalSession::token_hash.eq(hash_secret(&secret))).await?
    {
        let now_ts = laravel::now().timestamp();
        update!(session_record {
            revoked_at: Some(now_ts),
        })
        .await?;
    }

    let expired = Cookie::new(PORTAL_SESSION_COOKIE, "").path("/portal");
    Ok(Redirect::to("/").without_cookie(expired).into_response())
}
