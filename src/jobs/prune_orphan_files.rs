use laravel::queue::{Queueable, job};
use laravel::storage;

use crate::models::StoredFile;

/// Removes file records whose stored blob no longer exists (SPEC-014
/// T-004) — e.g. after organization deletion cascaded the rows' blobs
/// were removed out of band. Idempotent: a second run finds nothing.
#[derive(Queueable)]
pub struct PruneOrphanFiles;

#[job]
impl PruneOrphanFiles {
    /// Handle.
    pub async fn handle(self) -> laravel::Result<()> {
        let files = StoredFile::query().get().await?;

        for file in files {
            if storage::missing(&file.storage_key).await? {
                file.delete().await?;
            }
        }

        Ok(())
    }
}
