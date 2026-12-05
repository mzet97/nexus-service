use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware, security_headers};
use crate::models::User;
use crate::routes;

/// Configure.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // Configure trusted proxies via TRUSTED_PROXIES (comma-separated CIDRs/IPs
            // or "*" for managed TLS-terminating proxies such as Cloud Run; KIT-06).
            let raw_proxies = std::env::var("TRUSTED_PROXIES").unwrap_or_else(|_| "*".to_string());
            let proxies: Vec<String> = raw_proxies
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(security_headers)
                    .append(example_middleware);
            });
        })
}

/// Create.
pub fn create() -> Application {
    configure().create()
}
