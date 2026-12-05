//! Quotes handler (Nexus, SPEC-005, SPEC-035 / FIND-004, FIND-007, FIND-015).
//!
//! Full commercial proposal engine: sequential per-organization numbering
//! (`ORC-0001`), multi-item draft editor with catalog selection, checked integer
//! money & margin calculations, strict post-send/post-approval immutability
//! with explicit versioned revisions (`revise`), atomic idempotent conversion
//! (`Quote -> WorkOrder`), and pure-Rust PDF 1.4 export.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::models::{CatalogItem, Customer, Quote, QuoteItem, ServiceLocation, User, WorkOrder};
use crate::support::authorization::Permission;
use crate::support::nexus_domain::{
    PricedLine, QuoteStatus, checked_line_total, compute_quote_totals, margin_basis_points,
};
use crate::support::pdf::{QuotePdfDocument, QuotePdfLine, render_quote_pdf};
use crate::support::tenancy::TenantContext;

/// Computes the next sequential commercial quote number for an organization.
pub async fn next_quote_number(organization_id: i64) -> laravel::Result<String> {
    let count = Quote::query()
        .filter(Quote::organization_id.eq(organization_id))
        .count()
        .await?;
    Ok(format!("ORC-{:04}", count + 1))
}

#[laravel::input]
#[validate(authenticated)]
/// New quote payload (supports single initial line; add more in `/quotes/{id}`).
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
    /// Optional unit internal cost in cents (>= 0).
    pub unit_cost_cents: Option<i64>,
    /// Optional ISO 4217 currency code (defaults to `BRL`).
    pub currency: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
/// Draft quote header and commercial terms update payload.
pub struct UpdateQuoteHeader {
    #[validate(required, max_length(255))]
    /// Proposal title.
    pub title: String,
    /// Optional service location id.
    pub service_location_id: Option<i64>,
    /// Header-level commercial discount in cents (>= 0).
    pub discount_cents: Option<i64>,
    /// Validity date (`YYYY-MM-DD`).
    pub valid_until: Option<String>,
    /// Payment terms.
    pub payment_terms: Option<String>,
    /// Execution deadline.
    pub execution_deadline: Option<String>,
    /// Notes.
    pub notes: Option<String>,
    /// Commercial terms / warranty.
    pub terms: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
/// Add line item to a draft quote (either from catalog or custom).
pub struct AddQuoteItem {
    /// Optional catalog item id (auto-fills unit/cost/price when omitted).
    pub catalog_item_id: Option<i64>,
    /// product | service.
    pub kind: Option<String>,
    /// Custom description (falls back to catalog item name when omitted).
    pub description: Option<String>,
    /// Unit of measure (`un`, `h`, `m`).
    pub unit: Option<String>,
    /// Quantity (>= 1).
    pub quantity: Option<i32>,
    /// Unit cost in cents (>= 0).
    pub unit_cost_cents: Option<i64>,
    /// Unit selling price in cents (>= 0).
    pub unit_price_cents: Option<i64>,
    /// Line discount in cents (>= 0).
    pub discount_cents: Option<i64>,
}

/// Quotes list for the active tenant.
pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    if !tenant.can_permission(Permission::SalesQuotesRead) {
        laravel::abort!(403, "Your role cannot view quotes.");
    }
    let org_id = tenant.organization.id;
    let (quotes, customers) = tokio::try_join!(
        async {
            Quote::query()
                .filter(Quote::organization_id.eq(org_id))
                .order_by(Quote::id.desc())
                .limit(100)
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

/// Professional multi-item quote editor & preview (`/quotes/{quote}`).
pub async fn show(user: Authenticated<User>, session: Session, quote: Quote) -> laravel::Result<Page> {
    let tenant = active_tenant(&user, &session).await?;
    tenant_quote(&tenant, &quote).await?;
    if !tenant.can_permission(Permission::SalesQuotesRead) {
        laravel::abort!(403, "Your role cannot view quotes.");
    }

    let org_id = tenant.organization.id;
    let qid = quote.id;
    let cid = quote.customer_id;

    let (customer, items, locations, catalog_items, revisions) = tokio::try_join!(
        async { Customer::find(cid).await },
        async {
            QuoteItem::query()
                .filter(QuoteItem::organization_id.eq(org_id) & QuoteItem::quote_id.eq(qid))
                .order_by(QuoteItem::sort_order.asc())
                .order_by(QuoteItem::id.asc())
                .get()
                .await
        },
        async {
            ServiceLocation::query()
                .filter(ServiceLocation::organization_id.eq(org_id) & ServiceLocation::customer_id.eq(cid))
                .order_by(ServiceLocation::id.asc())
                .get()
                .await
        },
        async {
            CatalogItem::query()
                .filter(CatalogItem::organization_id.eq(org_id) & CatalogItem::active.eq(true))
                .order_by(CatalogItem::name.asc())
                .limit(200)
                .get()
                .await
        },
        async {
            Quote::query()
                .filter(
                    Quote::organization_id.eq(org_id)
                        & (Quote::parent_quote_id.eq(qid) | Quote::id.eq(quote.parent_quote_id.unwrap_or(-1))),
                )
                .order_by(Quote::revision.desc())
                .get()
                .await
        },
    )?;

    let margin_bps = margin_basis_points(quote.total_cents, quote.cost_total_cents);

    Ok(inertia::render(
        "Sales/QuoteEditor",
        props! {
            quote,
            customer,
            items,
            locations,
            catalog_items,
            revisions,
            margin_bps,
            can_edit => tenant.can_permission(Permission::SalesQuotesEdit),
            can_send => tenant.can_permission(Permission::SalesQuotesSend),
            can_approve => tenant.can_permission(Permission::SalesQuotesApprove),
            can_convert => tenant.can_permission(Permission::SalesQuotesConvert),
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
    let unit_cost_cents = input.unit_cost_cents.unwrap_or(0);
    if unit_cost_cents < 0 {
        laravel::abort!(422, "Unit cost cannot be negative.");
    }
    let total = match checked_line_total(quantity, input.unit_price_cents) {
        Ok(total) => total,
        Err(msg) => laravel::abort!(422, "{msg}"),
    };
    let cost_total = match i64::from(quantity).checked_mul(unit_cost_cents) {
        Some(c) => c,
        None => laravel::abort!(422, "Quote cost exceeds supported monetary range."),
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
    let title = input.title.trim().to_string();
    let item_description = input.item_description.trim().to_string();
    let unit_price_cents = input.unit_price_cents;

    db::transaction(async |_| {
        let qnum = next_quote_number(org_id).await?;
        let quote = create!(Quote {
            organization_id: org_id,
            customer_id: customer_id,
            quote_number: Some(qnum),
            owner_user_id: Some(user_id),
            revision: 1,
            title: title.clone(),
            status: QuoteStatus::Draft.as_str(),
            currency: currency.clone(),
            subtotal_cents: total,
            discount_cents: 0,
            cost_total_cents: cost_total,
            total_cents: total,
        })
        .await?;

        create!(QuoteItem {
            organization_id: org_id,
            quote_id: quote.id,
            kind: "service",
            description: item_description.clone(),
            unit: "un",
            quantity: quantity,
            unit_cost_cents: unit_cost_cents,
            unit_price_cents: unit_price_cents,
            discount_cents: 0,
            sort_order: 1,
        })
        .await?;

        audit::record(Some(user_id), Some(org_id), "quote.created", "quote", Some(quote.id)).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::route(index, ()))
}

/// Updates commercial header, terms, and header-level discount of a `draft` quote.
/// Refuses edits (`422`) once the proposal leaves `draft` (`AC-SALES-002`).
pub async fn update_header(
    user: Authenticated<User>,
    session: Session,
    quote: Quote,
    Valid(input): Valid<UpdateQuoteHeader>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    tenant_quote(&tenant, &quote).await?;
    if !tenant.can_permission(Permission::SalesQuotesEdit) {
        laravel::abort!(403, "Your role cannot edit quotes.");
    }

    let org_id = tenant.organization.id;
    let qid = quote.id;
    let user_id = user.id;
    let header_discount = input.discount_cents.unwrap_or(0);
    if header_discount < 0 {
        laravel::abort!(422, "Discount cannot be negative.");
    }

    if let Some(loc_id) = input.service_location_id {
        let valid_loc = ServiceLocation::first_where(
            ServiceLocation::id.eq(loc_id)
                & ServiceLocation::organization_id.eq(org_id)
                & ServiceLocation::customer_id.eq(quote.customer_id),
        )
        .await?
        .is_some();
        if !valid_loc {
            laravel::abort!(422, "Service location does not belong to this customer.");
        }
    }

    db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = Quote::query()
            .filter(Quote::id.eq(qid) & Quote::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        let status = QuoteStatus::parse(&locked.status).unwrap_or(QuoteStatus::Draft);
        if !status.is_editable() {
            laravel::abort!(422, "Only draft quotes can be edited; create a new revision instead.");
        }

        let items = QuoteItem::query()
            .filter(QuoteItem::organization_id.eq(org_id) & QuoteItem::quote_id.eq(qid))
            .get()
            .await?;
        let priced: Vec<PricedLine> = items
            .iter()
            .map(|i| PricedLine {
                quantity: i.quantity,
                unit_price_cents: i.unit_price_cents,
                unit_cost_cents: i.unit_cost_cents,
                discount_cents: i.discount_cents,
            })
            .collect();

        let totals = match compute_quote_totals(&priced, header_discount) {
            Ok(t) => t,
            Err(msg) => laravel::abort!(422, "{msg}"),
        };

        let next_version = locked.version + 1;
        update!(locked {
            title: input.title.trim(),
            service_location_id: input.service_location_id,
            subtotal_cents: totals.subtotal_cents,
            discount_cents: totals.discount_cents,
            cost_total_cents: totals.cost_total_cents,
            total_cents: totals.total_cents,
            version: next_version,
            valid_until: clean_opt(input.valid_until.as_deref()),
            payment_terms: clean_opt(input.payment_terms.as_deref()),
            execution_deadline: clean_opt(input.execution_deadline.as_deref()),
            notes: clean_opt(input.notes.as_deref()),
            terms: clean_opt(input.terms.as_deref()),
        })
        .await?;

        audit::record(Some(user_id), Some(org_id), "quote.updated", "quote", Some(qid)).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to(format!("/quotes/{qid}")))
}

/// Adds a catalog or custom item to a `draft` quote and recalculates totals atomically.
pub async fn add_item(
    user: Authenticated<User>,
    session: Session,
    quote: Quote,
    Valid(input): Valid<AddQuoteItem>,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    tenant_quote(&tenant, &quote).await?;
    if !tenant.can_permission(Permission::SalesQuotesEdit) {
        laravel::abort!(403, "Your role cannot edit quotes.");
    }

    let org_id = tenant.organization.id;
    let qid = quote.id;
    let user_id = user.id;

    let catalog = if let Some(cat_id) = input.catalog_item_id {
        match CatalogItem::first_where(CatalogItem::id.eq(cat_id) & CatalogItem::organization_id.eq(org_id)).await? {
            Some(c) => Some(c),
            None => laravel::abort!(404),
        }
    } else {
        None
    };

    let description = clean_opt(input.description.as_deref())
        .or_else(|| catalog.as_ref().map(|c| c.name.clone()))
        .unwrap_or_default();
    if description.is_empty() {
        laravel::abort!(422, "Item description is required.");
    }

    let kind = input
        .kind
        .as_deref()
        .filter(|k| matches!(*k, "product" | "service"))
        .or_else(|| catalog.as_ref().map(|c| c.kind.as_str()))
        .unwrap_or("service")
        .to_string();
    let unit = clean_opt(input.unit.as_deref())
        .or_else(|| catalog.as_ref().map(|c| c.unit.clone()))
        .unwrap_or_else(|| "un".to_string());
    let quantity = input.quantity.unwrap_or(1);
    let unit_price_cents = input
        .unit_price_cents
        .or_else(|| catalog.as_ref().map(|c| c.price_cents))
        .unwrap_or(-1);
    let unit_cost_cents = input
        .unit_cost_cents
        .or_else(|| catalog.as_ref().map(|c| c.cost_cents))
        .unwrap_or(0);
    let line_discount_cents = input.discount_cents.unwrap_or(0);
    let catalog_item_id = catalog.as_ref().map(|c| c.id);

    // Pre-validate single line bounds before taking lock.
    let single_line = [PricedLine {
        quantity,
        unit_price_cents,
        unit_cost_cents,
        discount_cents: line_discount_cents,
    }];
    if let Err(msg) = compute_quote_totals(&single_line, 0) {
        laravel::abort!(422, "{msg}");
    }

    db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = Quote::query()
            .filter(Quote::id.eq(qid) & Quote::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        let status = QuoteStatus::parse(&locked.status).unwrap_or(QuoteStatus::Draft);
        if !status.is_editable() {
            laravel::abort!(422, "Cannot add items to a non-draft quote; create a revision instead.");
        }

        let existing_items = QuoteItem::query()
            .filter(QuoteItem::organization_id.eq(org_id) & QuoteItem::quote_id.eq(qid))
            .get()
            .await?;
        let next_order = (existing_items.len() as i32) + 1;

        create!(QuoteItem {
            organization_id: org_id,
            quote_id: qid,
            catalog_item_id: catalog_item_id,
            kind: kind.clone(),
            description: description.clone(),
            unit: unit.clone(),
            quantity: quantity,
            unit_cost_cents: unit_cost_cents,
            unit_price_cents: unit_price_cents,
            discount_cents: line_discount_cents,
            sort_order: next_order,
        })
        .await?;

        let mut lines: Vec<PricedLine> = existing_items
            .iter()
            .map(|i| PricedLine {
                quantity: i.quantity,
                unit_price_cents: i.unit_price_cents,
                unit_cost_cents: i.unit_cost_cents,
                discount_cents: i.discount_cents,
            })
            .collect();
        lines.push(PricedLine {
            quantity,
            unit_price_cents,
            unit_cost_cents,
            discount_cents: line_discount_cents,
        });

        let totals = match compute_quote_totals(&lines, locked.discount_cents) {
            Ok(t) => t,
            Err(msg) => laravel::abort!(422, "{msg}"),
        };

        let next_version = locked.version + 1;
        update!(locked {
            subtotal_cents: totals.subtotal_cents,
            cost_total_cents: totals.cost_total_cents,
            total_cents: totals.total_cents,
            version: next_version,
        })
        .await?;

        audit::record(Some(user_id), Some(org_id), "quote.item_added", "quote", Some(qid)).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to(format!("/quotes/{qid}")))
}

/// Removes an item from a `draft` quote and recalculates totals atomically.
pub async fn remove_item(
    user: Authenticated<User>,
    session: Session,
    quote: Quote,
    quote_item: QuoteItem,
) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    tenant_quote(&tenant, &quote).await?;
    if quote_item.quote_id != quote.id || quote_item.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::SalesQuotesEdit) {
        laravel::abort!(403, "Your role cannot edit quotes.");
    }

    let org_id = tenant.organization.id;
    let qid = quote.id;
    let item_id = quote_item.id;
    let user_id = user.id;

    db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = Quote::query()
            .filter(Quote::id.eq(qid) & Quote::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        let status = QuoteStatus::parse(&locked.status).unwrap_or(QuoteStatus::Draft);
        if !status.is_editable() {
            laravel::abort!(422, "Cannot remove items from a non-draft quote.");
        }

        if let Some(target) = QuoteItem::first_where(QuoteItem::id.eq(item_id) & QuoteItem::quote_id.eq(qid)).await? {
            target.delete().await?;
        }

        let remaining = QuoteItem::query()
            .filter(QuoteItem::organization_id.eq(org_id) & QuoteItem::quote_id.eq(qid))
            .get()
            .await?;

        let lines: Vec<PricedLine> = remaining
            .iter()
            .map(|i| PricedLine {
                quantity: i.quantity,
                unit_price_cents: i.unit_price_cents,
                unit_cost_cents: i.unit_cost_cents,
                discount_cents: i.discount_cents,
            })
            .collect();

        let clamped_discount = locked.discount_cents.min(
            lines
                .iter()
                .map(|l| i64::from(l.quantity) * l.unit_price_cents - l.discount_cents)
                .sum::<i64>()
                .max(0),
        );
        let totals = match compute_quote_totals(&lines, clamped_discount) {
            Ok(t) => t,
            Err(msg) => laravel::abort!(422, "{msg}"),
        };

        let next_version = locked.version + 1;
        update!(locked {
            subtotal_cents: totals.subtotal_cents,
            discount_cents: totals.discount_cents,
            cost_total_cents: totals.cost_total_cents,
            total_cents: totals.total_cents,
            version: next_version,
        })
        .await?;

        audit::record(Some(user_id), Some(org_id), "quote.item_removed", "quote", Some(qid)).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to(format!("/quotes/{qid}")))
}

/// Creates an editable `draft` revision (`revision = parent.revision + 1`)
/// copying all lines and commercial terms atomically while leaving the
/// original sent/approved proposal completely immutable (`AC-SALES-002`).
pub async fn revise(user: Authenticated<User>, session: Session, quote: Quote) -> laravel::Result<Redirect> {
    let tenant = active_write_tenant(&user, &session).await?;
    tenant_quote(&tenant, &quote).await?;
    if !tenant.can_permission(Permission::SalesQuotesCreate) {
        laravel::abort!(403, "Your role cannot revise quotes.");
    }

    let org_id = tenant.organization.id;
    let source_id = quote.id;
    let user_id = user.id;

    let new_quote_id = db::transaction_with_attempts(3, async |_| {
        let Some(source) = Quote::query()
            .filter(Quote::id.eq(source_id) & Quote::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        let items = QuoteItem::query()
            .filter(QuoteItem::organization_id.eq(org_id) & QuoteItem::quote_id.eq(source_id))
            .order_by(QuoteItem::sort_order.asc())
            .order_by(QuoteItem::id.asc())
            .get()
            .await?;

        let qnum = match source.quote_number.clone() {
            Some(n) => n,
            None => next_quote_number(org_id).await?,
        };

        let revised = create!(Quote {
            organization_id: org_id,
            customer_id: source.customer_id,
            quote_number: Some(qnum),
            service_location_id: source.service_location_id,
            owner_user_id: Some(user_id),
            revision: source.revision + 1,
            parent_quote_id: Some(source.id),
            title: source.title.clone(),
            status: QuoteStatus::Draft.as_str(),
            currency: source.currency.clone(),
            subtotal_cents: source.subtotal_cents,
            discount_cents: source.discount_cents,
            cost_total_cents: source.cost_total_cents,
            total_cents: source.total_cents,
            valid_until: source.valid_until.clone(),
            payment_terms: source.payment_terms.clone(),
            execution_deadline: source.execution_deadline.clone(),
            notes: source.notes.clone(),
            terms: source.terms.clone(),
        })
        .await?;

        for item in &items {
            create!(QuoteItem {
                organization_id: org_id,
                quote_id: revised.id,
                catalog_item_id: item.catalog_item_id,
                kind: item.kind.clone(),
                description: item.description.clone(),
                unit: item.unit.clone(),
                quantity: item.quantity,
                unit_cost_cents: item.unit_cost_cents,
                unit_price_cents: item.unit_price_cents,
                discount_cents: item.discount_cents,
                sort_order: item.sort_order,
            })
            .await?;
        }

        audit::record(Some(user_id), Some(org_id), "quote.revised", "quote", Some(revised.id)).await?;

        Ok(revised.id)
    })
    .await?;

    Ok(Redirect::to(format!("/quotes/{new_quote_id}")))
}

/// Generates and streams a real PDF 1.4 commercial proposal (`FIND-015`).
pub async fn pdf(user: Authenticated<User>, session: Session, quote: Quote) -> laravel::Result<Response> {
    let tenant = active_tenant(&user, &session).await?;
    tenant_quote(&tenant, &quote).await?;
    if !tenant.can_permission(Permission::SalesQuotesRead) {
        laravel::abort!(403, "Your role cannot export quote PDFs.");
    }

    build_quote_pdf_response(&tenant.organization.name, &quote).await
}

/// Shared pure-Rust PDF response builder used by both backoffice and customer portal.
pub async fn build_quote_pdf_response(organization_name: &str, quote: &Quote) -> laravel::Result<Response> {
    let customer = Customer::find(quote.customer_id).await?;
    let items = QuoteItem::query()
        .filter(QuoteItem::organization_id.eq(quote.organization_id) & QuoteItem::quote_id.eq(quote.id))
        .order_by(QuoteItem::sort_order.asc())
        .order_by(QuoteItem::id.asc())
        .get()
        .await?;
    let location = if let Some(loc_id) = quote.service_location_id {
        ServiceLocation::find(loc_id).await?
    } else {
        None
    };

    let location_label = location.map(|l| match l.city {
        Some(city) if !city.is_empty() => format!("{} — {}, {}", l.label, l.address, city),
        _ => format!("{} — {}", l.label, l.address),
    });

    let pdf_lines: Vec<QuotePdfLine<'_>> = items
        .iter()
        .map(|item| {
            let gross = i64::from(item.quantity).saturating_mul(item.unit_price_cents);
            QuotePdfLine {
                description: &item.description,
                unit: &item.unit,
                quantity: item.quantity,
                unit_price_cents: item.unit_price_cents,
                discount_cents: item.discount_cents,
                net_total_cents: (gross - item.discount_cents).max(0),
            }
        })
        .collect();

    let fallback_number = format!("ORC-{:04}", quote.id);
    let qnum = quote.quote_number.as_deref().unwrap_or(&fallback_number);
    let customer_name = customer.as_ref().map(|c| c.name.as_str()).unwrap_or("Cliente");
    let customer_doc = customer.as_ref().and_then(|c| c.document.as_deref());
    let status_label = match quote.status.as_str() {
        "draft" => "Rascunho",
        "sent" => "Enviada",
        "viewed" => "Visualizada",
        "approved" => "Aprovada",
        "rejected" => "Recusada",
        "expired" => "Expirada",
        "canceled" => "Cancelada",
        "converted" => "Convertida em OS",
        other => other,
    };

    let subtotal = if quote.subtotal_cents > 0 {
        quote.subtotal_cents
    } else {
        quote.total_cents + quote.discount_cents
    };

    let bytes = render_quote_pdf(&QuotePdfDocument {
        organization_name,
        quote_number: qnum,
        revision: quote.revision,
        title: &quote.title,
        status_label,
        customer_name,
        customer_document: customer_doc,
        location_label: location_label.as_deref(),
        currency: &quote.currency,
        valid_until: quote.valid_until.as_deref(),
        payment_terms: quote.payment_terms.as_deref(),
        execution_deadline: quote.execution_deadline.as_deref(),
        notes: quote.notes.as_deref(),
        terms: quote.terms.as_deref(),
        lines: &pdf_lines,
        subtotal_cents: subtotal,
        discount_cents: quote.discount_cents,
        total_cents: quote.total_cents,
    });

    let safe_num: String = qnum
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    let filename = format!("proposta-{}-r{}.pdf", safe_num, quote.revision);

    let mut response = Response::new(bytes);
    response
        .headers_mut()
        .insert("content-type", "application/pdf".parse().expect("valid header"));
    response.headers_mut().insert(
        "content-disposition",
        format!("inline; filename=\"{filename}\"")
            .parse()
            .expect("valid header"),
    );
    response
        .headers_mut()
        .insert("cache-control", "private, no-store".parse().expect("valid header"));
    Ok(response)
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

    Ok(Redirect::back())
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

        let order_number = crate::http::handlers::work_orders::next_order_number(org_id).await?;
        let work_order = create!(WorkOrder {
            organization_id: org_id,
            customer_id: locked.customer_id,
            service_location_id: locked.service_location_id,
            quote_id: Some(quote_id),
            order_number: Some(order_number),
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

fn clean_opt(value: Option<&str>) -> Option<String> {
    value.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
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
        "quote_number": quote.quote_number,
        "revision": quote.revision,
        "title": quote.title,
        "status": quote.status,
        "currency": quote.currency,
        "total_cents": quote.total_cents,
    })
}
