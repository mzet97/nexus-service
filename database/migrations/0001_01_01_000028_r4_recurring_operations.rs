//! Migration: R4 Recurring Operations — `customer_assets` (with unique QR codes),
//! `service_contracts` (MRR + SLA), `service_tickets` (Service Desk + SLA + escalation),
//! `preventive_plans` (recurring maintenance), and `work_orders` relational links with
//! idempotent `UNIQUE(preventive_plan_id, preventive_period_key)` (SPEC-006, 007, 010, 011).
//! Forward-only.

use laravel::db::{AnyTransaction, col};

/// Creates R4 recurring-operations tables and extends `work_orders` with asset/contract/preventive links.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customer_assets", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table
                .foreign_id("customer_id")
                .constrained()
                .restrict_on_delete();
            table
                .foreign_id("service_location_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.string("asset_tag");
            table.string("qr_code");
            // cctv_camera | nvr_dvr | access_control | network_switch | ups_power | alarm_panel | other
            table.string("category").default("cctv_camera");
            table.string("name");
            table.string("manufacturer").nullable();
            table.string("model").nullable();
            table.string("serial_number").nullable();
            table.string("installed_at").nullable();
            table.string("warranty_until").nullable();
            // active | maintenance | retired
            table.string("status").default("active");
            table.text("notes").nullable();
            table.timestamps();

            table
                .unique(["organization_id", "asset_tag"])
                .name("customer_assets_org_tag_unique");
            table.unique(["qr_code"]).name("customer_assets_qr_code_unique");
            table.index(["organization_id", "customer_id"]);
            table.index(["organization_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("service_contracts", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table
                .foreign_id("customer_id")
                .constrained()
                .restrict_on_delete();
            table.string("contract_number");
            table.string("title");
            // draft | active | paused | expired | canceled
            table.string("status").default("draft");
            // monthly | quarterly | semiannual | annual
            table.string("billing_cycle").default("monthly");
            table.big_integer("monthly_value_cents").default(0);
            table.string("currency").default("BRL");
            table.integer("sla_response_hours").default(4);
            table.integer("sla_resolution_hours").default(24);
            table.integer("included_visits_per_month").default(1);
            table.string("starts_on");
            table.string("ends_on").nullable();
            table.boolean("auto_renew").default(true);
            table.text("notes").nullable();
            table.timestamps();

            table.check("service_contracts_value_non_negative", col("monthly_value_cents").ge(0));
            table.check("service_contracts_sla_resp_positive", col("sla_response_hours").ge(1));
            table.check("service_contracts_sla_res_positive", col("sla_resolution_hours").ge(1));
            table.check(
                "service_contracts_visits_non_negative",
                col("included_visits_per_month").ge(0),
            );
            table
                .unique(["organization_id", "contract_number"])
                .name("service_contracts_org_number_unique");
            table.index(["organization_id", "status"]);
            table.index(["organization_id", "customer_id"]);
        })
        .await?;

    tx.schema()
        .create("preventive_plans", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table
                .foreign_id("customer_id")
                .constrained()
                .restrict_on_delete();
            table
                .foreign_id("service_location_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table
                .foreign_id("asset_id")
                .nullable()
                .references("customer_assets")
                .null_on_delete();
            table
                .foreign_id("contract_id")
                .nullable()
                .references("service_contracts")
                .null_on_delete();
            table
                .foreign_id("service_template_id")
                .nullable()
                .references("service_templates")
                .null_on_delete();
            table
                .foreign_id("assigned_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("title");
            table.integer("frequency_days").default(30);
            table.string("next_run_on");
            table.string("last_generated_on").nullable();
            table
                .foreign_id("last_work_order_id")
                .nullable()
                .references("work_orders")
                .null_on_delete();
            table.boolean("active").default(true);
            table.timestamps();

            table.check("preventive_plans_freq_min", col("frequency_days").ge(7));
            table.index(["organization_id", "active", "next_run_on"]);
        })
        .await?;

    tx.schema()
        .alter("work_orders", |table| {
            table.big_integer("asset_id").nullable();
            table.big_integer("contract_id").nullable();
            table.big_integer("preventive_plan_id").nullable();
            table.string("preventive_period_key").nullable();

            table
                .foreign(["asset_id"])
                .references("customer_assets", ["id"])
                .null_on_delete();
            table
                .foreign(["contract_id"])
                .references("service_contracts", ["id"])
                .null_on_delete();
            table
                .foreign(["preventive_plan_id"])
                .references("preventive_plans", ["id"])
                .null_on_delete();
            table
                .unique(["preventive_plan_id", "preventive_period_key"])
                .name("work_orders_preventive_idempotency_unique");
            table.index(["organization_id", "asset_id"]);
        })
        .await?;

    tx.schema()
        .create("service_tickets", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table
                .foreign_id("customer_id")
                .constrained()
                .restrict_on_delete();
            table
                .foreign_id("service_location_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table
                .foreign_id("asset_id")
                .nullable()
                .references("customer_assets")
                .null_on_delete();
            table
                .foreign_id("contract_id")
                .nullable()
                .references("service_contracts")
                .null_on_delete();
            table
                .foreign_id("opened_by_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table
                .foreign_id("assigned_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table
                .foreign_id("work_order_id")
                .nullable()
                .references("work_orders")
                .null_on_delete();
            table.string("ticket_number");
            table.string("title");
            table.text("description").nullable();
            // low | normal | high | urgent
            table.string("priority").default("normal");
            // open | triaged | in_progress | waiting_customer | resolved | closed | canceled
            table.string("status").default("open");
            table.timestamp("sla_response_due_at").nullable();
            table.timestamp("sla_resolution_due_at").nullable();
            table.timestamp("first_responded_at").nullable();
            table.timestamp("resolved_at").nullable();
            table.integer("version").default(1);
            table.timestamps();

            table
                .unique(["organization_id", "ticket_number"])
                .name("service_tickets_org_number_unique");
            table
                .unique(["work_order_id"])
                .name("service_tickets_work_order_unique");
            table.index(["organization_id", "status"]);
            table.index(["organization_id", "customer_id"]);
        })
        .await
}
