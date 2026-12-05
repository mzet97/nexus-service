//! Pure-Rust PDF 1.4 document generator (SPEC-005, SPEC-021 / FIND-015).
//!
//! Generates real, self-contained A4 PDF documents (`%PDF-1.4`) with full
//! Portuguese-BR accent support via WinAnsiEncoding (CP1252), automatic
//! multi-page pagination, tabular sections, and zero external paid services or
//! headless browser dependencies (100% compatible with distroless Cloud Run).

use crate::support::nexus_domain::format_brl_cents;

const PAGE_WIDTH: f32 = 595.28; // A4 width in pt
const PAGE_HEIGHT: f32 = 841.89; // A4 height in pt
const MARGIN_X: f32 = 46.0;
const TOP_Y: f32 = 795.0;
const BOTTOM_Y: f32 = 58.0;

/// Line entry rendered inside a commercial proposal PDF.
pub struct QuotePdfLine<'a> {
    /// Line item description.
    pub description: &'a str,
    /// Unit of measure (e.g. `un`, `h`, `m`).
    pub unit: &'a str,
    /// Quantity.
    pub quantity: i32,
    /// Unit selling price in minor units.
    pub unit_price_cents: i64,
    /// Line discount in minor units.
    pub discount_cents: i64,
    /// Net line total in minor units.
    pub net_total_cents: i64,
}

/// Complete commercial proposal PDF data transfer object.
/// Internal costs and margins are deliberately omitted so the same document
/// contract never leaks sensitive internal financial data to customers.
pub struct QuotePdfDocument<'a> {
    /// Tenant company name.
    pub organization_name: &'a str,
    /// Commercial quote number (e.g. `ORC-0001`).
    pub quote_number: &'a str,
    /// Revision number.
    pub revision: i32,
    /// Proposal title.
    pub title: &'a str,
    /// Human-readable status label.
    pub status_label: &'a str,
    /// Customer display name.
    pub customer_name: &'a str,
    /// Optional customer CPF/CNPJ.
    pub customer_document: Option<&'a str>,
    /// Optional service location summary.
    pub location_label: Option<&'a str>,
    /// ISO currency code (`BRL`).
    pub currency: &'a str,
    /// Validity date string, if set.
    pub valid_until: Option<&'a str>,
    /// Payment terms, if set.
    pub payment_terms: Option<&'a str>,
    /// Execution deadline, if set.
    pub execution_deadline: Option<&'a str>,
    /// Commercial notes, if set.
    pub notes: Option<&'a str>,
    /// Terms and conditions, if set.
    pub terms: Option<&'a str>,
    /// Priced lines.
    pub lines: &'a [QuotePdfLine<'a>],
    /// Subtotal in minor units.
    pub subtotal_cents: i64,
    /// Header discount in minor units.
    pub discount_cents: i64,
    /// Final total in minor units.
    pub total_cents: i64,
}

/// Checklist entry rendered inside a technical work order PDF.
pub struct WorkOrderPdfCheck<'a> {
    /// Checklist item label.
    pub label: &'a str,
    /// Required flag.
    pub required: bool,
    /// Completed flag.
    pub done: bool,
}

/// Work order technical report PDF DTO.
pub struct WorkOrderPdfDocument<'a> {
    /// Tenant company name.
    pub organization_name: &'a str,
    /// Work order id.
    pub order_id: i64,
    /// Work order title.
    pub title: &'a str,
    /// Human-readable status label.
    pub status_label: &'a str,
    /// Customer name.
    pub customer_name: &'a str,
    /// Scheduled date label.
    pub scheduled_for: Option<&'a str>,
    /// IANA timezone.
    pub timezone: &'a str,
    /// Technical report text.
    pub report: Option<&'a str>,
    /// Checklist entries.
    pub checklist: &'a [WorkOrderPdfCheck<'a>],
}

/// Renders a commercial proposal to valid PDF 1.4 bytes.
pub fn render_quote_pdf(doc: &QuotePdfDocument<'_>) -> Vec<u8> {
    let mut builder = PdfBuilder::new();

    // Header band
    builder.heading(doc.organization_name);
    builder.subheading(&format!(
        "PROPOSTA COMERCIAL {} · Revisão {} · Status: {}",
        doc.quote_number, doc.revision, doc.status_label
    ));
    builder.rule();

    builder.label_value("Título:", doc.title);
    builder.label_value("Cliente:", doc.customer_name);
    if let Some(doc_id) = doc.customer_document.filter(|s| !s.trim().is_empty()) {
        builder.label_value("CPF / CNPJ:", doc_id);
    }
    if let Some(loc) = doc.location_label.filter(|s| !s.trim().is_empty()) {
        builder.label_value("Local de atendimento:", loc);
    }
    if let Some(valid) = doc.valid_until.filter(|s| !s.trim().is_empty()) {
        builder.label_value("Validade da proposta:", valid);
    }
    if let Some(deadline) = doc.execution_deadline.filter(|s| !s.trim().is_empty()) {
        builder.label_value("Prazo de execução:", deadline);
    }

    builder.spacer(8.0);
    builder.section("ITENS DA PROPOSTA");
    builder.text_bold("Item / Descrição                                  Qtd   Unid   Unitário        Total");
    builder.rule();

    for (idx, line) in doc.lines.iter().enumerate() {
        let unit_fmt = format_brl_cents(line.unit_price_cents, doc.currency);
        let total_fmt = format_brl_cents(line.net_total_cents, doc.currency);
        let title_prefix = format!("{}. {}", idx + 1, line.description);
        let truncated = truncate_chars(&title_prefix, 46);
        let row = format!(
            "{:<48} {:>4}   {:<5} {:>12} {:>12}",
            truncated, line.quantity, line.unit, unit_fmt, total_fmt
        );
        builder.mono(&row);
        if line.discount_cents > 0 {
            builder.text_muted(&format!(
                "    Desconto no item: -{}",
                format_brl_cents(line.discount_cents, doc.currency)
            ));
        }
    }

    builder.rule();
    builder.label_value("Subtotal:", &format_brl_cents(doc.subtotal_cents, doc.currency));
    if doc.discount_cents > 0 {
        builder.label_value(
            "Desconto comercial:",
            &format!("-{}", format_brl_cents(doc.discount_cents, doc.currency)),
        );
    }
    builder.text_bold(&format!(
        "TOTAL DA PROPOSTA: {}",
        format_brl_cents(doc.total_cents, doc.currency)
    ));

    if let Some(pay) = doc.payment_terms.filter(|s| !s.trim().is_empty()) {
        builder.spacer(8.0);
        builder.section("CONDIÇÕES DE PAGAMENTO");
        builder.wrapped(pay, 88);
    }

    if let Some(notes) = doc.notes.filter(|s| !s.trim().is_empty()) {
        builder.spacer(6.0);
        builder.section("OBSERVAÇÕES");
        builder.wrapped(notes, 88);
    }

    if let Some(terms) = doc.terms.filter(|s| !s.trim().is_empty()) {
        builder.spacer(6.0);
        builder.section("TERMOS E GARANTIAS");
        builder.wrapped(terms, 88);
    }

    builder.spacer(14.0);
    builder.text_muted("Documento gerado pelo Nexus Service · Valores expressos em unidade monetária exata.");
    builder.finish()
}

/// Renders a technical work order report to valid PDF 1.4 bytes.
pub fn render_work_order_pdf(doc: &WorkOrderPdfDocument<'_>) -> Vec<u8> {
    let mut builder = PdfBuilder::new();

    builder.heading(doc.organization_name);
    builder.subheading(&format!(
        "RELATÓRIO TÉCNICO · Ordem de Serviço #{} · Status: {}",
        doc.order_id, doc.status_label
    ));
    builder.rule();

    builder.label_value("Atendimento:", doc.title);
    builder.label_value("Cliente:", doc.customer_name);
    if let Some(sched) = doc.scheduled_for.filter(|s| !s.trim().is_empty()) {
        builder.label_value("Agendamento:", &format!("{sched} ({})", doc.timezone));
    }

    builder.spacer(8.0);
    builder.section("CHECKLIST TÉCNICO");
    if doc.checklist.is_empty() {
        builder.text_muted("Nenhum item de checklist registrado.");
    } else {
        for item in doc.checklist {
            let mark = if item.done { "[X]" } else { "[ ]" };
            let req = if item.required { " (obrigatório)" } else { "" };
            builder.wrapped(&format!("{mark} {}{req}", item.label), 88);
        }
    }

    builder.spacer(8.0);
    builder.section("PARECER TÉCNICO");
    match doc.report.filter(|s| !s.trim().is_empty()) {
        Some(text) => builder.wrapped(text, 88),
        None => builder.text_muted("Nenhum parecer técnico registrado até o momento."),
    }

    builder.spacer(14.0);
    builder.text_muted("Relatório gerado pelo Nexus Service.");
    builder.finish()
}

struct PdfBuilder {
    pages: Vec<String>,
    current: String,
    y: f32,
}

impl PdfBuilder {
    fn new() -> Self {
        Self {
            pages: Vec::new(),
            current: String::new(),
            y: TOP_Y,
        }
    }

    fn ensure_space(&mut self, height: f32) {
        if self.y - height < BOTTOM_Y {
            let finished = std::mem::take(&mut self.current);
            self.pages.push(finished);
            self.y = TOP_Y;
        }
    }

    fn spacer(&mut self, pts: f32) {
        self.y -= pts;
        if self.y < BOTTOM_Y {
            let finished = std::mem::take(&mut self.current);
            self.pages.push(finished);
            self.y = TOP_Y;
        }
    }

    fn draw_line(&mut self, font: &str, size: f32, gray: f32, text: &str, leading: f32) {
        self.ensure_space(leading);
        let escaped = pdf_winansi_escape(text);
        self.current.push_str(&format!(
            "BT /{font} {size:.1} Tf {gray:.2} g 1 0 0 1 {MARGIN_X:.2} {:.2} Tm ({escaped}) Tj ET\n",
            self.y
        ));
        self.y -= leading;
    }

    fn heading(&mut self, text: &str) {
        self.draw_line("F2", 16.0, 0.08, text, 22.0);
    }

    fn subheading(&mut self, text: &str) {
        self.draw_line("F1", 10.0, 0.32, text, 16.0);
    }

    fn section(&mut self, text: &str) {
        self.draw_line("F2", 10.5, 0.25, text, 15.0);
    }

    fn text_bold(&mut self, text: &str) {
        self.draw_line("F2", 10.0, 0.08, text, 15.0);
    }

    fn text_muted(&mut self, text: &str) {
        self.draw_line("F1", 8.5, 0.42, text, 13.0);
    }

    fn mono(&mut self, text: &str) {
        self.draw_line("F3", 8.5, 0.12, text, 13.0);
    }

    fn label_value(&mut self, label: &str, value: &str) {
        self.wrapped(&format!("{label} {value}"), 88);
    }

    fn wrapped(&mut self, text: &str, max_chars: usize) {
        for raw_line in text.lines() {
            let mut line = String::new();
            for word in raw_line.split_whitespace() {
                if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > max_chars {
                    self.draw_line("F1", 9.5, 0.12, &line, 14.0);
                    line.clear();
                }
                if !line.is_empty() {
                    line.push(' ');
                }
                line.push_str(word);
            }
            if !line.is_empty() {
                self.draw_line("F1", 9.5, 0.12, &line, 14.0);
            }
        }
    }

    fn rule(&mut self) {
        self.ensure_space(10.0);
        let x2 = PAGE_WIDTH - MARGIN_X;
        self.current.push_str(&format!(
            "0.82 G 0.6 w {MARGIN_X:.2} {:.2} m {x2:.2} {:.2} l S 0 G\n",
            self.y + 4.0,
            self.y + 4.0
        ));
        self.y -= 10.0;
    }

    fn finish(mut self) -> Vec<u8> {
        if !self.current.is_empty() || self.pages.is_empty() {
            self.pages.push(self.current);
        }

        // PDF object layout:
        // 1: Catalog
        // 2: Pages
        // 3: Font F1 (Helvetica, WinAnsiEncoding)
        // 4: Font F2 (Helvetica-Bold, WinAnsiEncoding)
        // 5: Font F3 (Courier, WinAnsiEncoding)
        // For each page i:
        //   page_obj = 6 + 2*i
        //   content_obj = 6 + 2*i + 1
        let page_count = self.pages.len();
        let mut kids = Vec::with_capacity(page_count);
        for i in 0..page_count {
            kids.push(format!("{} 0 R", 6 + 2 * i));
        }

        let mut objects: Vec<Vec<u8>> = Vec::with_capacity(5 + page_count * 2);
        objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
        objects.push(format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), page_count).into_bytes());
        objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec());
        objects
            .push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_vec());
        objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>".to_vec());

        for (i, content) in self.pages.iter().enumerate() {
            let content_obj_num = 6 + 2 * i + 1;
            let page_dict = format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH:.2} {PAGE_HEIGHT:.2}] \
                 /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R >> >> /Contents {content_obj_num} 0 R >>"
            );
            objects.push(page_dict.into_bytes());

            let bytes = content.as_bytes();
            let mut stream = format!("<< /Length {} >>\nstream\n", bytes.len()).into_bytes();
            stream.extend_from_slice(bytes);
            stream.extend_from_slice(b"endstream");
            objects.push(stream);
        }

        let mut out = Vec::new();
        out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

        let mut offsets = Vec::with_capacity(objects.len() + 1);
        offsets.push(0_usize);
        for (idx, obj) in objects.iter().enumerate() {
            offsets.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n", idx + 1).as_bytes());
            out.extend_from_slice(obj);
            out.extend_from_slice(b"\nendobj\n");
        }

        let xref_offset = out.len();
        out.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
        out.extend_from_slice(b"0000000000 65535 f \n");
        for offset in &offsets[1..] {
            out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
        }

        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
                objects.len() + 1,
                xref_offset
            )
            .as_bytes(),
        );

        out
    }
}

fn truncate_chars(text: &str, max: usize) -> String {
    let mut out = String::new();
    for (i, ch) in text.chars().enumerate() {
        if i >= max {
            break;
        }
        out.push(ch);
    }
    out
}

/// Encodes Unicode text into PDF literal string bytes using WinAnsiEncoding
/// (CP1252), escaping parentheses and backslashes safely.
fn pdf_winansi_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    for ch in text.chars() {
        let code: u8 = match ch {
            '\\' => {
                out.push_str("\\\\");
                continue;
            }
            '(' => {
                out.push_str("\\(");
                continue;
            }
            ')' => {
                out.push_str("\\)");
                continue;
            }
            ' '..='~' => ch as u8,
            '—' => 0x97,
            '–' => 0x96,
            '·' => 0xB7,
            '€' => 0x80,
            c if (0xA0..=0xFF).contains(&(c as u32)) => c as u8,
            _ => b'?',
        };
        if (0x20..=0x7E).contains(&code) {
            out.push(code as char);
        } else {
            out.push_str(&format!("\\{code:03o}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_pdf_1_4_for_quote_without_internal_costs() {
        let lines = [QuotePdfLine {
            description: "Câmera IP Bullet 4K com instalação",
            unit: "un",
            quantity: 8,
            unit_price_cents: 25_000,
            discount_cents: 0,
            net_total_cents: 200_000,
        }];
        let bytes = render_quote_pdf(&QuotePdfDocument {
            organization_name: "Nexus Segurança Eletrônica",
            quote_number: "ORC-0001",
            revision: 2,
            title: "Implantação CFTV Condomínio",
            status_label: "Enviada",
            customer_name: "Condomínio Vista Alegre",
            customer_document: Some("11.222.333/0001-81"),
            location_label: Some("Portaria Principal"),
            currency: "BRL",
            valid_until: Some("2026-12-31"),
            payment_terms: Some("50% na aprovação e 50% na entrega."),
            execution_deadline: Some("5 dias úteis"),
            notes: Some("Inclui treinamento do síndico."),
            terms: Some("Garantia de 12 meses."),
            lines: &lines,
            subtotal_cents: 200_000,
            discount_cents: 10_000,
            total_cents: 190_000,
        });

        assert!(bytes.starts_with(b"%PDF-1.4\n"));
        assert!(bytes.ends_with(b"%%EOF\n"));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("ORC-0001"));
        assert!(text.contains("R$ 1.900,00"));
        assert!(!text.contains("cost_total_cents"));
    }
}
