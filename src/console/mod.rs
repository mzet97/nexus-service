//! Mod module.

mod inspire;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    #[cfg(feature = "pro")]
    {
        schedule.call(prune_expired_invitations).daily();
        schedule.call(prune_orphan_files).daily();
    }
}

#[cfg(feature = "pro")]
async fn prune_orphan_files() -> laravel::Result<()> {
    crate::jobs::prune_orphan_files::PruneOrphanFiles.dispatch().await?;

    Ok(())
}

#[cfg(feature = "pro")]
async fn prune_expired_invitations() -> laravel::Result<()> {
    crate::jobs::prune_expired_invitations::PruneExpiredInvitations
        .dispatch()
        .await?;

    Ok(())
}
