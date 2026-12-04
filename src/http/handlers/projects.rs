use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

#[cfg(feature = "pro")]
use crate::actions::audit;
use crate::models::{Project, User};
#[cfg(feature = "pro")]
use crate::support::billing::within_limit;
#[cfg(feature = "pro")]
use crate::support::tenancy::TenantContext;

#[laravel::input(fills = Project)]
#[validate(authenticated)]
/// New project.
pub struct NewProject {
    #[validate(required, max_length(255))]
    /// Display name.
    pub name: String,
    /// Description.
    pub description: Option<String>,
}

#[cfg(feature = "pro")]
async fn tenant(user: &User) -> laravel::Result<TenantContext> {
    TenantContext::initial_for_user(user).await
}

#[cfg(feature = "pro")]
async fn active_tenant(user: &User, session: &Session) -> laravel::Result<TenantContext> {
    let active: Option<i64> = session.get(crate::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY);
    TenantContext::active_for_user(user, active).await
}

#[cfg(feature = "pro")]
async fn check_project_limit(organization_id: i64, used: i64) -> laravel::Result<()> {
    let plan = crate::actions::billing::plan_for_organization(organization_id).await?;
    if !within_limit(&plan, "projects.max", used) {
        laravel::abort!(422, "Project limit reached for the current plan.");
    }

    Ok(())
}

#[cfg(feature = "pro")]
/// Index.
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    let projects = Project::query()
        .filter(Project::organization_id.eq(tenant.organization.id))
        .order_by(Project::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Projects/Index",
        props! { projects, organization => &tenant.organization, "locale" => crate::http::handlers::profile::locale_for(&user).await },
    ))
}

#[cfg(not(feature = "pro"))]
/// Index.
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    // Community edition: single-tenant, owner-scoped projects.
    let projects = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Projects/Index",
        props! { projects, organization => serde_json::json!({ "name": "Personal", "slug": "personal" }), "locale" => crate::http::handlers::profile::locale_for(&user).await },
    ))
}

#[cfg(feature = "pro")]
/// Store.
pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewProject>) -> laravel::Result<Redirect> {
    let tenant = tenant(&user).await?;
    if !tenant.can("projects.write") {
        laravel::abort!(403, "Your role cannot create projects.");
    }

    let used = Project::query()
        .filter(Project::organization_id.eq(tenant.organization.id))
        .count()
        .await?;
    check_project_limit(tenant.organization.id, used as i64).await?;

    let project = create!(Project {
        user: &*user,
        organization_id: Some(tenant.organization.id),
        status: "active",
        ..input
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "project.created",
        "project",
        Some(project.id),
    )
    .await?;

    Ok(Redirect::route(index, ()))
}

#[cfg(not(feature = "pro"))]
/// Store.
pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewProject>) -> laravel::Result<Redirect> {
    create!(Project {
        user: &*user,
        status: "active",
        ..input
    })
    .await?;

    Ok(Redirect::route(index, ()))
}

#[cfg(feature = "pro")]
/// Destroy.
pub async fn destroy(user: Authenticated<User>, session: Session, project: Project) -> laravel::Result<Redirect> {
    let tenant = active_tenant(&user, &session).await?;
    let in_tenant = project.organization_id == Some(tenant.organization.id);
    if !in_tenant && project.user_id != user.id {
        laravel::abort!(404);
    }
    if !tenant.can("projects.write") && project.user_id != user.id {
        laravel::abort!(403, "Your role cannot delete projects.");
    }

    let project_id = project.id;
    let project = project;
    project.delete().await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "project.deleted",
        "project",
        Some(project_id),
    )
    .await?;

    Ok(Redirect::route(index, ()))
}

#[cfg(not(feature = "pro"))]
/// Destroy.
pub async fn destroy(user: Authenticated<User>, project: Project) -> laravel::Result<Redirect> {
    if project.user_id != user.id {
        laravel::abort!(404);
    }

    let project = project;
    project.delete().await?;

    Ok(Redirect::route(index, ()))
}

#[cfg(feature = "pro")]
/// Api index.
pub async fn api_index(user: Authenticated<User>) -> laravel::Result<Json<Vec<Project>>> {
    let tenant = tenant(&user).await?;
    let projects = Project::query()
        .filter(Project::organization_id.eq(tenant.organization.id))
        .order_by(Project::id.desc())
        .get()
        .await?;

    Ok(Json(projects))
}

#[cfg(not(feature = "pro"))]
/// Api index.
pub async fn api_index(user: Authenticated<User>) -> laravel::Result<Json<Vec<Project>>> {
    let projects = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::id.desc())
        .get()
        .await?;

    Ok(Json(projects))
}

#[cfg(feature = "pro")]
/// Api store.
pub async fn api_store(
    user: Authenticated<User>,
    form: laravel::validation::ValidRequest<NewProject>,
) -> laravel::Result<Json<Project>> {
    let (input, request) = form.into_parts();
    let tenant = tenant(&user).await?;

    // Metered API usage (SPEC-009): clients may send Idempotency-Key so
    // retried creates do not double-count.
    let idempotency_key = request
        .header("idempotency-key")
        .map(str::to_string)
        .unwrap_or_else(|| laravel::str::random(32));
    crate::actions::metering::consume(tenant.organization.id, "api.requests.monthly", 1, &idempotency_key).await?;

    if !tenant.can("projects.write") {
        laravel::abort!(403, "Your role cannot create projects.");
    }

    let used = Project::query()
        .filter(Project::organization_id.eq(tenant.organization.id))
        .count()
        .await?;
    check_project_limit(tenant.organization.id, used as i64).await?;

    let project = create!(Project {
        user: &*user,
        organization_id: Some(tenant.organization.id),
        status: "active",
        ..input
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "project.created",
        "project",
        Some(project.id),
    )
    .await?;

    crate::actions::webhooks::dispatch_event(
        tenant.organization.id,
        "project.created",
        serde_json::json!({ "id": project.id, "name": project.name }),
    )
    .await?;

    // Realtime is an enhancement, never a reason to fail the request:
    // delivery rides the queue and retries there; publish failures are
    // logged, not propagated.
    let event = crate::events::ProjectCreated {
        organization_id: tenant.organization.id,
        project_id: project.id,
        name: project.name.clone(),
    };
    if let Err(error) = event.dispatch().await {
        tracing::warn!(%error, "ProjectCreated broadcast failed");
    }

    Ok(Json(project))
}

#[cfg(not(feature = "pro"))]
/// Api store.
pub async fn api_store(user: Authenticated<User>, Valid(input): Valid<NewProject>) -> laravel::Result<Json<Project>> {
    let project = create!(Project {
        user: &*user,
        status: "active",
        ..input
    })
    .await?;

    Ok(Json(project))
}
