//! Migration: Nexus M1 tables — contacts, locations, quotes, work orders. Forward-only.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customer_contacts", |table| {
            table.id();
            table.big_integer("organization_id").index();
            table.big_integer("customer_id").index();
            table.string("name");
            table.string("email").nullable();
            table.string("phone").nullable();
            table.string("role").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("service_locations", |table| {
            table.id();
            table.big_integer("organization_id").index();
            table.big_integer("customer_id").index();
            table.string("label");
            table.string("address");
            table.string("city").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("quotes", |table| {
            table.id();
            table.big_integer("organization_id").index();
            table.big_integer("customer_id").index();
            table.string("title");
            // draft | sent | viewed | approved | rejected | expired | canceled | converted
            table.string("status").default("draft");
            // Money is integer minor units; no floats anywhere.
            table.big_integer("total_cents").default(0);
            table.big_integer("converted_work_order_id").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("quote_items", |table| {
            table.id();
            table.big_integer("organization_id").index();
            table.big_integer("quote_id").index();
            table.string("description");
            table.integer("quantity").default(1);
            table.big_integer("unit_price_cents").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("work_orders", |table| {
            table.id();
            table.big_integer("organization_id").index();
            table.big_integer("customer_id").index();
            table.big_integer("service_location_id").nullable();
            table.big_integer("quote_id").nullable();
            table.string("title");
            // draft | scheduled | assigned | en_route | on_site | in_progress
            // | paused | awaiting_parts | awaiting_approval | completed | canceled
            table.string("status").default("scheduled");
            table.string("scheduled_for").nullable();
            table.big_integer("assigned_user_id").nullable();
            table.text("report").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("work_order_checklist_items", |table| {
            table.id();
            table.big_integer("organization_id").index();
            table.big_integer("work_order_id").index();
            table.string("label");
            table.boolean("required").default(true);
            table.boolean("done").default(false);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("portal_tokens", |table| {
            table.id();
            table.big_integer("organization_id").index();
            table.big_integer("customer_id").index();
            // SHA-256 hash of the token; the plain token is shown once.
            table.string("token_hash").unique();
            table.timestamps();
        })
        .await
}
