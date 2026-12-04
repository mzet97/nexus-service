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
            // Cloud Run (and any TLS-terminating proxy) describes the
            // original request in X-Forwarded-*; trust it so generated
            // URLs are https and request.ip() is the client. Documented
            // framework option for unknown proxy addresses (SPEC-030).
            middleware.trust_proxies(["*"]);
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
