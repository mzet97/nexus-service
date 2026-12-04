use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};

use crate::actions::{billing, notify};
use crate::models::{Organization, Subscription};
use crate::support::billing::SubscriptionStatus;

/// Failed payment recovery (SPEC-013 Workflow 3): notify the billing
/// owner, wait through the grace window, then expire the subscription
/// if it is still past due. Recovery (payment success webhooks moving
/// the subscription back to active) completes the run harmlessly.
#[derive(Queueable)]
pub struct FailedPaymentRecovery {
    /// Subscription id.
    pub subscription_id: i64,
}

async fn status_of(subscription_id: i64) -> laravel::Result<Option<String>> {
    Ok(Subscription::find(subscription_id).await?.map(|s| s.status))
}

#[workflow]
impl FailedPaymentRecovery {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("notify billing owner", async {
            if let Some(subscription) = Subscription::find(self.subscription_id).await?
                && let Some(organization) =
                    Organization::find(subscription.organization_id).await?
            {
                notify::notify_user(
                    organization.owner_id,
                    Some(organization.id),
                    "Payment failed",
                    "A subscription payment failed. Update the payment method before the grace period ends to avoid suspension.",
                )
                .await?;
            }

            Ok::<(), laravel::Error>(())
        })
        .await?;

        run.sleep(3.days()).await?;

        if status_of(self.subscription_id).await?.as_deref() == Some("active") {
            return Ok(());
        }

        run.sleep(4.days()).await?;

        run.step("suspend after grace", async {
            if let Some(subscription) = Subscription::find(self.subscription_id).await?
                && subscription.status == SubscriptionStatus::PastDue.as_str()
            {
                billing::transition(subscription, SubscriptionStatus::Expired).await?;
            }

            Ok::<(), laravel::Error>(())
        })
        .await?;

        Ok(())
    }
}
