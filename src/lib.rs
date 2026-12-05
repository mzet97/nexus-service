//! Nexus Service — commercial Field Service Management (FSM), CRM, and
//! business automation platform built on the Laravel Rust SaaS Kit.
//!
//! Modular monolith in Rust (`laravel-rust 0.1.4`): reusable SaaS Core
//! (identity, tenancy, typed RBAC, platform billing, durable workflows, files,
//! notifications, AI gateway) plus Nexus operational modules (CRM, quotes,
//! work orders, field operations, and authenticated customer portal).

/// Business actions (tenancy, billing, metering, audit, notify, webhooks).
pub mod actions;
mod app;
/// Typed framework configuration sections.
pub mod config;
mod console;
/// Typed application events.
pub mod events;
/// Native feature-flag definitions (full build).
#[cfg(feature = "pro")]
pub mod features;
/// HTTP layer: handlers, middleware and guards.
pub mod http;
/// Queued jobs (full build).
#[cfg(feature = "pro")]
pub mod jobs;
/// Event listeners.
pub mod listeners;
/// Mailables (full build).
#[cfg(feature = "pro")]
pub mod mail;
/// Typed Eloquent-style models.
pub mod models;
/// Web and API route registration.
pub mod routes;
/// Database seeders (isolated demo and test data).
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
/// Shared support services (authorization, domain rules, billing, tenancy, providers, catalog).
pub mod support;
/// Test helpers.
pub mod testing;
/// Durable workflows (full build).
#[cfg(feature = "pro")]
pub mod workflows;

pub use app::{configure, create};
