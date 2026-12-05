use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
#[cfg(feature = "pro")]
use crate::http::handlers::stripe_webhooks;
#[cfg(feature = "pro")]
use crate::http::handlers::{
    ai, api_keys, billing, files, invitations, members, notifications, organizations, search, webhooks,
};
use crate::http::handlers::{health, profile, projects, showcase};

/// Routes.
pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/capabilities", showcase::api_capabilities);
    route.get("/health/live", health::live);
    route.get("/health/ready", health::ready);
    #[cfg(feature = "pro")]
    route
        .post("/webhooks/stripe", stripe_webhooks::receive)
        .middleware(Throttle::per_minute(120).bucket("webhooks-stripe"));

    route
        .middleware(Authenticate::via::<ApiTokens>())
        .middleware(Throttle::per_minute(120).bucket("api-v1"))
        .group(|route| {
            route.get("/v1/projects", projects::api_index);
            route.put("/v1/profile/locale", profile::update_locale);
            route.post("/v1/projects", projects::api_store);

            #[cfg(feature = "pro")]
            {
                route.post("/v1/organizations/{organization}/invitations", invitations::store);
                route.get("/v1/files", files::api_index);
                route.post("/v1/files", files::api_store);
                route.get("/v1/files/{stored_file}/download", files::api_download);
                route.delete("/v1/files/{stored_file}", files::api_destroy);
                route.post(
                    "/v1/organizations/{organization}/deletion",
                    organizations::request_deletion,
                );
                route.post("/v1/organizations/{organization}/export", organizations::export_data);
                route.get("/v1/api-keys", api_keys::index);
                route.post("/v1/api-keys", api_keys::store);
                route.delete("/v1/api-keys/{api_key}", api_keys::destroy);
                route.get("/v1/webhooks", webhooks::index);
                route.post("/v1/webhooks", webhooks::store);
                route.delete("/v1/webhooks/{webhook_endpoint}", webhooks::destroy);
                route.get("/v1/webhooks/{webhook_endpoint}/deliveries", webhooks::deliveries);
                route.get("/v1/search", search::api_search);
                route
                    .post("/v1/ai/chat", ai::api_chat)
                    .middleware(Throttle::per_minute(30).bucket("api-ai"));
                route
                    .post("/v1/ai/chat/stream", ai::api_chat_stream)
                    .middleware(Throttle::per_minute(30).bucket("api-ai"));
                route.get("/v1/ai/config", ai::show_config);
                route.put("/v1/ai/config", ai::update_config);
                route.get("/v1/notifications", notifications::index);
                route.get("/v1/notifications/preferences", notifications::preferences);
                route.put("/v1/notifications/preferences", notifications::update_preference);
                route.post("/v1/notifications/{app_notification}/read", notifications::mark_read);
                route.get("/v1/billing/subscription", billing::show_subscription);
                route.get("/v1/admin/users/{user}/flags", crate::http::handlers::admin::user_flags);
                route.get("/v1/admin/failed-jobs", crate::http::handlers::admin::failed_jobs);
                route.get("/v1/admin/metrics", crate::http::handlers::admin::metrics);
                route.put(
                    "/v1/admin/users/{user}/flags",
                    crate::http::handlers::admin::update_user_flag,
                );
                route.post("/v1/billing/subscribe", billing::subscribe);
                route.post("/v1/billing/cancel", billing::cancel);
                route.post("/v1/billing/asaas/pix", billing::asaas_pix);
                route.post("/v1/billing/portal", billing::portal);
                route.patch(
                    "/v1/organizations/{organization}/members/{organization_membership}/role",
                    members::change_role,
                );
                route.delete(
                    "/v1/organizations/{organization}/members/{organization_membership}",
                    members::remove,
                );
                route.post(
                    "/v1/organizations/{organization}/transfer-ownership",
                    members::transfer_ownership,
                );
            }
        });
}
