use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};

use crate::actions::billing;
use crate::models::Subscription;
use crate::support::billing::SubscriptionStatus;

/// Trial lifecycle (SPEC-013 Workflow 2): after the trial window, a
/// still-trialing subscription converts to active (first charge at the
/// provider); one canceled during the trial is left alone.
#[derive(Queueable)]
pub struct TrialLifecycle {
    /// Subscription id.
    pub subscription_id: i64,
}

#[workflow]
impl TrialLifecycle {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.sleep(14.days()).await?;

        run.step("convert trial", async {
            let subscription = Subscription::find_or_fail(self.subscription_id).await?;

            if subscription.status == SubscriptionStatus::Trialing.as_str() {
                billing::transition(subscription, SubscriptionStatus::Active).await?;
            }

            Ok::<(), laravel::Error>(())
        })
        .await?;

        Ok(())
    }
}
