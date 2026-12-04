use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

/// Database.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if User::first_where(User::email.eq("test@example.com")).await?.is_none() {
        create!(User::factory() {
            name: "Test User",
            email: "test@example.com",
        })
        .await?;
    }

    // Nexus demo data (idempotent, clearly labeled as demo): an
    // electronic-security company with customers, a quote and work orders.
    #[cfg(feature = "pro")]
    {
        use crate::models::{Customer, Quote, WorkOrder, WorkOrderChecklistItem};

        if crate::models::Organization::first_where(crate::models::Organization::slug.eq("nexus-demo"))
            .await?
            .is_none()
        {
            let demo_owner = crate::models::User::first_where(crate::models::User::email.eq("demo@example.com"))
                .await?
                .expect("demo user seeded above");
            let org = create!(crate::models::Organization {
                name: "Nexus Demo — Segurança Eletrônica (dados demo)",
                slug: "nexus-demo",
                owner_id: demo_owner.id,
            })
            .await?;
            create!(crate::models::OrganizationMembership {
                organization_id: org.id,
                user_id: demo_owner.id,
                role: "owner",
            })
            .await?;

            let customer = create!(Customer {
                organization_id: org.id,
                name: "Condomínio Vista Alegre (demo)",
                kind: "company",
                document: "00.000.000/0001-00",
            })
            .await?;
            create!(Quote {
                organization_id: org.id,
                customer_id: customer.id,
                title: "Instalação de 16 câmeras (demo)",
                status: "sent",
                total_cents: 240000,
            })
            .await?;
            let order = create!(WorkOrder {
                organization_id: org.id,
                customer_id: customer.id,
                title: "Manutenção preventiva CFTV (demo)",
                status: "in_progress",
            })
            .await?;
            for label in [
                "Lenses cleaned",
                "Image quality checked per camera",
                "Storage retention verified",
            ] {
                create!(WorkOrderChecklistItem {
                    organization_id: org.id,
                    work_order_id: order.id,
                    label: label,
                    required: true,
                    done: false,
                })
                .await?;
            }
        }
    }

    // Rich demo tenant (idempotent): sign in with demo@example.com to walk
    // the guided tour with real projects, members and usage already in place.
    #[cfg(feature = "pro")]
    {
        use crate::models::{Organization, OrganizationMembership, Project};

        if User::first_where(User::email.eq("demo@example.com")).await?.is_none() {
            let demo = create!(User {
                name: "Demo User",
                email: "demo@example.com",
                password: "correct-horse-battery",
                // The demo must showcase the platform console too: /admin is
                // 404 by design for everyone without this explicit flag.
                is_platform_admin: true,
            })
            .await?;

            let org = create!(Organization {
                name: "Demo Company",
                slug: "demo-company",
                owner_id: demo.id,
            })
            .await?;

            create!(OrganizationMembership {
                organization_id: org.id,
                user_id: demo.id,
                role: "owner",
            })
            .await?;

            for (name, status) in [
                ("Billing migration", "active"),
                ("Customer onboarding", "active"),
                ("Legacy import (paused)", "paused"),
            ] {
                create!(Project {
                    name: name,
                    status: status,
                    user_id: demo.id,
                    organization_id: org.id,
                })
                .await?;
            }
        }
    }

    Ok(())
}
