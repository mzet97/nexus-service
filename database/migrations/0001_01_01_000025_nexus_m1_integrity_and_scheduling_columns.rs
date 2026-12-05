//! Migration: referential integrity, unique quote conversion, check constraints,
//! optimistic versioning, currency, and UTC+IANA scheduling columns on Nexus M1
//! tables (SPEC-035, FIND-004, FIND-005, FIND-006, FIND-014). Forward-only.

use laravel::db::{AnyTransaction, col};

/// Adds constraints, versioning, currency, and scheduling columns to Nexus M1 tables.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("customers", |table| {
            table
                .foreign(["organization_id"])
                .references("organizations", ["id"])
                .restrict_on_delete();
        })
        .await?;

    tx.schema()
        .alter("customer_contacts", |table| {
            table
                .foreign(["organization_id"])
                .references("organizations", ["id"])
                .cascade_on_delete();
            table
                .foreign(["customer_id"])
                .references("customers", ["id"])
                .cascade_on_delete();
        })
        .await?;

    tx.schema()
        .alter("service_locations", |table| {
            table
                .foreign(["organization_id"])
                .references("organizations", ["id"])
                .cascade_on_delete();
            table
                .foreign(["customer_id"])
                .references("customers", ["id"])
                .cascade_on_delete();
        })
        .await?;

    tx.schema()
        .alter("quotes", |table| {
            table.string("currency").default("BRL");
            table.integer("version").default(1);
            table.timestamp("approved_at").nullable();
            table.big_integer("approved_by_user_id").nullable();
            table.string("approval_channel").nullable();
            table
                .foreign(["organization_id"])
                .references("organizations", ["id"])
                .restrict_on_delete();
            table
                .foreign(["customer_id"])
                .references("customers", ["id"])
                .restrict_on_delete();
            table.check("quotes_total_cents_non_negative", col("total_cents").ge(0));
            table.index(["organization_id", "status"]);
        })
        .await?;

    tx.schema()
        .alter("quote_items", |table| {
            table
                .foreign(["organization_id"])
                .references("organizations", ["id"])
                .cascade_on_delete();
            table
                .foreign(["quote_id"])
                .references("quotes", ["id"])
                .cascade_on_delete();
            table.check("quote_items_quantity_positive", col("quantity").ge(1));
            table.check("quote_items_unit_price_non_negative", col("unit_price_cents").ge(0));
        })
        .await?;

    tx.schema()
        .alter("work_orders", |table| {
            table.integer("version").default(1);
            table.timestamp("scheduled_start_at").nullable();
            table.timestamp("scheduled_end_at").nullable();
            table.string("timezone").default("America/Sao_Paulo");
            table.timestamp("completed_at").nullable();
            table
                .foreign(["organization_id"])
                .references("organizations", ["id"])
                .restrict_on_delete();
            table
                .foreign(["customer_id"])
                .references("customers", ["id"])
                .restrict_on_delete();
            table
                .foreign(["service_location_id"])
                .references("service_locations", ["id"])
                .null_on_delete();
            table
                .foreign(["quote_id"])
                .references("quotes", ["id"])
                .null_on_delete();
            table
                .foreign(["assigned_user_id"])
                .references("users", ["id"])
                .null_on_delete();
            // Database-level idempotency guard: at most one work order per quote.
            table.unique(["quote_id"]).name("work_orders_quote_id_unique");
            table.index(["organization_id", "status"]);
            table.index(["organization_id", "assigned_user_id"]);
        })
        .await?;

    tx.schema()
        .alter("work_order_checklist_items", |table| {
            table.integer("version").default(1);
            table.string("last_operation_id").nullable();
            table
                .foreign(["organization_id"])
                .references("organizations", ["id"])
                .cascade_on_delete();
            table
                .foreign(["work_order_id"])
                .references("work_orders", ["id"])
                .cascade_on_delete();
        })
        .await?;

    tx.schema()
        .alter("portal_tokens", |table| {
            table
                .foreign(["organization_id"])
                .references("organizations", ["id"])
                .cascade_on_delete();
            table
                .foreign(["customer_id"])
                .references("customers", ["id"])
                .cascade_on_delete();
        })
        .await
}
