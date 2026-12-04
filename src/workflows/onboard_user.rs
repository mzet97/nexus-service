use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};

use crate::actions::tenancy;
use crate::models::{Project, User};

/// Durable onboarding (SPEC-013 Workflow 1, M2 demo).
///
/// Steps are persisted by the native workflow store, so the run survives
/// deploys and worker restarts. External side effects stay idempotent:
/// `ensure_initial_organization` is safe to replay.
#[derive(Queueable)]
pub struct OnboardUser {
    /// User this record belongs to.
    pub user_id: i64,
}

#[workflow]
impl OnboardUser {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("provision initial organization", async {
            let user = User::find_or_fail(self.user_id).await?;
            tenancy::ensure_initial_organization(&user).await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;

        run.sleep(3.days()).await?;

        let projects = run
            .step("count projects", async {
                let count = Project::query()
                    .filter(Project::user_id.eq(self.user_id))
                    .count()
                    .await?;
                Ok::<u64, laravel::Error>(count)
            })
            .await?;

        if projects == 0 {
            run.step("flag getting-started tips", async {
                // A mail/notification step lands with SPEC-011; the persisted
                // step itself is the auditable onboarding marker until then.
                Ok::<(), laravel::Error>(())
            })
            .await?;
        }

        Ok(())
    }
}
