use laravel::model::{create, update};

use crate::models::{Organization, Subscription};
use crate::support::billing::{Plan, SubscriptionStatus, catalog};

/// Plan by slug.
pub fn plan_by_slug(slug: &str) -> Option<Plan> {
    catalog().into_iter().find(|p| p.slug == slug)
}

/// Latest subscription for the organization, if any.
pub async fn current_subscription(organization_id: i64) -> laravel::Result<Option<Subscription>> {
    let subscriptions = Subscription::query()
        .filter(Subscription::organization_id.eq(organization_id))
        .order_by(Subscription::id.desc())
        .get()
        .await?;

    Ok(subscriptions.into_iter().next())
}

/// Effective plan: the subscribed plan, or Free when unsubscribed.
pub async fn plan_for_organization(organization_id: i64) -> laravel::Result<Plan> {
    if let Some(subscription) = current_subscription(organization_id).await?
        && matches!(
            subscription.status.as_str(),
            "trialing" | "active" | "past_due" | "paused"
        )
        && let Some(plan) = plan_by_slug(&subscription.plan_slug)
    {
        return Ok(plan);
    }

    Ok(plan_by_slug("free").expect("free plan is always in the catalog"))
}

/// Starts a trialing subscription. Payment collection itself happens at
/// the provider (hosted checkout); this never touches card data.
pub async fn subscribe(organization: &Organization, plan_slug: &str, provider: &str) -> laravel::Result<Subscription> {
    if plan_by_slug(plan_slug).is_none() {
        laravel::abort!(422, "Unknown plan.");
    }

    create!(Subscription {
        organization: organization,
        plan_slug: plan_slug,
        status: SubscriptionStatus::Trialing.as_str(),
        provider: provider,
    })
    .await
}

/// Moves a subscription through the explicit state machine (SPEC-008).
/// Illegal transitions are rejected, never silently coerced.
pub async fn transition(subscription: Subscription, next: SubscriptionStatus) -> laravel::Result<Subscription> {
    let current = match subscription.status.as_str() {
        "trialing" => SubscriptionStatus::Trialing,
        "active" => SubscriptionStatus::Active,
        "past_due" => SubscriptionStatus::PastDue,
        "paused" => SubscriptionStatus::Paused,
        "canceled" => SubscriptionStatus::Canceled,
        _ => SubscriptionStatus::Expired,
    };

    if !current.can_transition_to(next) {
        laravel::abort!(
            422,
            "Cannot move subscription from {} to {}.",
            subscription.status,
            next.as_str()
        );
    }

    let mut subscription = subscription;
    update!(subscription { status: next.as_str() }).await?;

    Ok(subscription)
}
