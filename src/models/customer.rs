//! Customer module (Nexus CRM, SPEC-004).

use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Organization;

/// A customer of the tenant company (pessoa física ou jurídica).
/// Always organization-scoped; foreign customers are invisible (404).
#[model]
pub struct Customer {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Display name.
    pub name: String,
    /// company | individual.
    #[default]
    pub kind: String,
    /// E-mail address.
    pub email: Option<String>,
    /// Phone number.
    pub phone: Option<String>,
    /// CPF/CNPJ or other tax id, as provided.
    pub document: Option<String>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Organization.
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}

#[factory(Customer)]
/// Customer factory.
pub struct CustomerFactory;

impl CustomerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Customer> {
        create!(Customer {
            name: fake.name(),
            kind: "company",
            organization: Organization::factory(),
        })
    }
}
