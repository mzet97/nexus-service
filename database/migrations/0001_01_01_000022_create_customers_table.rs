//! Migration: create customers table (Nexus CRM, SPEC-004). Forward-only.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customers", |table| {
            table.id();
            table.big_integer("organization_id").index();
            table.string("name");
            // company | individual (pessoa jurídica / física)
            table.string("kind").default("company");
            table.string("email").nullable();
            table.string("phone").nullable();
            // CPF/CNPJ or other tax id, as provided by the customer.
            table.string("document").nullable();
            table.timestamps();
        })
        .await
}
