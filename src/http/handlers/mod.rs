#[cfg(feature = "pro")]
/// Admin.
pub mod admin;
#[cfg(feature = "pro")]
/// Ai.
pub mod ai;
#[cfg(feature = "pro")]
/// Api keys.
pub mod api_keys;
#[cfg(feature = "pro")]
/// Customer equipment/assets and authorized QR labels.
pub mod assets;
/// Auth.
pub mod auth;
#[cfg(feature = "pro")]
/// Billing.
pub mod billing;
#[cfg(feature = "pro")]
/// Commercial catalog (products and services).
pub mod catalog;
#[cfg(feature = "pro")]
/// Recurring service contracts and SLA definitions.
pub mod contracts;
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
#[cfg(feature = "pro")]
/// Preventive maintenance plans and idempotent OS generation.
pub mod preventive;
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
#[cfg(feature = "pro")]
/// Service desk tickets and SLA escalation.
pub mod tickets;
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
