use laravel::auth::RedirectIfAuthenticated;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

#[cfg(feature = "pro")]
use crate::http::handlers::{
    admin, ai, api_keys, assets, billing, catalog, contracts, customers, files, invitations, notifications,
    organizations, pipeline, portal, preventive, quotes, scheduling, search, service_templates, tickets, webhooks,
    work_orders, workflows,
};
use crate::http::handlers::{
    auth, dashboard, health, passwords, profile, projects, pwa, showcase, verification, welcome,
};

/// Routes.
pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/manifest.webmanifest", pwa::manifest);
    route.get("/sw.js", pwa::service_worker);
    route.get("/icons/icon-192.png", pwa::icon_192);
    route.get("/icons/icon-512.png", pwa::icon_512);
    route.get("/features", showcase::features_page);
    #[cfg(feature = "pro")]
    {
        route
            .get("/portal/access/{token}", portal::redeem)
            .middleware(Throttle::per_minute(15).bucket("portal-magic"));
        route
            .middleware(Throttle::per_minute(60).bucket("portal"))
            .group(|route| {
                route.get("/portal", portal::show);
                route.get("/portal/quotes/{quote}/pdf", portal::quote_pdf);
                route.post("/portal/quotes/{quote}/decide", portal::decide);
                route.post("/portal/logout", portal::logout);
            });
    }
    route.get("/docs", showcase::docs_index);
    route.get("/docs/{slug}", showcase::docs_show);
    route.get("/health/live", health::live);
    route.get("/health/ready", health::ready);
    route.get("/login", auth::show_login);
    route
        .post("/login", auth::login)
        .middleware(Throttle::per_minute(20).bucket("auth-login"));
    route.get("/register", auth::show_register);
    route
        .post("/register", auth::register)
        .middleware(Throttle::per_minute(10).bucket("auth-register"));
    route.post("/logout", auth::logout);
    route.get("/verify-email", verification::notice);
    route
        .post("/verify-email", verification::resend)
        .middleware(Throttle::per_minute(10).bucket("auth-verify"));
    route.get("/verify-email/{id}/{hash}", verification::verify);
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/forgot-password", passwords::show_forgot_password);
        route
            .post("/forgot-password", passwords::send_reset_link)
            .middleware(Throttle::per_minute(10).bucket("auth-password-reset"));
        route.get("/reset-password/{token}", passwords::show_reset_password);
        route
            .post("/reset-password", passwords::reset_password)
            .middleware(Throttle::per_minute(10).bucket("auth-password-reset"));
    });
    route.get("/dashboard", dashboard::show);
    route.get("/profile", profile::show);
    route.post("/profile", profile::update);
    route.post("/profile/password", profile::update_password);
    route.get("/projects", projects::index);
    route.post("/projects", projects::store);
    route.delete("/projects/{project}", projects::destroy);

    #[cfg(feature = "pro")]
    {
        route.get("/billing", billing::page);
        route.post("/billing/subscribe", billing::web_subscribe);
        route.post("/billing/cancel", billing::web_cancel);
        route.get("/files", files::web_page);
        route.post("/files", files::web_store);
        route.get("/files/{stored_file}/download", files::web_download);
        route.delete("/files/{stored_file}", files::web_destroy);
        route.get("/notifications", notifications::web_page);
        route.post("/notifications/{app_notification}/read", notifications::web_mark_read);
        route.get("/settings/api-keys", api_keys::web_page);
        route.post("/settings/api-keys", api_keys::web_store);
        route.delete("/settings/api-keys/{api_key}", api_keys::web_destroy);
        route.get("/customers", customers::index);
        route.get("/customers/export", customers::export_csv);
        route.get("/customers/{customer}", customers::show);
        route.post("/customers/{customer}", customers::update_customer);
        route.post("/customers/{customer}/archive", customers::archive);
        route.post("/customers/{customer}/restore", customers::restore);
        route.post("/customers/{customer}/contacts", customers::store_contact);
        route.post("/customers/{customer}/locations", customers::store_location);
        route.post("/customers", customers::store);
        route.delete("/customers/{customer}", customers::destroy);
        route
            .post("/customers/{customer}/portal-token", portal::issue_token)
            .middleware(Throttle::per_minute(20).bucket("portal-issue"));
        route.get("/catalog", catalog::index);
        route.post("/catalog", catalog::store);
        route.post("/catalog/{catalog_item}/toggle", catalog::toggle_active);
        route.delete("/catalog/{catalog_item}", catalog::destroy);
        route.get("/pipeline", pipeline::index);
        route.post("/pipeline", pipeline::store);
        route.post("/pipeline/{sales_opportunity}/stage", pipeline::move_stage);
        route.post(
            "/pipeline/{sales_opportunity}/convert-customer",
            pipeline::convert_customer,
        );
        route.post("/pipeline/{sales_opportunity}/convert-quote", pipeline::convert_quote);
        route.get("/quotes", quotes::index);
        route.get("/quotes/{quote}", quotes::show);
        route.get("/quotes/{quote}/pdf", quotes::pdf);
        route.post("/quotes", quotes::store);
        route.post("/quotes/{quote}", quotes::update_header);
        route.post("/quotes/{quote}/items", quotes::add_item);
        route.delete("/quotes/{quote}/items/{quote_item}", quotes::remove_item);
        route.post("/quotes/{quote}/revise", quotes::revise);
        route.post("/quotes/{quote}/transition", quotes::transition);
        route.post("/quotes/{quote}/convert", quotes::convert);
        route.get("/scheduling", scheduling::index);
        route.post("/scheduling/work-orders/{work_order}/dispatch", scheduling::dispatch);
        route.get("/service-templates", service_templates::index);
        route.post("/service-templates", service_templates::store);
        route.post(
            "/service-templates/{service_template}/version",
            service_templates::new_version,
        );
        route.post(
            "/service-templates/{service_template}/toggle",
            service_templates::toggle,
        );
        route.get("/assets", assets::index);
        route.post("/assets", assets::store);
        route.get("/assets/qr/{code}", assets::resolve_qr);
        route.get("/assets/{customer_asset}", assets::show);
        route.get("/assets/{customer_asset}/qr.svg", assets::qr_svg);
        route.post("/assets/{customer_asset}/status", assets::update_status);
        route.get("/contracts", contracts::index);
        route.post("/contracts", contracts::store);
        route.post("/contracts/{service_contract}/status", contracts::transition);
        route.get("/tickets", tickets::index);
        route.post("/tickets", tickets::store);
        route.post("/tickets/{service_ticket}/transition", tickets::transition);
        route.post("/tickets/{service_ticket}/escalate", tickets::escalate);
        route.get("/preventive", preventive::index);
        route.post("/preventive", preventive::store);
        route.post("/preventive/run-due", preventive::run_due);
        route.post("/preventive/{preventive_plan}/toggle", preventive::toggle);
        route.post("/preventive/{preventive_plan}/generate", preventive::generate);
        route.get("/work-orders", work_orders::index);
        route.post("/work-orders", work_orders::store);
        route.post("/work-orders/{work_order}/transition", work_orders::transition);
        route.post("/work-orders/{work_order}/evidences", work_orders::upload_evidence);
        route.get(
            "/work-orders/{work_order}/evidences/{work_order_evidence}",
            work_orders::download_evidence,
        );
        route.post(
            "/checklist/{work_order_checklist_item}/toggle",
            work_orders::toggle_item,
        );
        route.get("/field", work_orders::field);
        route.get("/work-orders/{work_order}/report", work_orders::report);
        route.get("/work-orders/{work_order}/pdf", work_orders::pdf);
        route.get("/workflows", workflows::index);
        route.get("/search", search::api_search);
        route.get("/settings/webhooks", webhooks::web_page);
        route.post("/settings/webhooks", webhooks::web_store);
        route.delete("/settings/webhooks/{webhook_endpoint}", webhooks::web_destroy);
    }

    #[cfg(feature = "pro")]
    {
        route.get("/ai", ai::playground);
        route
            .post("/ai", ai::playground_chat)
            .middleware(Throttle::per_minute(30).bucket("ai-chat"));
        route.get("/organizations", organizations::index);
        route.post("/organizations", organizations::store);
        route.post("/organizations/{organization}/switch", organizations::switch);
        route.post("/invitations/{token}/accept", invitations::accept);
        route.get("/admin", admin::overview);
        route.get("/admin/audit", admin::audit);
    }

    route.fallback(async || laravel::abort(404));
}
