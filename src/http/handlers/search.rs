use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Organization, OrganizationMembership, Project, StoredFile, User};
use crate::support::tenancy::TenantContext;

#[laravel::query]
/// Search query.
pub struct SearchQuery {
    #[serde(default)]
    /// Q.
    pub q: String,
}

/// Tenant- and RBAC-filtered search (SPEC-019). Filters are applied in
/// the queries themselves — results, snippets and counts can never
/// include foreign tenants. Uses escaped substring matching; the native
/// full-text engine is evaluated separately in the spec's research.
pub async fn api_search(
    user: Authenticated<User>,
    Query(search): Query<SearchQuery>,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    let q = search.q.trim().to_string();

    if q.is_empty() {
        return Ok(Json(json!({ "projects": [], "files": [], "organizations": [] })));
    }

    let projects = if tenant.can("projects.read") {
        Project::query()
            .filter(Project::organization_id.eq(tenant.organization.id) & Project::name.contains(&q))
            .order_by(Project::id.desc())
            .limit(20)
            .get()
            .await?
    } else {
        Vec::new()
    };

    let files = if tenant.can("files.read") {
        StoredFile::query()
            .filter(StoredFile::organization_id.eq(tenant.organization.id) & StoredFile::name.contains(&q))
            .order_by(StoredFile::id.desc())
            .limit(20)
            .get()
            .await?
    } else {
        Vec::new()
    };

    let memberships = OrganizationMembership::query()
        .filter(OrganizationMembership::user_id.eq(user.id))
        .get()
        .await?;
    let organization_ids: Vec<i64> = memberships.iter().map(|m| m.organization_id).collect();

    let organizations = Organization::query()
        .filter(Organization::id.is_in(organization_ids) & Organization::name.contains(&q))
        .order_by(Organization::id.desc())
        .limit(20)
        .get()
        .await?;

    Ok(Json(json!({
        "projects": projects,
        "files": files,
        "organizations": organizations,
    })))
}
