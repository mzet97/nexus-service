use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use sha2::{Digest, Sha256};

use crate::actions::audit;
use crate::models::{Organization, OrganizationInvitation, OrganizationMembership, User};
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
/// New invitation.
pub struct NewInvitation {
    #[transform(lowercase)]
    #[validate(required, email)]
    /// E-mail address.
    pub email: String,
    /// Role within the organization (owner/admin/billing/member/viewer).
    pub role: Option<String>,
}

fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token))
}

/// Creates an invitation and returns the plain token ONCE (only its hash
/// is persisted). Delivery by e-mail lands with SPEC-011; the caller is
/// responsible for handing the token to the invitee until then.
pub async fn store(
    user: Authenticated<User>,
    organization: Organization,
    Valid(input): Valid<NewInvitation>,
) -> laravel::Result<Json<serde_json::Value>> {
    let Some(tenant) = TenantContext::for_user(&user, organization.id).await? else {
        laravel::abort!(404);
    };
    if !tenant.can("members.invite") {
        laravel::abort!(403, "Your role cannot invite members.");
    }

    let role = input.role.as_deref().unwrap_or("member").to_string();
    if !matches!(role.as_str(), "admin" | "billing" | "member" | "viewer") {
        laravel::abort!(422, "Invalid role.");
    }

    let input_email = input.email.clone();
    let token = laravel::str::random(40);
    let expires_at = (laravel::now() + 7.days()).timestamp();

    let invitation = create!(OrganizationInvitation {
        organization: &organization,
        email: &input.email,
        role: role,
        token_hash: hash_token(&token),
        expires_at: expires_at,
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(organization.id),
        "member.invited",
        "organization_invitation",
        Some(invitation.id),
    )
    .await?;

    // Deliver by e-mail via the queue (SPEC-011/012). The plain token is
    // carried transiently in the job payload; only its hash is at rest.
    let app_url = std::env::var("APP_URL").unwrap_or_else(|_| "http://127.0.0.1:8000".to_string());
    crate::jobs::send_invitation_email::SendInvitationEmail {
        email: input_email.clone(),
        organization_name: organization.name.clone(),
        role: invitation.role.clone(),
        accept_url: format!("{app_url}/invitations/{token}/accept"),
        locale: crate::http::handlers::profile::locale_for(&user).await,
    }
    .dispatch()
    .await?;

    Ok(Json(serde_json::json!({
        "invitation_id": invitation.id,
        "token": token,
        "expires_at": invitation.expires_at,
    })))
}

/// Accept.
pub async fn accept(
    user: Authenticated<User>,
    Params(token): Params<String>,
) -> laravel::Result<Json<serde_json::Value>> {
    let invitation =
        OrganizationInvitation::first_where(OrganizationInvitation::token_hash.eq(hash_token(&token))).await?;

    let Some(mut invitation) = invitation else {
        laravel::abort!(404);
    };
    if invitation.accepted_at.is_some() || invitation.expires_at.is_past() {
        laravel::abort!(404);
    }
    if invitation.email != user.email {
        laravel::abort!(403, "This invitation belongs to a different e-mail.");
    }

    let membership = create!(OrganizationMembership {
        organization_id: invitation.organization_id,
        user: &*user,
        role: &invitation.role,
    })
    .await?;

    update!(invitation {
        accepted_at: Some(laravel::now().timestamp())
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(invitation.organization_id),
        "member.joined",
        "organization_membership",
        Some(membership.id),
    )
    .await?;

    let event = crate::events::MemberJoined {
        organization_id: invitation.organization_id,
        user_id: user.id,
    };
    if let Err(error) = event.dispatch().await {
        tracing::warn!(%error, "MemberJoined broadcast failed");
    }

    // Tell the organization owner in-app (SPEC-011).
    if let Some(organization) = crate::models::Organization::find(invitation.organization_id).await? {
        crate::actions::notify::notify_user(
            organization.owner_id,
            Some(invitation.organization_id),
            "New member joined",
            &format!("{} accepted the invitation to {}.", user.email, organization.name),
        )
        .await?;
    }

    Ok(Json(serde_json::json!({
        "organization_id": invitation.organization_id,
        "role": membership.role,
    })))
}
