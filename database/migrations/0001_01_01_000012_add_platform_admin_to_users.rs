//! Migration: 01 01 000012 add platform admin to users. Forward-only; never edit after release.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("is_platform_admin").default(false);
        })
        .await
}
