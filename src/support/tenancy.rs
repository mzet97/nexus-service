//! Tenant context (SPEC-004 design, Pro M2).
//!
//! The tenant is always resolved from an authenticated user membership —
//! never trusted from a client-supplied id alone. Handlers and jobs must
//! carry this context explicitly; cross-tenant existence is hidden (404).

use crate::models::{Organization, OrganizationMembership, User};

#[derive(Debug, Clone)]
/// Tenant context.
pub struct TenantContext {
    /// Organization.
    pub organization: Organization,
    /// Role within the organization (owner/admin/billing/member/viewer).
    pub role: String,
}

impl TenantContext {
    /// For user.
    pub async fn for_user(user: &User, organization_id: i64) -> laravel::Result<Option<Self>> {
        let membership = OrganizationMembership::first_where(
            OrganizationMembership::organization_id.eq(organization_id) & OrganizationMembership::user_id.eq(user.id),
        )
        .await?;

        let Some(membership) = membership else {
            return Ok(None);
        };

        let organization = Organization::find(organization_id).await?;

        Ok(organization.map(|organization| Self {
            role: membership.role.clone(),
            organization,
        }))
    }

    /// The user's first membership organization, provisioning the initial
    /// organization (Community -> Pro upgrade) when none exists yet.
    pub async fn initial_for_user(user: &User) -> laravel::Result<Self> {
        let organization = crate::actions::tenancy::ensure_initial_organization(user).await?;
        let membership = OrganizationMembership::first_where(
            OrganizationMembership::organization_id.eq(organization.id) & OrganizationMembership::user_id.eq(user.id),
        )
        .await?;

        Ok(Self {
            role: membership.map(|m| m.role).unwrap_or_else(|| "owner".to_string()),
            organization,
        })
    }

    /// Tenant stored in the session by the organization switcher.
    /// A session value is honored only when membership still exists;
    /// otherwise it falls back to the initial organization.
    pub async fn active_for_user(user: &User, session_organization_id: Option<i64>) -> laravel::Result<Self> {
        if let Some(organization_id) = session_organization_id
            && let Some(context) = Self::for_user(user, organization_id).await?
        {
            return Ok(context);
        }

        Self::initial_for_user(user).await
    }

    /// Can.
    pub fn can(&self, permission: &str) -> bool {
        // RBAC matrix expands in SPEC-005; owners/admins hold all current permissions.
        match self.role.as_str() {
            "owner" | "admin" => true,
            "billing" => matches!(permission, "billing.read" | "billing.manage" | "organization.read"),
            "member" => matches!(
                permission,
                "organization.read"
                    | "projects.read"
                    | "projects.write"
                    | "files.read"
                    | "files.write"
                    | "crm.read"
                    | "crm.write"
            ),
            _ => matches!(
                permission,
                "organization.read" | "projects.read" | "files.read" | "crm.read"
            ),
        }
    }
}
