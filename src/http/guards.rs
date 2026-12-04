use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

#[cfg(feature = "pro")]
use crate::models::ApiKey;
use crate::models::User;

/// Stateless bearer-token guard for `/api/*` (SPEC-017 foundation).
/// Only the SHA-256 hash of a token is stored (`users.api_token`);
/// the full token is shown to the user once at creation time.
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        let hash = hex::encode(Sha256::digest(token));

        // Dedicated revocable keys (SPEC-017, Pro) take precedence; the
        // legacy per-user token remains accepted for backward compatibility.
        #[cfg(feature = "pro")]
        if let Some(key) = ApiKey::first_where(ApiKey::token_hash.eq(hash.clone())).await? {
            if key.is_expired() {
                return Ok(None);
            }

            return User::find(key.user_id).await;
        }

        User::first_where(User::api_token.eq(hash)).await
    }
}
