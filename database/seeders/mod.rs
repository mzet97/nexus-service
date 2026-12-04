use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

/// Database.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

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
