//! Billing domain (SPEC-007/008/009 foundation).
//!
//! Money is integer minor units with an explicit currency — never floats.
//! Provider-specific states must be mapped into `SubscriptionStatus`
//! without losing the raw provider payload needed for reconciliation.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
/// Money.
pub struct Money {
    /// Minor units.
    pub minor_units: i64,
    /// Currency.
    pub currency: String,
}

impl Money {
    /// New.
    pub fn new(minor_units: i64, currency: &str) -> Self {
        Self {
            minor_units,
            currency: currency.to_uppercase(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Subscription status.
pub enum SubscriptionStatus {
    /// Trialing.
    Trialing,
    /// Active.
    Active,
    /// Past due.
    PastDue,
    /// Paused.
    Paused,
    /// Canceled.
    Canceled,
    /// Expired.
    Expired,
}

impl SubscriptionStatus {
    /// Explicit state machine (SPEC-008). Anything not listed is rejected.
    pub fn can_transition_to(self, next: Self) -> bool {
        use SubscriptionStatus::*;
        matches!(
            (self, next),
            (Trialing, Active)
                | (Trialing, Canceled)
                | (Trialing, Expired)
                | (Active, PastDue)
                | (Active, Paused)
                | (Active, Canceled)
                | (PastDue, Active)
                | (PastDue, Canceled)
                | (PastDue, Expired)
                | (Paused, Active)
                | (Paused, Canceled)
                | (Canceled, Active) // reactivation within grace
                | (Canceled, Expired)
        )
    }

    /// As str.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Trialing => "trialing",
            Self::Active => "active",
            Self::PastDue => "past_due",
            Self::Paused => "paused",
            Self::Canceled => "canceled",
            Self::Expired => "expired",
        }
    }
}

#[derive(Debug, Clone)]
/// Plan.
pub struct Plan {
    /// Str.
    pub slug: &'static str,
    /// Str.
    pub name: &'static str,
    /// Monthly.
    pub monthly: Money,
    /// Yearly.
    pub yearly: Money,
    /// Quantitative limits; `None` means unlimited. Keys: users.max,
    /// storage.max_bytes, api.requests.monthly, projects.max, webhooks.max.
    pub limits: BTreeMap<&'static str, Option<i64>>,
    /// Boolean entitlements: advanced_analytics.enabled, custom_branding.enabled.
    pub switches: BTreeMap<&'static str, bool>,
}

fn plan(
    slug: &'static str,
    name: &'static str,
    monthly_usd: i64,
    limits: &[(&'static str, Option<i64>)],
    analytics: bool,
    branding: bool,
) -> Plan {
    let mut switches = BTreeMap::new();
    switches.insert("advanced_analytics.enabled", analytics);
    switches.insert("custom_branding.enabled", branding);
    Plan {
        slug,
        name,
        monthly: Money::new(monthly_usd, "USD"),
        yearly: Money::new(monthly_usd * 10, "USD"), // 2 months free yearly
        limits: limits.iter().copied().collect(),
        switches,
    }
}

/// Demo catalog buyers can reconfigure (SPEC-008). Prices in USD cents.
pub fn catalog() -> Vec<Plan> {
    vec![
        plan(
            "free",
            "Free",
            0,
            &[
                ("users.max", Some(1)),
                ("projects.max", Some(3)),
                ("api.requests.monthly", Some(1_000)),
                ("storage.max_bytes", Some(10_485_760)),
                ("ai.tokens.monthly", Some(1_000)),
            ],
            false,
            false,
        ),
        plan(
            "starter",
            "Starter",
            1900,
            &[
                ("users.max", Some(5)),
                ("projects.max", Some(20)),
                ("api.requests.monthly", Some(10_000)),
                ("storage.max_bytes", Some(104_857_600)),
                ("ai.tokens.monthly", Some(10_000)),
            ],
            false,
            false,
        ),
        plan(
            "professional",
            "Professional",
            4900,
            &[
                ("users.max", Some(25)),
                ("projects.max", None),
                ("api.requests.monthly", Some(100_000)),
                ("storage.max_bytes", Some(1_073_741_824)),
                ("ai.tokens.monthly", Some(100_000)),
            ],
            true,
            false,
        ),
        plan(
            "business",
            "Business",
            9900,
            &[
                ("users.max", None),
                ("projects.max", None),
                ("api.requests.monthly", None),
                ("storage.max_bytes", None),
                ("ai.tokens.monthly", None),
            ],
            true,
            true,
        ),
        plan(
            "enterprise",
            "Enterprise",
            0,
            &[
                ("users.max", None),
                ("projects.max", None),
                ("api.requests.monthly", None),
                ("storage.max_bytes", None),
                ("ai.tokens.monthly", None),
            ],
            true,
            true,
        ),
    ]
}

/// Entitlement check (SPEC-009): has the organization contracted this,
/// and is there capacity left? Backend enforcement is mandatory.
pub fn within_limit(plan: &Plan, key: &str, used: i64) -> bool {
    match plan.limits.get(key) {
        Some(Some(limit)) => used < *limit,
        Some(None) => true,
        None => false,
    }
}

/// Switch enabled.
pub fn switch_enabled(plan: &Plan, key: &str) -> bool {
    plan.switches.get(key).copied().unwrap_or(false)
}

/// Payment provider boundary (SPEC-007). Stripe lands first with hosted
/// checkout (never raw card data); Asaas is optional (Brazil); the fake
/// provider exists for tests/demos and must never run in production.
pub trait PaymentProvider {
    /// Display name.
    fn name(&self) -> &'static str;
    /// Is test only.
    fn is_test_only(&self) -> bool;
}

/// Fake payment provider.
pub struct FakePaymentProvider;

impl PaymentProvider for FakePaymentProvider {
    fn name(&self) -> &'static str {
        "fake"
    }
    fn is_test_only(&self) -> bool {
        true
    }
}

impl FakePaymentProvider {
    /// Ensure allowed.
    pub fn ensure_allowed(app_env: &str) -> Result<(), String> {
        if app_env == "production" {
            return Err("FakePaymentProvider is forbidden in production (SPEC-007)".to_string());
        }
        Ok(())
    }
}

/// Stripe provider.
pub struct StripeProvider;

impl PaymentProvider for StripeProvider {
    fn name(&self) -> &'static str {
        "stripe"
    }
    fn is_test_only(&self) -> bool {
        false
    }
}
