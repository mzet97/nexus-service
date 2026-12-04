use laravel::queue::Queueable;
use laravel::storage;
use laravel::workflow::{Run, workflow};
use serde_json::json;

use crate::models::{OrganizationMembership, Project, StoredFile};

/// Data export (SPEC-013 Workflow 4): collects the tenant's data summary,
/// stores it as a private tenant file and finishes. Access to the file
/// goes through the normal signed-download path (SPEC-014).
#[derive(Queueable)]
pub struct ExportOrganizationData {
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// User this record belongs to.
    pub user_id: i64,
}

#[workflow]
impl ExportOrganizationData {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        let summary = run
            .step("collect organization data", async {
                let projects = Project::query()
                    .filter(Project::organization_id.eq(self.organization_id))
                    .count()
                    .await?;
                let members = OrganizationMembership::query()
                    .filter(OrganizationMembership::organization_id.eq(self.organization_id))
                    .count()
                    .await?;
                let files = StoredFile::query()
                    .filter(StoredFile::organization_id.eq(self.organization_id))
                    .count()
                    .await?;

                Ok::<serde_json::Value, laravel::Error>(json!({
                    "organization_id": self.organization_id,
                    "projects": projects,
                    "members": members,
                    "files": files,
                }))
            })
            .await?;

        run.step("store export file", async {
            let key = format!(
                "tenants/{}/exports/export-{}.json",
                self.organization_id,
                laravel::str::random(12)
            );
            let body = summary.to_string();
            let size = body.len() as i64;

            storage::put(&key, body).await?;

            laravel::model::create!(StoredFile {
                organization_id: self.organization_id,
                user_id: self.user_id,
                name: "data-export.json",
                storage_key: key,
                size_bytes: size,
                content_type: Some("application/json".to_string()),
            })
            .await?;

            Ok::<(), laravel::Error>(())
        })
        .await?;

        Ok(())
    }
}
