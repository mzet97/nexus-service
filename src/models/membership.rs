use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Organization, User};

#[model(table = "organization_memberships")]
/// Organization membership.
pub struct OrganizationMembership {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// User this record belongs to.
    pub user_id: i64,
    #[default]
    /// Role within the organization (owner/admin/billing/member/viewer).
    pub role: String,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// Organization.
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    /// User.
    pub user: BelongsTo<User>,
}

/// Organization membership factory.
#[factory(OrganizationMembership)]
pub struct OrganizationMembershipFactory;

impl OrganizationMembershipFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<OrganizationMembership> {
        create!(OrganizationMembership {
            role: "member",
            organization: Organization::factory(),
            user: User::factory(),
        })
    }
}
