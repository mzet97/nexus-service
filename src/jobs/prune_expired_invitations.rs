use laravel::queue::{Queueable, job};

use crate::models::OrganizationInvitation;

/// Deletes expired, never-accepted invitations (SPEC-012 slice).
/// Idempotent by construction: re-running deletes nothing twice.
/// Dispatched daily by the scheduler; also runnable directly in tests.
#[derive(Queueable)]
pub struct PruneExpiredInvitations;

#[job]
impl PruneExpiredInvitations {
    /// Handle.
    pub async fn handle(self) -> laravel::Result<()> {
        let now = laravel::now().timestamp();

        OrganizationInvitation::query()
            .filter(OrganizationInvitation::expires_at.lt(now) & OrganizationInvitation::accepted_at.is_null())
            .delete()
            .await?;

        Ok(())
    }
}
