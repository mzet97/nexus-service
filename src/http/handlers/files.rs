use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage;
use laravel::time::ToSpan;
use serde_json::json;

use crate::actions::{audit, billing};
use crate::models::{StoredFile, User};
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
/// New file.
pub struct NewFile {
    #[validate(required, max_length(255))]
    /// Display name.
    pub name: String,
    /// Base64-encoded content (API uploads). Multipart form uploads use
    /// the same authorization and limit rules when added to the web UI.
    #[validate(required)]
    pub content_base64: String,
    /// Content type.
    pub content_type: Option<String>,
}

fn tenant_file(file: &StoredFile, tenant: &TenantContext) -> laravel::Result<()> {
    if file.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }

    Ok(())
}

/// Api index.
pub async fn api_index(user: Authenticated<User>) -> laravel::Result<Json<Vec<StoredFile>>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    let files = StoredFile::query()
        .filter(StoredFile::organization_id.eq(tenant.organization.id))
        .order_by(StoredFile::id.desc())
        .get()
        .await?;

    Ok(Json(files))
}

/// Api store.
pub async fn api_store(user: Authenticated<User>, Valid(input): Valid<NewFile>) -> laravel::Result<Json<StoredFile>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if !tenant.can("files.write") {
        laravel::abort!(403, "Your role cannot upload files.");
    }

    // Storage keys are server-generated; names with separators or
    // traversal segments are rejected, never sanitized silently.
    if input.name.contains('/') || input.name.contains('\\') || input.name.contains("..") {
        laravel::abort!(422, "Invalid file name.");
    }

    use base64::Engine;
    let bytes = match base64::engine::general_purpose::STANDARD.decode(&input.content_base64) {
        Ok(bytes) => bytes,
        Err(_) => laravel::abort!(422, "content_base64 is not valid base64."),
    };
    let size = bytes.len() as i64;

    let plan = billing::plan_for_organization(tenant.organization.id).await?;
    if let Some(Some(limit)) = plan.limits.get("storage.max_bytes") {
        let used: i64 = StoredFile::query()
            .filter(StoredFile::organization_id.eq(tenant.organization.id))
            .get()
            .await?
            .iter()
            .map(|f| f.size_bytes)
            .sum();
        if used + size > *limit {
            laravel::abort!(422, "Storage limit reached for the current plan.");
        }
    }

    let key = format!(
        "tenants/{}/{}/{}",
        tenant.organization.id,
        laravel::str::random(16),
        input.name
    );

    storage::put(&key, bytes).await?;

    let file = create!(StoredFile {
        organization: &tenant.organization,
        user: &*user,
        name: &input.name,
        storage_key: key,
        size_bytes: size,
        content_type: input.content_type.clone(),
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "file.uploaded",
        "file",
        Some(file.id),
    )
    .await?;

    Ok(Json(file))
}

/// Api download.
pub async fn api_download(user: Authenticated<User>, file: StoredFile) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    tenant_file(&file, &tenant)?;
    if !tenant.can("files.read") {
        laravel::abort!(403, "Your role cannot read files.");
    }

    // Private files are reached only through short-lived signed URLs.
    let url = storage::temporary_url(&file.storage_key, 5.minutes()).await?;

    Ok(Json(json!({ "url": url, "expires_in_seconds": 300 })))
}

/// Api destroy.
pub async fn api_destroy(user: Authenticated<User>, file: StoredFile) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    tenant_file(&file, &tenant)?;
    if !tenant.can("files.write") {
        laravel::abort!(403, "Your role cannot delete files.");
    }

    let key = file.storage_key.clone();
    let file_id = file.id;
    let file = file;
    file.delete().await?;
    storage::delete(&key).await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "file.deleted",
        "file",
        Some(file_id),
    )
    .await?;

    Ok(Json(json!({ "deleted": file_id })))
}

// ---- Web pages ----

use laravel::http::UploadedFile as HttpUploadedFile;
use laravel::inertia::{self, props};

#[laravel::input]
#[validate(authenticated)]
/// Web upload.
pub struct WebUpload {
    /// File.
    pub file: HttpUploadedFile,
}

/// Web page.
pub async fn web_page(user: Authenticated<User>) -> laravel::Result<laravel::inertia::Page> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    let files = StoredFile::query()
        .filter(StoredFile::organization_id.eq(tenant.organization.id))
        .order_by(StoredFile::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Files/Index",
        props! { files, organization => &tenant.organization },
    ))
}

/// Web store.
pub async fn web_store(user: Authenticated<User>, Valid(input): Valid<WebUpload>) -> laravel::Result<Redirect> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if !tenant.can("files.write") {
        laravel::abort!(403, "Your role cannot upload files.");
    }

    let name = input.file.client_name().to_string();
    if name.contains("..") {
        laravel::abort!(422, "Invalid file name.");
    }

    let bytes = input.file.bytes().await?;
    let size = bytes.len() as i64;

    let plan = billing::plan_for_organization(tenant.organization.id).await?;
    if let Some(Some(limit)) = plan.limits.get("storage.max_bytes") {
        let used: i64 = StoredFile::query()
            .filter(StoredFile::organization_id.eq(tenant.organization.id))
            .get()
            .await?
            .iter()
            .map(|f| f.size_bytes)
            .sum();
        if used + size > *limit {
            laravel::abort!(422, "Storage limit reached for the current plan.");
        }
    }

    let key = format!(
        "tenants/{}/{}/{}",
        tenant.organization.id,
        laravel::str::random(16),
        name
    );
    storage::put(&key, bytes).await?;

    let file = create!(StoredFile {
        organization: &tenant.organization,
        user: &*user,
        name: &name,
        storage_key: key,
        size_bytes: size,
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "file.uploaded",
        "file",
        Some(file.id),
    )
    .await?;

    Ok(Redirect::back().with("status", "File uploaded."))
}

/// Web download.
pub async fn web_download(user: Authenticated<User>, file: StoredFile) -> laravel::Result<Redirect> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    tenant_file(&file, &tenant)?;

    let url = storage::temporary_url(&file.storage_key, 5.minutes()).await?;

    Ok(Redirect::to(&url))
}

/// Web destroy.
pub async fn web_destroy(user: Authenticated<User>, file: StoredFile) -> laravel::Result<Redirect> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    tenant_file(&file, &tenant)?;
    if !tenant.can("files.write") {
        laravel::abort!(403, "Your role cannot delete files.");
    }

    let key = file.storage_key.clone();
    let file = file;
    file.delete().await?;
    storage::delete(&key).await?;

    Ok(Redirect::back().with("status", "File deleted."))
}
