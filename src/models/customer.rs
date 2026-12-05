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
    /// Commercial display name.
    pub name: String,
    /// Legal name (razão social) for PJ customers.
    pub legal_name: Option<String>,
    /// company | individual.
    #[default]
    pub kind: String,
    /// active | archived.
    #[default]
    pub status: String,
    /// Timestamp when archived (soft-archive preserves commercial history).
    pub archived_at: Option<Timestamp>,
    /// E-mail address.
    pub email: Option<String>,
    /// Phone number.
    pub phone: Option<String>,
    /// Validated CPF/CNPJ or other tax id.
    pub document: Option<String>,
    /// Comma-separated tags for segmentation.
    pub tags: Option<String>,
    /// Internal CRM notes.
    pub notes: Option<String>,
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
