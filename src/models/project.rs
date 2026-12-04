use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
/// Project.
pub struct Project {
    /// Unique identifier.
    pub id: i64,
    /// User this record belongs to.
    pub user_id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: Option<i64>,
    /// Display name.
    pub name: String,
    /// Description.
    pub description: Option<String>,
    #[default]
    /// Current lifecycle status.
    pub status: String,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// User.
    pub user: BelongsTo<User>,
}

/// Project factory.
#[factory(Project)]
pub struct ProjectFactory;

impl ProjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Project> {
        create!(Project {
            name: fake.name(),
            status: "active",
            user: User::factory(),
        })
    }
}
