//! Commercial pipeline handler: Leads & Opportunities Kanban (SPEC-005 / R2).
//!
//! Tracks leads and opportunities through explicit stages (`OpportunityStage`),
//! requires a loss reason when moving to `lost`, reports honest pipeline KPIs
//! (distinct from received revenue), and provides atomic, idempotent
//! conversions (`Lead -> Customer` and `Opportunity -> Draft Quote`).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::quotes::{active_tenant, active_write_tenant, next_quote_number, tenant_customer};
use crate::models::{Customer, Quote, QuoteItem, SalesOpportunity, User};
use crate::support::authorization::Permission;
use crate::support::nexus_domain::{OpportunityStage, QuoteStatus};

#[laravel::input]
#[validate(authenticated)]
/// New lead or opportunity payload.
pub struct NewOpportunity {
    #[validate(required, max_length(255))]
    /// Opportunity title.
    pub title: String,
    /// Optional existing CRM customer id.
    pub customer_id: Option<i64>,
    /// Lead contact/company name when no customer is linked yet.
    pub lead_name: Option<String>,
    /// Lead email.
    pub lead_email: Option<String>,
    /// Lead phone.
    pub lead_phone: Option<String>,
    /// Lead source (`whatsapp`, `indicacao`, `site`, `outbound`, `outro`).
    pub source: Option<String>,
    /// Estimated value in cents (>= 0).
    pub estimated_cents: Option<i64>,
    /// Expected close date (`YYYY-MM-DD`).
    pub expected_close_date: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
/// Pipeline stage transition payload.
pub struct MoveStageInput {
    #[validate(required)]
    /// Target stage (`lead`, `qualified`, `proposal`, `negotiation`, `won`, `lost`).
    pub stage: String,
    /// Required reason when moving to `lost`.
    pub lost_reason: Option<String>,
}

/// Renders the commercial pipeline Kanban board and live conversion metrics.
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::SalesQuotesRead) {
        laravel::abort!(403, "Your role cannot view the commercial pipeline.");
    }

    let org_id = tenant.organization.id;
    let (opportunities, customers) = tokio::try_join!(
        async {
            SalesOpportunity::query()
                .filter(SalesOpportunity::organization_id.eq(org_id))
                .order_by(SalesOpportunity::id.desc())
                .limit(200)
                .get()
                .await
        },
        async {
            Customer::query()
                .filter(Customer::organization_id.eq(org_id) & Customer::status.eq("active"))
                .order_by(Customer::name.asc())
                .limit(200)
                .get()
                .await
        },
    )?;

    let mut open_value_cents = 0_i64;
    let mut open_count = 0_u64;
    let mut won_count = 0_u64;
    let mut lost_count = 0_u64;

    for opp in &opportunities {
        match OpportunityStage::parse(&opp.stage) {
            Some(OpportunityStage::Won) => won_count += 1,
            Some(OpportunityStage::Lost) => lost_count += 1,
            Some(_) => {
                open_count += 1;
                open_value_cents = open_value_cents.saturating_add(opp.estimated_cents);
            }
            None => {}
        }
    }

    let closed_total = won_count + lost_count;
    let conversion_rate_pct = (won_count * 100).checked_div(closed_total);

    Ok(inertia::render(
        "Sales/Pipeline",
        props! {
            opportunities,
            customers,
            metrics => json!({
                "open_count": open_count,
                "open_value_cents": open_value_cents,
                "won_count": won_count,
                "lost_count": lost_count,
                "conversion_rate_pct": conversion_rate_pct,
            }),
            can_edit => tenant.can_permission(Permission::SalesQuotesCreate),
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Creates a new lead or opportunity in the active tenant's pipeline.
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewOpportunity>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::SalesQuotesCreate) {
        laravel::abort!(403, "Your role cannot create opportunities.");
    }

    let estimated_cents = input.estimated_cents.unwrap_or(0);
    if estimated_cents < 0 {
        laravel::abort!(422, "Estimated value cannot be negative.");
    }

    let customer_id = if let Some(cid) = input.customer_id {
        Some(tenant_customer(&tenant, cid).await?.id)
    } else {
        None
    };

    let lead_name = input
        .lead_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if customer_id.is_none() && lead_name.is_none() {
        laravel::abort!(422, "Link an existing customer or provide a lead name.");
    }

    let source = input
        .source
        .as_deref()
        .filter(|s| matches!(*s, "whatsapp" | "indicacao" | "site" | "outbound" | "outro"))
        .unwrap_or("whatsapp");

    let opp = create!(SalesOpportunity {
        organization_id: tenant.organization.id,
        customer_id: customer_id,
        owner_user_id: Some(user.id),
        title: input.title.trim(),
        lead_name: lead_name,
        lead_email: input
            .lead_email
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        lead_phone: input
            .lead_phone
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        source: source,
        stage: OpportunityStage::Lead.as_str(),
        estimated_cents: estimated_cents,
        currency: "BRL",
        expected_close_date: input
            .expected_close_date
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "opportunity.created",
        "sales_opportunity",
        Some(opp.id),
    )
    .await?;

    Ok(Redirect::route(index, ()))
}

/// Moves an opportunity across pipeline stages; requires a loss reason for `lost`.
pub async fn move_stage(
    user: Authenticated<User>,
    session: Session,
    mut sales_opportunity: SalesOpportunity,
    Valid(input): Valid<MoveStageInput>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if sales_opportunity.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::SalesQuotesEdit) {
        laravel::abort!(403, "Your role cannot move pipeline opportunities.");
    }

    let Some(next) = OpportunityStage::parse(&input.stage) else {
        laravel::abort!(422, "Invalid pipeline stage.");
    };

    let lost_reason = input
        .lost_reason
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    if next == OpportunityStage::Lost && lost_reason.is_none() {
        laravel::abort!(422, "A loss reason is required when marking an opportunity as lost.");
    }

    let id = sales_opportunity.id;
    let next_reason = if next == OpportunityStage::Lost {
        lost_reason
    } else {
        None
    };

    update!(sales_opportunity {
        stage: next.as_str(),
        lost_reason: next_reason,
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        &format!("opportunity.stage_{}", next.as_str()),
        "sales_opportunity",
        Some(id),
    )
    .await?;

    Ok(Redirect::route(index, ()))
}

/// Atomically converts an unlinked lead into a CRM customer (idempotent).
pub async fn convert_customer(
    user: Authenticated<User>,
    session: Session,
    sales_opportunity: SalesOpportunity,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if sales_opportunity.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::CrmCustomersCreate) {
        laravel::abort!(403, "Your role cannot convert leads into customers.");
    }

    let opp_id = sales_opportunity.id;
    let org_id = tenant.organization.id;
    let user_id = user.id;

    db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = SalesOpportunity::query()
            .filter(SalesOpportunity::id.eq(opp_id) & SalesOpportunity::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        if locked.customer_id.is_some() {
            return Ok(());
        }

        let name = locked.lead_name.clone().unwrap_or_else(|| locked.title.clone());

        let customer = create!(Customer {
            organization_id: org_id,
            name: name,
            kind: "company",
            status: "active",
            email: locked.lead_email.clone(),
            phone: locked.lead_phone.clone(),
        })
        .await?;

        let next_stage = if locked.stage == OpportunityStage::Lead.as_str() {
            OpportunityStage::Qualified.as_str()
        } else {
            locked.stage.as_str()
        }
        .to_string();

        update!(locked {
            customer_id: Some(customer.id),
            stage: next_stage,
        })
        .await?;

        audit::record(
            Some(user_id),
            Some(org_id),
            "opportunity.converted_customer",
            "sales_opportunity",
            Some(opp_id),
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(Redirect::route(index, ()))
}

/// Atomically and idempotently converts an opportunity into a draft quote
/// (`AC-SALES-003`). Automatically creates the CRM customer from the lead if
/// none is linked yet, and advances stage to `proposal`.
pub async fn convert_quote(
    user: Authenticated<User>,
    session: Session,
    sales_opportunity: SalesOpportunity,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if sales_opportunity.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::SalesQuotesCreate) {
        laravel::abort!(403, "Your role cannot convert opportunities into quotes.");
    }

    let opp_id = sales_opportunity.id;
    let org_id = tenant.organization.id;
    let user_id = user.id;

    let quote_id = db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = SalesOpportunity::query()
            .filter(SalesOpportunity::id.eq(opp_id) & SalesOpportunity::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        if let Some(existing_quote_id) = locked.converted_quote_id {
            return Ok(existing_quote_id);
        }

        let customer_id = match locked.customer_id {
            Some(cid) => cid,
            None => {
                let name = locked.lead_name.clone().unwrap_or_else(|| locked.title.clone());
                let c = create!(Customer {
                    organization_id: org_id,
                    name: name,
                    kind: "company",
                    status: "active",
                    email: locked.lead_email.clone(),
                    phone: locked.lead_phone.clone(),
                })
                .await?;
                c.id
            }
        };

        let qnum = next_quote_number(org_id).await?;
        let est = locked.estimated_cents.max(0);
        let quote = create!(Quote {
            organization_id: org_id,
            customer_id: customer_id,
            quote_number: Some(qnum),
            owner_user_id: Some(user_id),
            revision: 1,
            title: locked.title.clone(),
            status: QuoteStatus::Draft.as_str(),
            currency: "BRL",
            subtotal_cents: est,
            discount_cents: 0,
            cost_total_cents: 0,
            total_cents: est,
        })
        .await?;

        create!(QuoteItem {
            organization_id: org_id,
            quote_id: quote.id,
            kind: "service",
            description: locked.title.clone(),
            unit: "un",
            quantity: 1,
            unit_cost_cents: 0,
            unit_price_cents: est,
            discount_cents: 0,
            sort_order: 1,
        })
        .await?;

        update!(locked {
            customer_id: Some(customer_id),
            stage: OpportunityStage::Proposal.as_str(),
            converted_quote_id: Some(quote.id),
        })
        .await?;

        audit::record(
            Some(user_id),
            Some(org_id),
            "opportunity.converted_quote",
            "sales_opportunity",
            Some(opp_id),
        )
        .await?;

        Ok(quote.id)
    })
    .await?;

    Ok(Redirect::to(format!("/quotes/{quote_id}")))
}
