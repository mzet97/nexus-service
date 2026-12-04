use laravel::auth::Authenticated;
use laravel::broadcast::Channels;
use laravel::prelude::*;

#[cfg(feature = "pro")]
use crate::models::Organization;
use crate::models::User;
#[cfg(feature = "pro")]
use crate::support::tenancy::TenantContext;

/// Routes.
pub fn routes(channel: &mut Channels) {
    // Private per-organization channel: members only (SPEC-020, Pro).
    #[cfg(feature = "pro")]
    channel.private("organizations.{organization}", organization_channel);
    // Private per-user channel: self only.
    channel.private("users.{target}", user_channel);
}

#[cfg(feature = "pro")]
async fn organization_channel(organization: Organization, user: Authenticated<User>) -> bool {
    TenantContext::for_user(&user, organization.id)
        .await
        .map(|context| context.is_some())
        .unwrap_or(false)
}

async fn user_channel(Params(target): Params<i64>, user: Authenticated<User>) -> bool {
    target == user.id
}
