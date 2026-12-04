use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};

use crate::actions::billing;
use crate::models::{Organization, Subscription};
use crate::support::billing::SubscriptionStatus;

/// Organization deletion (SPEC-013 Workflow 5): a grace period during
/// which the request can be withdrawn (deletion_requested_at cleared),
/// then subscriptions are canceled and the organization row is deleted
/// (memberships, projects, invitations and file rows cascade; stored
/// blobs are reclaimed by the orphan-cleanup job, SPEC-014 T-004).
#[derive(Queueable)]
pub struct DeleteOrganization {
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
}

#[workflow]
impl DeleteOrganization {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.sleep(7.days()).await?;

        let still_requested = run
            .step("confirm deletion still requested", async {
                let organization = Organization::find(self.organization_id).await?;
                Ok::<bool, laravel::Error>(organization.is_some_and(|org| org.deletion_requested_at.is_some()))
            })
            .await?;

        if !still_requested {
            return Ok(());
        }

        run.step("cancel subscriptions", async {
            let subscriptions = Subscription::query()
                .filter(Subscription::organization_id.eq(self.organization_id))
                .get()
                .await?;

            for subscription in subscriptions {
                if matches!(
                    subscription.status.as_str(),
                    "trialing" | "active" | "past_due" | "paused"
                ) {
                    billing::transition(subscription, SubscriptionStatus::Canceled).await?;
                }
            }

            Ok::<(), laravel::Error>(())
        })
        .await?;

        run.step("delete organization", async {
            if let Some(organization) = Organization::find(self.organization_id).await? {
                organization.delete().await?;
            }

            Ok::<(), laravel::Error>(())
        })
        .await?;

        Ok(())
    }
}
