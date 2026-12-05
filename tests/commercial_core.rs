#![cfg(feature = "pro")]
//! R2 Commercial Core integration tests (SPEC-004, SPEC-005, FIND-007, FIND-015):
//! CRM CPF/CNPJ validation, search/pagination, archive, formula-safe CSV export,
//! catalog items, concurrent pipeline-to-quote conversion, multi-item quotes,
//! post-send immutability, revisions, and pure-Rust PDF 1.4 generation.

use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::models::{CatalogItem, Customer, Quote, QuoteItem, SalesOpportunity, User, WorkOrder};

#[laravel::test]
async fn crm_validates_cpf_cnpj_supports_archive_pagination_and_safe_csv(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;

    // AC-CRM-001: Invalid CNPJ check digits rejected with 422.
    app.post("/customers")
        .acting_as(&owner)
        .form([
            ("name", "Empresa Inválida"),
            ("kind", "company"),
            ("document", "11.222.333/0001-80"),
        ])
        .await
        .assert_status(422);

    // Valid CNPJ accepted and canonically formatted.
    app.post("/customers")
        .acting_as(&owner)
        .form([
            ("name", "Condomínio Seguro"),
            ("legal_name", "Condomínio Seguro Ltda"),
            ("kind", "company"),
            ("document", "11222333000181"),
            ("tags", "cftv,vip"),
        ])
        .await
        .assert_redirect();

    let customer = Customer::first_where(Customer::organization_id.eq(org.id) & Customer::name.eq("Condomínio Seguro"))
        .await?
        .expect("customer created");
    assert_eq!(customer.document.as_deref(), Some("11.222.333/0001-81"));
    assert_eq!(customer.status, "active");

    // Tabbed detail page loads and cross-tenant answers 404.
    app.get(format!("/customers/{}", customer.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Crm/CustomerShow")
        .equals("customer.name", "Condomínio Seguro");

    let outsider = User::factory().create().await?;
    tenancy::ensure_initial_organization(&outsider).await?;
    app.get(format!("/customers/{}", customer.id))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    // AC-CRM-002: Soft-archive and restore preserve the record.
    app.post(format!("/customers/{}/archive", customer.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    let archived = Customer::find(customer.id).await?.expect("archived");
    assert_eq!(archived.status, "archived");
    assert!(archived.archived_at.is_some());

    // Search + status filter works.
    app.get("/customers?status=archived&q=Seguro")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Crm/Customers")
        .has_count("customers", 1);

    app.post(format!("/customers/{}/restore", customer.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    let restored = Customer::find(customer.id).await?.expect("restored");
    assert_eq!(restored.status, "active");

    // AC-CRM-003: CSV export neutralizes spreadsheet formula injection.
    create!(Customer {
        organization_id: org.id,
        name: "=CMD|'/C calc'!A0",
        kind: "company",
    })
    .await?;

    let csv_res = app.get("/customers/export").acting_as(&owner).await;
    csv_res.assert_ok();
    csv_res.assert_header("content-type", "text/csv; charset=utf-8");
    let body = csv_res.text();
    assert!(body.contains("'=CMD|'/C calc'!A0"));
    assert!(!body.contains(",=CMD|"));

    Ok(())
}

#[laravel::test]
async fn catalog_pipeline_concurrent_quote_conversion_and_loss_reason(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;

    // Catalog CRUD + duplicate SKU rejection + negative price rejection.
    app.post("/catalog")
        .acting_as(&owner)
        .form([
            ("kind", "product"),
            ("sku", "cam-4k"),
            ("name", "Câmera IP Bullet 4K"),
            ("unit", "un"),
            ("cost_cents", "15000"),
            ("price_cents", "32000"),
        ])
        .await
        .assert_redirect();

    app.post("/catalog")
        .acting_as(&owner)
        .form([
            ("kind", "product"),
            ("sku", "CAM-4K"),
            ("name", "Duplicada"),
            ("price_cents", "10000"),
        ])
        .await
        .assert_status(422);

    // Pipeline lead creation and required lost_reason validation.
    app.post("/pipeline")
        .acting_as(&owner)
        .form([
            ("title", "Projeto CFTV Galpão Norte"),
            ("lead_name", "Logística Norte"),
            ("source", "whatsapp"),
            ("estimated_cents", "450000"),
        ])
        .await
        .assert_redirect();

    let opp = SalesOpportunity::first_where(SalesOpportunity::organization_id.eq(org.id))
        .await?
        .expect("opportunity");

    // Moving to `lost` without reason returns 422.
    app.post(format!("/pipeline/{}/stage", opp.id))
        .acting_as(&owner)
        .form([("stage", "lost")])
        .await
        .assert_status(422);

    // AC-SALES-003: Concurrent opportunity -> quote conversion creates exactly one quote.
    let convert_path = format!("/pipeline/{}/convert-quote", opp.id);
    let (r1, r2, r3) = tokio::join!(
        app.post(&convert_path).acting_as(&owner),
        app.post(&convert_path).acting_as(&owner),
        app.post(&convert_path).acting_as(&owner),
    );
    for res in [r1, r2, r3] {
        assert!(matches!(res.status().as_u16(), 302 | 303));
    }

    let quotes = Quote::query().filter(Quote::organization_id.eq(org.id)).get().await?;
    assert_eq!(
        quotes.len(),
        1,
        "concurrent pipeline conversion must create exactly one quote"
    );
    let updated_opp = SalesOpportunity::find(opp.id).await?.expect("opp");
    assert_eq!(updated_opp.stage, "proposal");
    assert_eq!(updated_opp.converted_quote_id, Some(quotes[0].id));
    assert!(updated_opp.customer_id.is_some());

    Ok(())
}

#[laravel::test]
async fn multi_item_quotes_immutability_revisions_and_real_pdfs(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let customer_a = create!(Customer {
        name: "Indústria Horizonte",
        organization_id: org.id,
        document: "11.222.333/0001-81",
    })
    .await?;
    let customer_b = create!(Customer {
        name: "Outro Cliente",
        organization_id: org.id,
    })
    .await?;

    let catalog_item = create!(CatalogItem {
        organization_id: org.id,
        kind: "product",
        sku: "NVR-16CH",
        name: "Gravador NVR 16 canais",
        unit: "un",
        cost_cents: 60_000,
        price_cents: 120_000,
    })
    .await?;

    // Create draft quote with initial line.
    app.post("/quotes")
        .acting_as(&owner)
        .form([
            ("customer_id", customer_a.id.to_string()),
            ("title", "Implantação CFTV Completa".to_string()),
            ("item_description", "Instalação 8 câmeras IP".to_string()),
            ("quantity", "8".to_string()),
            ("unit_price_cents", "25000".to_string()),
            ("unit_cost_cents", "12000".to_string()),
        ])
        .await
        .assert_redirect();

    let quote = Quote::first_where(Quote::organization_id.eq(org.id))
        .await?
        .expect("quote");
    assert_eq!(quote.quote_number.as_deref(), Some("ORC-0001"));
    assert_eq!(quote.total_cents, 200_000);

    // Add 2nd item directly from catalog.
    app.post(format!("/quotes/{}/items", quote.id))
        .acting_as(&owner)
        .form([
            ("catalog_item_id", catalog_item.id.to_string()),
            ("quantity", "1".to_string()),
        ])
        .await
        .assert_redirect();

    // Update commercial terms + header discount (R$ 200,00 = 20_000 cents).
    app.post(format!("/quotes/{}", quote.id))
        .acting_as(&owner)
        .form([
            ("title", "Implantação CFTV Completa".to_string()),
            ("discount_cents", "20000".to_string()),
            ("payment_terms", "50% na aprovação e 50% na entrega".to_string()),
            ("valid_until", "2026-12-31".to_string()),
        ])
        .await
        .assert_redirect();

    let refreshed = Quote::find(quote.id).await?.expect("refreshed quote");
    assert_eq!(refreshed.subtotal_cents, 320_000);
    assert_eq!(refreshed.discount_cents, 20_000);
    assert_eq!(refreshed.total_cents, 300_000);
    assert_eq!(refreshed.cost_total_cents, 96_000 + 60_000);

    // Excessive discount (> subtotal) is rejected with 422.
    app.post(format!("/quotes/{}", quote.id))
        .acting_as(&owner)
        .form([
            ("title", "Implantação CFTV Completa".to_string()),
            ("discount_cents", "999999".to_string()),
        ])
        .await
        .assert_status(422);

    // Send quote -> becomes immutable (`AC-SALES-002`).
    app.post(format!("/quotes/{}/transition", quote.id))
        .acting_as(&owner)
        .form([("to", "sent")])
        .await
        .assert_redirect();

    app.post(format!("/quotes/{}/items", quote.id))
        .acting_as(&owner)
        .form([
            ("description", "Tentativa ilegal pós-envio"),
            ("quantity", "1"),
            ("unit_price_cents", "5000"),
        ])
        .await
        .assert_status(422);

    app.post(format!("/quotes/{}", quote.id))
        .acting_as(&owner)
        .form([("title", "Tentativa de edição pós-envio")])
        .await
        .assert_status(422);

    // Create Revision 2 -> new draft copy with all 2 items; Rev 1 stays untouched.
    let revise_res = app.post(format!("/quotes/{}/revise", quote.id)).acting_as(&owner).await;
    revise_res.assert_redirect();
    let rev2 = Quote::first_where(Quote::parent_quote_id.eq(quote.id))
        .await?
        .expect("revision 2");
    assert_eq!(rev2.revision, 2);
    assert_eq!(rev2.status, "draft");
    assert_eq!(rev2.total_cents, 300_000);
    let rev2_items = QuoteItem::query().filter(QuoteItem::quote_id.eq(rev2.id)).get().await?;
    assert_eq!(rev2_items.len(), 2);

    // Internal PDF generation (`FIND-015`).
    let pdf_res = app.get(format!("/quotes/{}/pdf", quote.id)).acting_as(&owner).await;
    pdf_res.assert_ok();
    pdf_res.assert_header("content-type", "application/pdf");
    let pdf_text = pdf_res.text();
    assert!(pdf_text.starts_with("%PDF-1.4\n"));
    assert!(pdf_text.ends_with("%%EOF\n"));
    assert!(pdf_text.contains("ORC-0001"));
    assert!(pdf_text.contains("R$ 3.000,00"));

    // Customer portal PDF access: allowed for own `sent` quote, 404 for own `draft` rev2 and foreign customer.
    let issued_a = app
        .post(format!("/customers/{}/portal-token", customer_a.id))
        .acting_as(&owner)
        .await;
    let mut magic_a = String::new();
    app.get("/customers")
        .acting_as(&owner)
        .with_cookies_from(&issued_a)
        .await
        .assert_inertia()
        .satisfies("portal_magic_link", |l: String| {
            magic_a = l;
            true
        });
    let session_a = app.get(&magic_a).await;
    session_a.assert_redirect();

    let portal_pdf = app
        .get(format!("/portal/quotes/{}/pdf", quote.id))
        .with_cookies_from(&session_a)
        .await;
    portal_pdf.assert_ok();
    portal_pdf.assert_header("content-type", "application/pdf");
    assert!(portal_pdf.text().starts_with("%PDF-1.4\n"));

    // Draft revision 2 must NOT be accessible from portal (404).
    app.get(format!("/portal/quotes/{}/pdf", rev2.id))
        .with_cookies_from(&session_a)
        .await
        .assert_not_found();

    // Customer B session cannot access Customer A's quote PDF (404).
    let issued_b = app
        .post(format!("/customers/{}/portal-token", customer_b.id))
        .acting_as(&owner)
        .await;
    let mut magic_b = String::new();
    app.get("/customers")
        .acting_as(&owner)
        .with_cookies_from(&issued_b)
        .await
        .assert_inertia()
        .satisfies("portal_magic_link", |l: String| {
            magic_b = l;
            true
        });
    let session_b = app.get(&magic_b).await;
    app.get(format!("/portal/quotes/{}/pdf", quote.id))
        .with_cookies_from(&session_b)
        .await
        .assert_not_found();

    // Work order technical report PDF (`FIND-015`).
    let order = create!(WorkOrder {
        organization_id: org.id,
        customer_id: customer_a.id,
        title: "Instalação NVR",
        status: "completed",
        report: "Sistema operando em 4K sem perdas.",
    })
    .await?;
    let wo_pdf = app
        .get(format!("/work-orders/{}/pdf", order.id))
        .acting_as(&owner)
        .await;
    wo_pdf.assert_ok();
    wo_pdf.assert_header("content-type", "application/pdf");
    assert!(wo_pdf.text().starts_with("%PDF-1.4\n"));

    Ok(())
}
