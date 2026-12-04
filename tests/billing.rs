#![cfg(feature = "pro")]
use app::support::billing::{
    FakePaymentProvider, Money, PaymentProvider, SubscriptionStatus, catalog, switch_enabled, within_limit,
};

#[test]
fn money_uses_minor_units_and_normalizes_currency() {
    let money = Money::new(1999, "usd");
    assert_eq!(money.minor_units, 1999);
    assert_eq!(money.currency, "USD");
}

#[test]
fn subscription_state_machine_rejects_illegal_transitions() {
    use SubscriptionStatus::*;
    assert!(Trialing.can_transition_to(Active));
    assert!(Active.can_transition_to(PastDue));
    assert!(PastDue.can_transition_to(Active));
    assert!(Canceled.can_transition_to(Active)); // grace reactivation
    assert!(!Expired.can_transition_to(Active));
    assert!(!Trialing.can_transition_to(Paused));
    assert!(!Paused.can_transition_to(Expired));
}

#[test]
fn entitlements_enforce_plan_limits() {
    let plans = catalog();
    let free = plans.iter().find(|p| p.slug == "free").unwrap();
    let business = plans.iter().find(|p| p.slug == "business").unwrap();

    assert!(within_limit(free, "projects.max", 2));
    assert!(!within_limit(free, "projects.max", 3));
    assert!(within_limit(business, "projects.max", 100_000)); // unlimited
    assert!(!within_limit(free, "unknown.key", 0)); // unknown keys deny

    assert!(!switch_enabled(free, "custom_branding.enabled"));
    assert!(switch_enabled(business, "custom_branding.enabled"));
}

#[test]
fn fake_provider_is_forbidden_in_production() {
    assert!(FakePaymentProvider::ensure_allowed("local").is_ok());
    assert!(FakePaymentProvider::ensure_allowed("production").is_err());
    assert!(FakePaymentProvider.is_test_only());
}
