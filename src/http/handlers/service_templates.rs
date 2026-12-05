//! Versioned service templates handler (SPEC-008 / R3).
//!
//! Each template carries a stable `(organization_id, code)` and monotonic
//! `version`. Publishing a new version creates a new immutable row and
//! deactivates older active versions without ever mutating checklists already
//! copied into existing work orders (`INV-008-01`).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::quotes::{active_tenant, active_write_tenant};
use crate::models::{ServiceTemplate, User};
use crate::support::authorization::Permission;
use crate::support::nexus_domain::{TemplateChecklistItem, parse_template_checklist, parse_template_checklist_lines};

#[laravel::input]
#[validate(authenticated)]
/// Payload for creating a new versioned service template (`v1`).
pub struct NewServiceTemplate {
    #[validate(required, max_length(40))]
    /// Stable code within the tenant (e.g. `CFTV-INST`).
    pub code: String,
    #[validate(required, max_length(160))]
    /// Human-readable template name.
    pub name: String,
    /// Estimated execution duration in minutes (>= 5, defaults to 60).
    pub estimated_minutes: Option<i32>,
    /// JSON array of `{"label": string, "required": bool}`.
    pub checklist_json: Option<String>,
    /// Newline-separated checklist lines (optional `?` prefix marks non-required).
    pub checklist_lines: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
/// Payload for publishing a new immutable version (`version + 1`) of a template.
pub struct NewServiceTemplateVersion {
    /// Updated name (inherits current name when omitted).
    pub name: Option<String>,
    /// Updated estimated duration in minutes (>= 5).
    pub estimated_minutes: Option<i32>,
    /// JSON array of `{"label": string, "required": bool}`.
    pub checklist_json: Option<String>,
    /// Newline-separated checklist lines.
    pub checklist_lines: Option<String>,
}

/// Lists all service templates and their versions for the active tenant.
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    let can_read = tenant.can_permission(Permission::FieldOrdersReadAll)
        || tenant.can_permission(Permission::FieldOrdersCreate)
        || tenant.can_permission(Permission::SchedulingRead);
    if !can_read {
        laravel::abort!(403, "Your role cannot view service templates.");
    }

    let rows = ServiceTemplate::query()
        .filter(ServiceTemplate::organization_id.eq(tenant.organization.id))
        .order_by(ServiceTemplate::active.desc())
        .order_by(ServiceTemplate::code.asc())
        .order_by(ServiceTemplate::version.desc())
        .limit(200)
        .get()
        .await?;

    let templates: Vec<serde_json::Value> = rows
        .iter()
        .map(|tpl| {
            let items = parse_template_checklist(&tpl.checklist_json).unwrap_or_default();
            json!({
                "id": tpl.id,
                "code": tpl.code,
                "name": tpl.name,
                "version": tpl.version,
                "estimated_minutes": tpl.estimated_minutes,
                "active": tpl.active,
                "checklist": items,
                "checklist_lines": items
                    .iter()
                    .map(|i| if i.required { i.label.clone() } else { format!("? {}", i.label) })
                    .collect::<Vec<_>>()
                    .join("\n"),
            })
        })
        .collect();

    Ok(inertia::render(
        "FieldService/ServiceTemplates",
        props! {
            templates,
            can_manage => tenant.can_permission(Permission::FieldOrdersCreate),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Creates version 1 of a service template for the active tenant.
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewServiceTemplate>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::FieldOrdersCreate) {
        laravel::abort!(403, "Your role cannot manage service templates.");
    }

    let code = normalize_template_code(&input.code)?;
    let name = input.name.trim().to_string();
    if name.is_empty() {
        laravel::abort!(422, "Template name is required.");
    }
    let estimated_minutes = input.estimated_minutes.unwrap_or(60);
    if !(5..=1440).contains(&estimated_minutes) {
        laravel::abort!(422, "Estimated duration must be between 5 and 1440 minutes.");
    }

    let items = extract_checklist(input.checklist_json.as_deref(), input.checklist_lines.as_deref())?;
    let checklist_json = serde_json::to_string(&items).expect("valid checklist json");

    let org_id = tenant.organization.id;
    let user_id = user.id;

    db::transaction_with_attempts(3, async |_| {
        let existing = ServiceTemplate::first_where(
            ServiceTemplate::organization_id.eq(org_id) & ServiceTemplate::code.eq(code.as_str()),
        )
        .await?;
        if existing.is_some() {
            laravel::abort!(
                422,
                "A service template with this code already exists; publish a new version instead."
            );
        }

        let created = create!(ServiceTemplate {
            organization_id: org_id,
            code: code.clone(),
            name: name.clone(),
            version: 1,
            estimated_minutes: estimated_minutes,
            checklist_json: checklist_json.clone(),
            active: true,
        })
        .await?;

        audit::record(
            Some(user_id),
            Some(org_id),
            "service_template.created",
            "service_template",
            Some(created.id),
        )
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::back())
}

/// Publishes a new immutable version (`max_version + 1`) of an existing template
/// and deactivates prior versions without altering existing work orders.
pub async fn new_version(
    user: Authenticated<User>,
    session: Session,
    template: ServiceTemplate,
    Valid(input): Valid<NewServiceTemplateVersion>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if template.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::FieldOrdersCreate) {
        laravel::abort!(403, "Your role cannot manage service templates.");
    }

    let next_name = input
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| template.name.clone());
    let next_minutes = input.estimated_minutes.unwrap_or(template.estimated_minutes);
    if !(5..=1440).contains(&next_minutes) {
        laravel::abort!(422, "Estimated duration must be between 5 and 1440 minutes.");
    }

    let items = if input.checklist_json.is_some() || input.checklist_lines.is_some() {
        extract_checklist(input.checklist_json.as_deref(), input.checklist_lines.as_deref())?
    } else {
        parse_template_checklist(&template.checklist_json).unwrap_or_default()
    };
    let checklist_json = serde_json::to_string(&items).expect("valid checklist json");

    let org_id = tenant.organization.id;
    let user_id = user.id;
    let code = template.code.clone();

    db::transaction_with_attempts(3, async |_| {
        let family = ServiceTemplate::query()
            .filter(ServiceTemplate::organization_id.eq(org_id) & ServiceTemplate::code.eq(code.as_str()))
            .lock_for_update()
            .get()
            .await?;

        let max_version = family.iter().map(|t| t.version).max().unwrap_or(0);
        for mut old in family {
            if old.active {
                update!(old { active: false }).await?;
            }
        }

        let created = create!(ServiceTemplate {
            organization_id: org_id,
            code: code.clone(),
            name: next_name.clone(),
            version: max_version + 1,
            estimated_minutes: next_minutes,
            checklist_json: checklist_json.clone(),
            active: true,
        })
        .await?;

        audit::record(
            Some(user_id),
            Some(org_id),
            "service_template.version_created",
            "service_template",
            Some(created.id),
        )
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::back())
}

/// Toggles active availability of a template version.
pub async fn toggle(
    user: Authenticated<User>,
    session: Session,
    mut template: ServiceTemplate,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if template.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::FieldOrdersCreate) {
        laravel::abort!(403, "Your role cannot manage service templates.");
    }

    let next_active = !template.active;
    update!(template { active: next_active }).await?;
    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        if next_active {
            "service_template.activated"
        } else {
            "service_template.deactivated"
        },
        "service_template",
        Some(template.id),
    )
    .await?;

    Ok(Redirect::back())
}

fn normalize_template_code(raw: &str) -> laravel::Result<String> {
    let code = raw.trim().to_ascii_uppercase();
    if code.is_empty() || code.len() > 40 || !code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        laravel::abort!(
            422,
            "Template code must use letters, digits, '-' or '_' (max 40 chars)."
        );
    }
    Ok(code)
}

fn extract_checklist(
    checklist_json: Option<&str>,
    checklist_lines: Option<&str>,
) -> laravel::Result<Vec<TemplateChecklistItem>> {
    if let Some(raw_json) = checklist_json.map(str::trim).filter(|s| !s.is_empty()) {
        return match parse_template_checklist(raw_json) {
            Ok(items) => Ok(items),
            Err(msg) => laravel::abort!(422, "{msg}"),
        };
    }
    if let Some(raw_lines) = checklist_lines.map(str::trim).filter(|s| !s.is_empty()) {
        return match parse_template_checklist_lines(raw_lines) {
            Ok(items) => Ok(items),
            Err(msg) => laravel::abort!(422, "{msg}"),
        };
    }
    laravel::abort!(422, "Provide at least one checklist item.");
}
