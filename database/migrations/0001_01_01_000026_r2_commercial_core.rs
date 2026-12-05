//! Migration: R2 Commercial Core — CRM extensions (legal_name, status, archived_at,
//! tags, notes), Catalog items, Sales pipeline opportunities, and Multi-item /
//! Revisionable Quotes (SPEC-004, SPEC-005). Forward-only.

use laravel::db::{AnyTransaction, col};

/// Extends CRM & Quotes and creates `catalog_items` and `sales_opportunities`.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("customers", |table| {
            table.string("legal_name").nullable();
            table.string("status").default("active");
            table.timestamp("archived_at").nullable();
            table.string("tags").nullable();
            table.text("notes").nullable();
            table.index(["organization_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("catalog_items", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            // product | service
            table.string("kind").default("service");
            table.string("sku").nullable();
            table.string("name");
            table.text("description").nullable();
            table.string("unit").default("un");
            table.big_integer("cost_cents").default(0);
            table.big_integer("price_cents").default(0);
            table.string("currency").default("BRL");
            table.integer("estimated_minutes").nullable();
            table.boolean("track_inventory").default(false);
            table.boolean("active").default(true);
            table.timestamps();

            table.check("catalog_items_cost_non_negative", col("cost_cents").ge(0));
            table.check("catalog_items_price_non_negative", col("price_cents").ge(0));
            table.unique(["organization_id", "sku"]).name("catalog_items_org_sku_unique");
            table.index(["organization_id", "kind"]);
            table.index(["organization_id", "active"]);
        })
        .await?;

    tx.schema()
        .alter("quotes", |table| {
            table.string("quote_number").nullable();
            table.big_integer("service_location_id").nullable();
            table.big_integer("owner_user_id").nullable();
            table.integer("revision").default(1);
            table.big_integer("parent_quote_id").nullable();
            table.big_integer("subtotal_cents").default(0);
            table.big_integer("discount_cents").default(0);
            table.big_integer("cost_total_cents").default(0);
            table.string("valid_until").nullable();
            table.text("payment_terms").nullable();
            table.string("execution_deadline").nullable();
            table.text("notes").nullable();
            table.text("terms").nullable();

            table
                .foreign(["service_location_id"])
                .references("service_locations", ["id"])
                .null_on_delete();
            table
                .foreign(["owner_user_id"])
                .references("users", ["id"])
                .null_on_delete();
            table
                .foreign(["parent_quote_id"])
                .references("quotes", ["id"])
                .null_on_delete();
            table.check("quotes_subtotal_non_negative", col("subtotal_cents").ge(0));
            table.check("quotes_discount_non_negative", col("discount_cents").ge(0));
            table.check("quotes_cost_non_negative", col("cost_total_cents").ge(0));
            table.index(["organization_id", "quote_number"]);
        })
        .await?;

    tx.schema()
        .alter("quote_items", |table| {
            table.big_integer("catalog_item_id").nullable();
            table.string("kind").default("service");
            table.string("unit").default("un");
            table.big_integer("unit_cost_cents").default(0);
            table.big_integer("discount_cents").default(0);
            table.integer("sort_order").default(0);

            table
                .foreign(["catalog_item_id"])
                .references("catalog_items", ["id"])
                .null_on_delete();
            table.check("quote_items_cost_non_negative", col("unit_cost_cents").ge(0));
            table.check("quote_items_discount_non_negative", col("discount_cents").ge(0));
        })
        .await?;

    tx.schema()
        .create("sales_opportunities", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table
                .foreign_id("customer_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table
                .foreign_id("owner_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("title");
            table.string("lead_name").nullable();
            table.string("lead_email").nullable();
            table.string("lead_phone").nullable();
            table.string("source").default("whatsapp");
            // lead | qualified | proposal | negotiation | won | lost
            table.string("stage").default("lead");
            table.big_integer("estimated_cents").default(0);
            table.string("currency").default("BRL");
            table.string("expected_close_date").nullable();
            table.text("lost_reason").nullable();
            table
                .foreign_id("converted_quote_id")
                .nullable()
                .references("quotes")
                .null_on_delete();
            table.timestamps();

            table.check(
                "sales_opportunities_estimated_non_negative",
                col("estimated_cents").ge(0),
            );
            table
                .unique(["converted_quote_id"])
                .name("sales_opportunities_converted_quote_unique");
            table.index(["organization_id", "stage"]);
        })
        .await
}
