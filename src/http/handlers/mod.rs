#[cfg(feature = "pro")]
/// Admin.
pub mod admin;
#[cfg(feature = "pro")]
/// Ai.
pub mod ai;
#[cfg(feature = "pro")]
/// Api keys.
pub mod api_keys;
/// Auth.
pub mod auth;
#[cfg(feature = "pro")]
/// Billing.
pub mod billing;
#[cfg(feature = "pro")]
/// Commercial catalog (products and services).
pub mod catalog;
#[cfg(feature = "pro")]
/// CRM customers.
pub mod customers;
/// Dashboard.
pub mod dashboard;
#[cfg(feature = "pro")]
/// Files.
pub mod files;
/// Health.
pub mod health;
#[cfg(feature = "pro")]
/// Invitations.
pub mod invitations;
#[cfg(feature = "pro")]
/// Members.
pub mod members;
#[cfg(feature = "pro")]
/// Notifications.
pub mod notifications;
#[cfg(feature = "pro")]
/// Organizations.
pub mod organizations;
/// Passwords.
pub mod passwords;
#[cfg(feature = "pro")]
/// Sales pipeline (leads and opportunities).
pub mod pipeline;
#[cfg(feature = "pro")]
/// Customer portal.
pub mod portal;
/// Profile.
pub mod profile;
/// Projects.
pub mod projects;
/// Progressive Web App static shell handlers.
pub mod pwa;
#[cfg(feature = "pro")]
/// Quotes.
pub mod quotes;
#[cfg(feature = "pro")]
/// Scheduling and dispatch board.
pub mod scheduling;
#[cfg(feature = "pro")]
/// Search.
pub mod search;
#[cfg(feature = "pro")]
/// Versioned service templates.
pub mod service_templates;
/// Showcase.
pub mod showcase;
#[cfg(feature = "pro")]
/// Stripe webhooks.
pub mod stripe_webhooks;
/// Verification.
pub mod verification;
#[cfg(feature = "pro")]
/// Webhooks.
pub mod webhooks;
/// Welcome.
pub mod welcome;
#[cfg(feature = "pro")]
pub mod work_orders;
#[cfg(feature = "pro")]
/// Workflows.
pub mod workflows;
