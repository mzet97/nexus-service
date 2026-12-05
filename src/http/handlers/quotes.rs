//! Quotes handler (Nexus, SPEC-005, SPEC-035 / FIND-004, FIND-007).
//!
//! Enforces typed state transitions (`QuoteStatus`), checked integer money math
//! with explicit currency (default `BRL`), transactional creation of quote +
//! items, and atomic idempotent conversion (`transaction_with_attempts` +
//! `lock_for_update()` + unique `work_orders.quote_id`).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::models::{Customer, Quote, QuoteItem, User, WorkOrder};
use crate::support::authorization::Permission;
use crate::support::nexus_domain::{QuoteStatus, checked_line_total};
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
/// New quote.
pub struct NewQuote {
    #[validate(required)]
    /// Customer id.
    pub customer_id: i64,
    #[validate(required, max_length(255))]
    /// Title.
    pub title: String,
    #[validate(required, max_length(500))]
    /// First item description.
    pub item_description: String,
    /// Quantity (>= 1).
    pub quantity: Option<i32>,
    #[validate(required)]
    /// Unit price in integer minor units (>= 0).
    pub unit_price_cents: i64,
    /// Optional ISO 4217 currency code (defaults to `BRL`).
    pub currency: Option<String>,
}

/// Quotes list for the active tenant.
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::SalesQuotesRead) {
        laravel::abort!(403, "Your role cannot view quotes.");
    }
    let quotes = Quote::query()
        .filter(Quote::organization_id.eq(tenant.organization.id))
        .order_by(Quote::id.desc())
        .limit(100)
        .get()
        .await?;
    let customers = Customer::query()
        .filter(Customer::organization_id.eq(tenant.organization.id))
        .order_by(Customer::name.asc())
        .limit(200)
        .get()
        .await?;

    Ok(inertia::render(
        "Sales/Quotes",
        props! {
            quotes,
            customers,
            organization => &tenant.organization,
            "locale" => crate::http::handlers::profile::locale_for(&user).await
        },
    ))
}

/// Create a draft quote with its first item atomically; total is computed
/// server-side with checked arithmetic and explicit currency.
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewQuote>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::SalesQuotesCreate) {
        laravel::abort!(403, "Your role cannot create quotes.");
    }
    let customer = tenant_customer(&tenant, input.customer_id).await?;

    let quantity = input.quantity.unwrap_or(1);
    let total = match checked_line_total(quantity, input.unit_price_cents) {
        Ok(total) => total,
        Err(msg) => laravel::abort!(422, "{msg}"),
    };
    let currency = input
        .currency
        .as_deref()
        .map(|c| c.trim().to_uppercase())
        .filter(|c| c.len() == 3 && c.chars().all(|ch| ch.is_ascii_alphabetic()))
        .unwrap_or_else(|| "BRL".to_string());

    let org_id = tenant.organization.id;
    let customer_id = customer.id;
    let user_id = user.id;
    let title = input.title.clone();
    let item_description = input.item_description.clone();
    let unit_price_cents = input.unit_price_cents;

    db::transaction(async |_| {
        let quote = create!(Quote {
            organization_id: org_id,
            customer_id: customer_id,
            title: title.clone(),
            status: QuoteStatus::Draft.as_str(),
            currency: currency.clone(),
            total_cents: total,
        })
        .await?;

        create!(QuoteItem {
            organization_id: org_id,
            quote_id: quote.id,
            description: item_description.clone(),
            quantity: quantity,
            unit_price_cents: unit_price_cents,
        })
        .await?;

        audit::record(Some(user_id), Some(org_id), "quote.created", "quote", Some(quote.id)).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::route(index, ()))
}

#[laravel::input]
#[validate(authenticated)]
/// Quote transition.
pub struct TransitionForm {
    #[validate(required)]
    /// Target status.
    pub to: String,
}

/// Move a quote through its typed state machine inside a locked transaction.
pub async fn transition(
    user: Authenticated<User>,
    session: Session,
    quote: Quote,
    Valid(form): Valid<TransitionForm>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    tenant_quote(&tenant, &quote).await?;

    let Some(next) = QuoteStatus::parse(&form.to) else {
        laravel::abort!(422, "Invalid quote transition.");
    };

    let required_permission = match next {
        QuoteStatus::Sent => Permission::SalesQuotesSend,
        QuoteStatus::Approved | QuoteStatus::Rejected => Permission::SalesQuotesApprove,
        _ => Permission::SalesQuotesEdit,
    };
    if !tenant.can_permission(required_permission) {
        laravel::abort!(403, "Your role cannot perform this quote transition.");
    }

    let quote_id = quote.id;
    let org_id = tenant.organization.id;
    let user_id = user.id;
    let now_ts = laravel::now().timestamp();

    db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = Quote::query()
            .filter(Quote::id.eq(quote_id) & Quote::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        let current = QuoteStatus::parse(&locked.status).unwrap_or(QuoteStatus::Draft);
        if !current.can_transition_to(next) {
            laravel::abort!(422, "Invalid quote transition.");
        }

        if next == QuoteStatus::Sent {
            let item_count = QuoteItem::query()
                .filter(QuoteItem::quote_id.eq(quote_id) & QuoteItem::organization_id.eq(org_id))
                .count()
                .await?;
            if item_count == 0 {
                laravel::abort!(422, "A quote must contain at least one item before sending.");
            }
        }

        let next_version = locked.version + 1;
        let approved_at = if next == QuoteStatus::Approved {
            Some(now_ts)
        } else {
            locked.approved_at
        };
        let approved_by_user_id = if next == QuoteStatus::Approved {
            Some(user_id)
        } else {
            locked.approved_by_user_id
        };
        let approval_channel = if next == QuoteStatus::Approved {
            Some("internal".to_string())
        } else {
            locked.approval_channel.clone()
        };

        update!(locked {
            status: next.as_str(),
            version: next_version,
            approved_at: approved_at,
            approved_by_user_id: approved_by_user_id,
            approval_channel: approval_channel,
        })
        .await?;

        audit::record(
            Some(user_id),
            Some(org_id),
            &format!("quote.{}", next.as_str()),
            "quote",
            Some(quote_id),
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(Redirect::route(index, ()))
}

/// Convert an approved quote into a work order atomically and idempotently.
/// Uses `transaction_with_attempts` + `lock_for_update()` + DB `UNIQUE(quote_id)`
/// so concurrent conversions always yield exactly one work order.
pub async fn convert(user: Authenticated<User>, session: Session, quote: Quote) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    tenant_quote(&tenant, &quote).await?;
    if !tenant.can_permission(Permission::SalesQuotesConvert) {
        laravel::abort!(403, "Your role cannot convert quotes.");
    }

    let quote_id = quote.id;
    let org_id = tenant.organization.id;
    let user_id = user.id;

    let already_converted = db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = Quote::query()
            .filter(Quote::id.eq(quote_id) & Quote::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        if locked.converted_work_order_id.is_some() {
            return Ok(true);
        }

        if let Some(existing) =
            WorkOrder::first_where(WorkOrder::quote_id.eq(quote_id) & WorkOrder::organization_id.eq(org_id)).await?
        {
            let next_version = locked.version + 1;
            update!(locked {
                status: QuoteStatus::Converted.as_str(),
                converted_work_order_id: Some(existing.id),
                version: next_version,
            })
            .await?;
            return Ok(true);
        }

        if locked.status != QuoteStatus::Approved.as_str() {
            laravel::abort!(422, "Only approved quotes can be converted.");
        }

        let work_order = create!(WorkOrder {
            organization_id: org_id,
            customer_id: locked.customer_id,
            quote_id: Some(quote_id),
            title: locked.title.clone(),
            status: "scheduled",
        })
        .await?;

        let next_version = locked.version + 1;
        update!(locked {
            status: QuoteStatus::Converted.as_str(),
            converted_work_order_id: Some(work_order.id),
            version: next_version,
        })
        .await?;

        audit::record(Some(user_id), Some(org_id), "quote.converted", "quote", Some(quote_id)).await?;
        Ok(false)
    })
    .await?;

    if already_converted {
        return Ok(Redirect::route(index, ()));
    }

    Ok(Redirect::to("/work-orders"))
}

/// Tenant customer or 404.
pub async fn tenant_customer(tenant: &TenantContext, customer_id: i64) -> laravel::Result<Customer> {
    let customer = Customer::find(customer_id).await?;
    match customer {
        Some(c) if c.organization_id == tenant.organization.id => Ok(c),
        _ => laravel::abort!(404),
    }
}

/// Assert the quote belongs to the tenant (404 otherwise).
pub async fn tenant_quote(tenant: &TenantContext, quote: &Quote) -> laravel::Result<()> {
    if quote.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    Ok(())
}

/// Active tenant from session (read path).
pub async fn active_tenant(user: &User, session: &Session) -> laravel::Result<TenantContext> {
    let active: Option<i64> = session.get(crate::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY);
    TenantContext::active_for_user(user, active).await
}

/// Active tenant from session (strict write path — no silent tenant fallback).
pub async fn active_write_tenant(user: &User, session: &Session) -> laravel::Result<TenantContext> {
    let active: Option<i64> = session.get(crate::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY);
    TenantContext::active_for_write(user, active).await
}

/// Quote as JSON for portal/API reuse.
pub fn quote_json(quote: &Quote) -> serde_json::Value {
    json!({
        "id": quote.id,
        "title": quote.title,
        "status": quote.status,
        "currency": quote.currency,
        "total_cents": quote.total_cents,
    })
}
