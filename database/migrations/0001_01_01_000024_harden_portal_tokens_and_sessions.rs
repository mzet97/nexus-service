//! Migration: harden customer portal tokens (expiry, single-use, revocation,
//! scope) and create isolated portal sessions (SPEC-032, FIND-001). Forward-only.

use laravel::db::AnyTransaction;

/// Alters `portal_tokens` for secure magic-link issuance and creates `portal_sessions`.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("portal_tokens", |table| {
            table.timestamp("expires_at").nullable();
            table.timestamp("used_at").nullable();
            table.timestamp("revoked_at").nullable();
            table.string("scope").default("portal.read_decide");
            table.big_integer("created_by_user_id").nullable();
        })
        .await?;

    tx.schema()
        .create("portal_sessions", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .cascade_on_delete();
            table.foreign_id("customer_id").constrained().cascade_on_delete();
            table.string("token_hash").unique();
            table.string("scope").default("portal.read_decide");
            table.timestamp("expires_at").index();
            table.timestamp("revoked_at").nullable();
            table.timestamp("last_seen_at").nullable();
            table.timestamps();
            table.index(["organization_id", "customer_id"]);
        })
        .await
}
