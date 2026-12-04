use laravel::model::create;

use crate::models::AuditLog;

/// Record.
pub async fn record(
    user_id: Option<i64>,
    organization_id: Option<i64>,
    action: &str,
    resource_type: &str,
    resource_id: Option<i64>,
) -> laravel::Result<()> {
    create!(AuditLog {
        user_id,
        organization_id,
        action,
        resource_type,
        resource_id,
    })
    .await?;

    Ok(())
}
