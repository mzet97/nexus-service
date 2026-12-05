//! Database seeders (SPEC-036 / FIND-009).
//!
//! The public demo user (`demo@example.com`) is strictly non-privileged
//! (`is_platform_admin: false`) and is only seeded in non-production
//! environments or when `NEXUS_DEMO_MODE=true` is explicitly enabled.

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

fn demo_seeding_allowed() -> bool {
    let app_env = std::env::var("APP_ENV").unwrap_or_else(|_| "local".to_string());
    let demo_mode = std::env::var("NEXUS_DEMO_MODE")
        .map(|v| matches!(v.as_str(), "1" | "true" | "TRUE"))
        .unwrap_or(false);
    app_env != "production" || demo_mode
}

/// Database.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if !demo_seeding_allowed() {
        return Ok(());
    }

    if User::first_where(User::email.eq("test@example.com")).await?.is_none() {
        create!(User::factory() {
            name: "Test User",
            email: "test@example.com",
        })
        .await?;
    }

    // Isolated synthetic demo company (idempotent, clearly labeled, ZERO platform-admin privileges).
    #[cfg(feature = "pro")]
    {
        use crate::models::{
            Customer, CustomerContact, Organization, OrganizationMembership, Quote, QuoteItem, ServiceLocation,
            WorkOrder, WorkOrderChecklistItem,
        };

        let demo = match User::first_where(User::email.eq("demo@example.com")).await? {
            Some(user) => user,
            None => {
                create!(User {
                    name: "Gestor Demo",
                    email: "demo@example.com",
                    password: "correct-horse-battery",
                    // Never grant platform-admin privileges to the public demo account (`AC-DEMO-001`).
                    is_platform_admin: false,
                })
                .await?
            }
        };

        let org = match Organization::first_where(Organization::slug.eq("nexus-demo")).await? {
            Some(existing) => existing,
            None => {
                let created = create!(Organization {
                    name: "Nexus Segurança Eletrônica (Demonstração)",
                    slug: "nexus-demo",
                    owner_id: demo.id,
                })
                .await?;
                create!(OrganizationMembership {
                    organization_id: created.id,
                    user_id: demo.id,
                    role: "owner",
                })
                .await?;
                created
            }
        };

        // Synthetic field technicians for role-isolation demonstration.
        let tech_a = match User::first_where(User::email.eq("tecnico.carlos@demo.nexus")).await? {
            Some(u) => u,
            None => {
                let u = create!(User {
                    name: "Carlos Silva (Técnico Demo)",
                    email: "tecnico.carlos@demo.nexus",
                    password: "correct-horse-battery",
                    is_platform_admin: false,
                })
                .await?;
                create!(OrganizationMembership {
                    organization_id: org.id,
                    user_id: u.id,
                    role: "technician",
                })
                .await?;
                u
            }
        };

        let tech_b = match User::first_where(User::email.eq("tecnico.ana@demo.nexus")).await? {
            Some(u) => u,
            None => {
                let u = create!(User {
                    name: "Ana Costa (Técnica Demo)",
                    email: "tecnico.ana@demo.nexus",
                    password: "correct-horse-battery",
                    is_platform_admin: false,
                })
                .await?;
                create!(OrganizationMembership {
                    organization_id: org.id,
                    user_id: u.id,
                    role: "technician",
                })
                .await?;
                u
            }
        };

        let already = Customer::first_where(
            Customer::organization_id.eq(org.id) & Customer::name.eq("Condomínio Vista Alegre (demo)"),
        )
        .await?
        .is_some();

        if !already {
            let customer = create!(Customer {
                organization_id: org.id,
                name: "Condomínio Vista Alegre (demo)",
                kind: "company",
                email: "sindico@vistaalegre.demo",
                phone: "(11) 98888-0001",
                document: "00.000.000/0001-00",
            })
            .await?;

            create!(CustomerContact {
                organization_id: org.id,
                customer_id: customer.id,
                name: "Roberto Almeida",
                email: "sindico@vistaalegre.demo",
                phone: "(11) 98888-0001",
                role: "Síndico",
            })
            .await?;

            let location = create!(ServiceLocation {
                organization_id: org.id,
                customer_id: customer.id,
                label: "Portaria Principal",
                address: "Av. Paulista, 1000 — Bela Vista",
                city: "São Paulo",
            })
            .await?;

            // Pending proposal awaiting approval.
            let pending_quote = create!(Quote {
                organization_id: org.id,
                customer_id: customer.id,
                title: "Instalação de 16 câmeras IP 4K (demo)",
                status: "sent",
                currency: "BRL",
                total_cents: 480_000,
            })
            .await?;
            create!(QuoteItem {
                organization_id: org.id,
                quote_id: pending_quote.id,
                description: "Câmera IP Bullet 4K + instalação e configuração NVR",
                quantity: 16,
                unit_price_cents: 30_000,
            })
            .await?;

            // Coherent converted proposal linked to a real work order.
            let approved_quote = create!(Quote {
                organization_id: org.id,
                customer_id: customer.id,
                title: "Controle de acesso biométrico Portaria (demo)",
                status: "converted",
                currency: "BRL",
                total_cents: 320_000,
            })
            .await?;
            create!(QuoteItem {
                organization_id: org.id,
                quote_id: approved_quote.id,
                description: "Controladora biométrica + fechadura eletromagnética",
                quantity: 2,
                unit_price_cents: 160_000,
            })
            .await?;

            let order_a = create!(WorkOrder {
                organization_id: org.id,
                customer_id: customer.id,
                service_location_id: Some(location.id),
                quote_id: Some(approved_quote.id),
                title: "Instalação controle de acesso biométrico (demo)",
                status: "in_progress",
                scheduled_for: "2026-12-05",
                timezone: "America/Sao_Paulo",
                assigned_user_id: Some(tech_a.id),
            })
            .await?;
            let mut approved_quote = approved_quote;
            laravel::model::update!(approved_quote {
                converted_work_order_id: Some(order_a.id),
            })
            .await?;

            for label in [
                "Controladora fixada e alimentada",
                "Leitura biométrica validada com síndico",
                "Nobreak e proteção de surto conferidos",
            ] {
                create!(WorkOrderChecklistItem {
                    organization_id: org.id,
                    work_order_id: order_a.id,
                    label: label,
                    required: true,
                    done: false,
                })
                .await?;
            }

            let order_b = create!(WorkOrder {
                organization_id: org.id,
                customer_id: customer.id,
                service_location_id: Some(location.id),
                title: "Manutenção preventiva CFTV — Bloco B (demo)",
                status: "scheduled",
                scheduled_for: "2026-12-06",
                timezone: "America/Sao_Paulo",
                assigned_user_id: Some(tech_b.id),
            })
            .await?;
            for label in [
                "Lentes limpas e foco conferido",
                "Retenção de gravação no NVR verificada",
                "Firmware revisado",
            ] {
                create!(WorkOrderChecklistItem {
                    organization_id: org.id,
                    work_order_id: order_b.id,
                    label: label,
                    required: true,
                    done: false,
                })
                .await?;
            }
        }
    }

    Ok(())
}
