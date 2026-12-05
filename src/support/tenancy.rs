//! Tenant context (SPEC-004, SPEC-032).
//!
//! The tenant is always resolved from an authenticated user membership —
//! never trusted from a client-supplied id alone. Handlers and jobs must
//! carry this context explicitly; cross-tenant existence is hidden (404).
//! Write operations tied to an explicit session organization refuse to
//! silently fall back to a different tenant.

use crate::models::{Organization, OrganizationMembership, User};
use crate::support::authorization::{Permission, Role};

#[derive(Debug, Clone)]
/// Tenant context.
pub struct TenantContext {
    /// Organization.
    pub organization: Organization,
    /// Role within the organization (persisted slug).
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
    /// For read surfaces: falls back to the initial organization if the
    /// session value is stale or absent.
    pub async fn active_for_user(user: &User, session_organization_id: Option<i64>) -> laravel::Result<Self> {
        if let Some(organization_id) = session_organization_id
            && let Some(context) = Self::for_user(user, organization_id).await?
        {
            return Ok(context);
        }

        Self::initial_for_user(user).await
    }

    /// Strict tenant resolution for write operations (SPEC-032): when a
    /// session explicitly targets an organization id, refuses to silently
    /// fall back to another organization if membership was revoked.
    pub async fn active_for_write(user: &User, session_organization_id: Option<i64>) -> laravel::Result<Self> {
        if let Some(organization_id) = session_organization_id {
            match Self::for_user(user, organization_id).await? {
                Some(context) => return Ok(context),
                None => laravel::abort!(403, "Your membership in the active organization is no longer valid."),
            }
        }

        Self::initial_for_user(user).await
    }

    /// Parsed typed role; unknown role slugs fail closed (`None`).
    pub fn role_enum(&self) -> Option<Role> {
        Role::parse(&self.role)
    }

    /// Checks a typed domain permission against the tenant role matrix.
    pub fn can_permission(&self, permission: Permission) -> bool {
        self.role_enum().map(|role| role.grants(permission)).unwrap_or(false)
    }

    /// Legacy string-based permission check kept for inherited SaaS Kit
    /// handlers; delegates to the typed RBAC matrix whenever possible.
    pub fn can(&self, permission: &str) -> bool {
        if let Some(typed) = Permission::from_legacy(permission) {
            return self.can_permission(typed);
        }
        matches!(self.role.as_str(), "owner" | "admin")
    }
}
