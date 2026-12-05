//! Migration: R3 Field Operations — Versioned `service_templates`, private
//! `work_order_evidences`, and `work_orders` operational fields (`order_number`,
//! `priority`, `service_template_id`, `conflict_override_reason`, `started_at`)
//! with scheduling lookup index (SPEC-008, SPEC-009, FIND-014). Forward-only.

use laravel::db::{AnyTransaction, col};

/// Creates `service_templates` and `work_order_evidences`, and extends `work_orders`.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("service_templates", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.string("code");
            table.string("name");
            table.integer("version").default(1);
            table.integer("estimated_minutes").default(60);
            // JSON array of {"label": string, "required": bool}
            table.text("checklist_json");
            table.boolean("active").default(true);
            table.timestamps();

            table.check("service_templates_version_positive", col("version").ge(1));
            table.check(
                "service_templates_estimated_minutes_min",
                col("estimated_minutes").ge(5),
            );
            table
                .unique(["organization_id", "code", "version"])
                .name("service_templates_org_code_version_unique");
            table.index(["organization_id", "active"]);
        })
        .await?;

    tx.schema()
        .alter("work_orders", |table| {
            table.string("order_number").nullable();
            // low | normal | high | urgent
            table.string("priority").default("normal");
            table.big_integer("service_template_id").nullable();
            table.text("conflict_override_reason").nullable();
            table.timestamp("started_at").nullable();

            table
                .foreign(["service_template_id"])
                .references("service_templates", ["id"])
                .null_on_delete();
            table.index(["organization_id", "order_number"]);
            table.index(["organization_id", "assigned_user_id", "scheduled_start_at"]);
        })
        .await?;

    tx.schema()
        .create("work_order_evidences", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table
                .foreign_id("work_order_id")
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("uploaded_by_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            // photo | document | signature
            table.string("kind").default("photo");
            table.string("caption").nullable();
            table.string("filename");
            table.string("mime_type");
            table.big_integer("size_bytes").default(0);
            table.string("storage_key");
            table.timestamps();

            table.check("work_order_evidences_size_non_negative", col("size_bytes").ge(0));
            table.index(["organization_id", "work_order_id"]);
        })
        .await
}
