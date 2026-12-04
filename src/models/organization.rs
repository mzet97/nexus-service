use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{OrganizationMembership, User};

/// Roles.
pub mod roles {
    /// O w n e r.
    pub const OWNER: &str = "owner";
    /// A d m i n.
    pub const ADMIN: &str = "admin";
    /// B i l l i n g.
    pub const BILLING: &str = "billing";
    /// M e m b e r.
    pub const MEMBER: &str = "member";
    /// V i e w e r.
    pub const VIEWER: &str = "viewer";
}

#[model]
/// Organization.
pub struct Organization {
    /// Unique identifier.
    pub id: i64,
    /// User who owns this record.
    pub owner_id: i64,
    /// Display name.
    pub name: String,
    /// Slug.
    pub slug: String,
    /// Deletion requested at.
    pub deletion_requested_at: Option<Timestamp>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// Owner.
    pub owner: BelongsTo<User>,
    #[has_many]
    /// Memberships.
    pub memberships: HasMany<OrganizationMembership>,
}

/// Organization factory.
#[factory(Organization)]
pub struct OrganizationFactory;

impl OrganizationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Organization> {
        create!(Organization {
            name: fake.name(),
            slug: fake.unique().slug(),
            owner: User::factory(),
        })
    }
}
