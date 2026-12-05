//! Nexus domain value objects, typed state machines, CPF/CNPJ validation,
//! safe multi-item money math, scheduling conflict math, template checklists,
//! evidence upload validation, and CSV sanitization (SPEC-004, SPEC-005,
//! SPEC-008, SPEC-009, SPEC-035).

use laravel::time::{Timestamp, civil};
use serde::{Deserialize, Serialize};

/// Typed quote lifecycle state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuoteStatus {
    /// Editable draft proposal.
    Draft,
    /// Sent to customer for review.
    Sent,
    /// Viewed by customer in the portal.
    Viewed,
    /// Approved and ready for conversion.
    Approved,
    /// Rejected by customer or staff.
    Rejected,
    /// Validity window elapsed.
    Expired,
    /// Canceled before conversion.
    Canceled,
    /// Atomically converted into a work order.
    Converted,
}

impl QuoteStatus {
    /// Parses a persisted quote status string.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "draft" => Some(Self::Draft),
            "sent" => Some(Self::Sent),
            "viewed" => Some(Self::Viewed),
            "approved" => Some(Self::Approved),
            "rejected" => Some(Self::Rejected),
            "expired" => Some(Self::Expired),
            "canceled" => Some(Self::Canceled),
            "converted" => Some(Self::Converted),
            _ => None,
        }
    }

    /// Canonical persisted status string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Sent => "sent",
            Self::Viewed => "viewed",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Expired => "expired",
            Self::Canceled => "canceled",
            Self::Converted => "converted",
        }
    }

    /// Whether the proposal is still mutable (only `draft` can be edited).
    pub fn is_editable(self) -> bool {
        matches!(self, Self::Draft)
    }

    /// Explicit allowed transitions for internal staff actions.
    pub fn can_transition_to(self, next: Self) -> bool {
        use QuoteStatus::*;
        matches!(
            (self, next),
            (Draft, Sent)
                | (Draft, Canceled)
                | (Sent, Viewed)
                | (Sent, Approved)
                | (Sent, Rejected)
                | (Sent, Expired)
                | (Sent, Canceled)
                | (Viewed, Approved)
                | (Viewed, Rejected)
                | (Viewed, Expired)
                | (Viewed, Canceled)
        )
    }

    /// Allowed customer decisions in the external portal.
    pub fn can_customer_decide(self, next: Self) -> bool {
        matches!(self, Self::Sent | Self::Viewed) && matches!(next, Self::Approved | Self::Rejected)
    }
}

/// Typed commercial pipeline stage for leads and opportunities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpportunityStage {
    /// Initial inbound or outbound lead.
    Lead,
    /// Qualified need and budget.
    Qualified,
    /// Proposal sent or being prepared.
    Proposal,
    /// Commercial negotiation in progress.
    Negotiation,
    /// Closed won.
    Won,
    /// Closed lost (requires lost_reason).
    Lost,
}

impl OpportunityStage {
    /// Parses a persisted pipeline stage string.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "lead" => Some(Self::Lead),
            "qualified" => Some(Self::Qualified),
            "proposal" => Some(Self::Proposal),
            "negotiation" => Some(Self::Negotiation),
            "won" => Some(Self::Won),
            "lost" => Some(Self::Lost),
            _ => None,
        }
    }

    /// Canonical persisted stage string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lead => "lead",
            Self::Qualified => "qualified",
            Self::Proposal => "proposal",
            Self::Negotiation => "negotiation",
            Self::Won => "won",
            Self::Lost => "lost",
        }
    }

    /// Whether the opportunity is still active in the open pipeline.
    pub fn is_open(self) -> bool {
        !matches!(self, Self::Won | Self::Lost)
    }
}

/// Typed work order lifecycle state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkOrderStatus {
    /// Initial draft.
    Draft,
    /// Scheduled for service delivery.
    Scheduled,
    /// Assigned to a technician.
    Assigned,
    /// Technician traveling to site.
    EnRoute,
    /// Technician checked in on site.
    OnSite,
    /// Actively being executed.
    InProgress,
    /// Temporarily paused.
    Paused,
    /// Blocked waiting for materials/parts.
    AwaitingParts,
    /// Waiting for customer approval.
    AwaitingApproval,
    /// Completed terminal state (mutable only via privileged reopen).
    Completed,
    /// Canceled terminal state.
    Canceled,
}

impl WorkOrderStatus {
    /// Parses a persisted work order status string.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "draft" => Some(Self::Draft),
            "scheduled" => Some(Self::Scheduled),
            "assigned" => Some(Self::Assigned),
            "en_route" => Some(Self::EnRoute),
            "on_site" => Some(Self::OnSite),
            "in_progress" => Some(Self::InProgress),
            "paused" => Some(Self::Paused),
            "awaiting_parts" => Some(Self::AwaitingParts),
            "awaiting_approval" => Some(Self::AwaitingApproval),
            "completed" => Some(Self::Completed),
            "canceled" => Some(Self::Canceled),
            _ => None,
        }
    }

    /// Canonical persisted status string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Scheduled => "scheduled",
            Self::Assigned => "assigned",
            Self::EnRoute => "en_route",
            Self::OnSite => "on_site",
            Self::InProgress => "in_progress",
            Self::Paused => "paused",
            Self::AwaitingParts => "awaiting_parts",
            Self::AwaitingApproval => "awaiting_approval",
            Self::Completed => "completed",
            Self::Canceled => "canceled",
        }
    }

    /// Whether the order is in a terminal state that locks checklist edits.
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Canceled)
    }

    /// Explicit allowed standard transitions (excluding privileged reopen).
    pub fn can_transition_to(self, next: Self) -> bool {
        use WorkOrderStatus::*;
        matches!(
            (self, next),
            (Draft, Scheduled)
                | (Draft, Canceled)
                | (Scheduled, Assigned)
                | (Scheduled, EnRoute)
                | (Scheduled, OnSite)
                | (Scheduled, InProgress)
                | (Scheduled, Canceled)
                | (Assigned, EnRoute)
                | (Assigned, OnSite)
                | (Assigned, InProgress)
                | (Assigned, Canceled)
                | (EnRoute, OnSite)
                | (EnRoute, InProgress)
                | (EnRoute, Canceled)
                | (OnSite, InProgress)
                | (OnSite, Paused)
                | (OnSite, AwaitingParts)
                | (OnSite, AwaitingApproval)
                | (OnSite, Completed)
                | (OnSite, Canceled)
                | (InProgress, Paused)
                | (InProgress, AwaitingParts)
                | (InProgress, AwaitingApproval)
                | (InProgress, Completed)
                | (InProgress, Canceled)
                | (Paused, InProgress)
                | (Paused, AwaitingParts)
                | (Paused, AwaitingApproval)
                | (Paused, Completed)
                | (Paused, Canceled)
                | (AwaitingParts, InProgress)
                | (AwaitingParts, Canceled)
                | (AwaitingApproval, InProgress)
                | (AwaitingApproval, Canceled)
        )
    }

    /// Privileged reopen transition from terminal states back to execution.
    pub fn can_reopen_to(self, next: Self) -> bool {
        self.is_terminal() && matches!(next, Self::InProgress | Self::Scheduled)
    }
}

/// Computes `quantity * unit_price_cents` with explicit domain bounds and
/// overflow checking. Never clamps negative values silently to zero.
pub fn checked_line_total(quantity: i32, unit_price_cents: i64) -> Result<i64, &'static str> {
    if quantity < 1 {
        return Err("Quantity must be at least 1.");
    }
    if unit_price_cents < 0 {
        return Err("Unit price cannot be negative.");
    }
    i64::from(quantity)
        .checked_mul(unit_price_cents)
        .ok_or("Quote line total exceeds supported monetary range.")
}

/// Computed quote totals from all line items plus header-level discount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuoteTotals {
    /// Sum of net line totals before header discount.
    pub subtotal_cents: i64,
    /// Header-level discount applied.
    pub discount_cents: i64,
    /// Final total payable (`subtotal_cents - discount_cents`).
    pub total_cents: i64,
    /// Total internal cost across all lines (`quantity * unit_cost_cents`).
    pub cost_total_cents: i64,
}

/// Line item input for checked quote total aggregation.
#[derive(Debug, Clone, Copy)]
pub struct PricedLine {
    /// Quantity (>= 1).
    pub quantity: i32,
    /// Unit selling price in cents (>= 0).
    pub unit_price_cents: i64,
    /// Unit internal cost in cents (>= 0).
    pub unit_cost_cents: i64,
    /// Line-level discount in cents (>= 0, <= quantity * unit_price_cents).
    pub discount_cents: i64,
}

/// Aggregates multi-item quote subtotal, cost, and final total using checked
/// integer arithmetic. Rejects negative prices/costs/discounts, discounts
/// exceeding line or quote subtotals, and arithmetic overflow.
pub fn compute_quote_totals(lines: &[PricedLine], header_discount_cents: i64) -> Result<QuoteTotals, &'static str> {
    if header_discount_cents < 0 {
        return Err("Discount cannot be negative.");
    }

    let mut subtotal_cents = 0_i64;
    let mut cost_total_cents = 0_i64;

    for line in lines {
        let gross = checked_line_total(line.quantity, line.unit_price_cents)?;
        if line.discount_cents < 0 {
            return Err("Item discount cannot be negative.");
        }
        if line.discount_cents > gross {
            return Err("Item discount cannot exceed the line subtotal.");
        }
        let line_net = gross - line.discount_cents;

        if line.unit_cost_cents < 0 {
            return Err("Unit cost cannot be negative.");
        }
        let line_cost = i64::from(line.quantity)
            .checked_mul(line.unit_cost_cents)
            .ok_or("Item cost exceeds supported monetary range.")?;

        subtotal_cents = subtotal_cents
            .checked_add(line_net)
            .ok_or("Quote subtotal exceeds supported monetary range.")?;
        cost_total_cents = cost_total_cents
            .checked_add(line_cost)
            .ok_or("Quote cost exceeds supported monetary range.")?;
    }

    if header_discount_cents > subtotal_cents {
        return Err("Quote discount cannot exceed subtotal.");
    }

    Ok(QuoteTotals {
        subtotal_cents,
        discount_cents: header_discount_cents,
        total_cents: subtotal_cents - header_discount_cents,
        cost_total_cents,
    })
}

/// Margin percentage in basis points (e.g. `3500` = `35.00%`), or `None` when
/// total price is zero.
pub fn margin_basis_points(price_cents: i64, cost_cents: i64) -> Option<i64> {
    if price_cents <= 0 {
        return None;
    }
    let profit = price_cents.checked_sub(cost_cents)?;
    profit.checked_mul(10_000)?.checked_div(price_cents)
}

/// Formats integer minor units as Brazilian currency (`R$ 1.250,00`) or
/// generic ISO currency without floating-point rounding drift.
pub fn format_brl_cents(cents: i64, currency: &str) -> String {
    let negative = cents < 0;
    let abs = cents.unsigned_abs();
    let whole = abs / 100;
    let frac = abs % 100;
    let whole_str = whole.to_string();
    let mut grouped = String::with_capacity(whole_str.len() + whole_str.len() / 3);
    for (idx, ch) in whole_str.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    let grouped: String = grouped.chars().rev().collect();
    let prefix = if currency.eq_ignore_ascii_case("BRL") {
        "R$"
    } else {
        currency
    };
    if negative {
        format!("-{prefix} {grouped},{frac:02}")
    } else {
        format!("{prefix} {grouped},{frac:02}")
    }
}

/// Validates a Brazilian CPF (11 digits) or CNPJ (14 digits) with check digits.
/// Returns `Ok(None)` when empty/whitespace; returns `Ok(Some(formatted))` when
/// valid, or `Err(message)` when malformed or failing check digits.
pub fn validate_br_document(raw: Option<&str>, kind: &str) -> Result<Option<String>, &'static str> {
    let Some(value) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };

    let digits: Vec<u8> = value.bytes().filter(u8::is_ascii_digit).map(|b| b - b'0').collect();

    if digits.len() == 11 {
        if kind == "company" {
            return Err("Pessoa Jurídica (PJ) exige CNPJ com 14 dígitos.");
        }
        if !is_valid_cpf(&digits) {
            return Err("CPF inválido (dígitos verificadores não conferem).");
        }
        let s: String = digits.iter().map(|d| (b'0' + *d) as char).collect();
        return Ok(Some(format!("{}.{}.{}-{}", &s[0..3], &s[3..6], &s[6..9], &s[9..11])));
    }

    if digits.len() == 14 {
        if kind == "individual" {
            return Err("Pessoa Física (PF) exige CPF com 11 dígitos.");
        }
        if !is_valid_cnpj(&digits) {
            return Err("CNPJ inválido (dígitos verificadores não conferem).");
        }
        let s: String = digits.iter().map(|d| (b'0' + *d) as char).collect();
        return Ok(Some(format!(
            "{}.{}.{}/{}-{}",
            &s[0..2],
            &s[2..5],
            &s[5..8],
            &s[8..12],
            &s[12..14]
        )));
    }

    Err("Documento inválido: informe um CPF (11 dígitos) ou CNPJ (14 dígitos).")
}

fn is_valid_cpf(d: &[u8]) -> bool {
    if d.len() != 11 || d.iter().all(|&x| x == d[0]) {
        return false;
    }
    let sum1: usize = d[0..9].iter().enumerate().map(|(i, &v)| (v as usize) * (10 - i)).sum();
    let check1 = match (sum1 * 10) % 11 {
        10 => 0,
        r => r as u8,
    };
    if check1 != d[9] {
        return false;
    }
    let sum2: usize = d[0..10].iter().enumerate().map(|(i, &v)| (v as usize) * (11 - i)).sum();
    let check2 = match (sum2 * 10) % 11 {
        10 => 0,
        r => r as u8,
    };
    check2 == d[10]
}

fn is_valid_cnpj(d: &[u8]) -> bool {
    if d.len() != 14 || d.iter().all(|&x| x == d[0]) {
        return false;
    }
    const W1: [usize; 12] = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    const W2: [usize; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];

    let sum1: usize = d[0..12].iter().zip(W1).map(|(&v, w)| (v as usize) * w).sum();
    let rem1 = sum1 % 11;
    let check1 = if rem1 < 2 { 0 } else { (11 - rem1) as u8 };
    if check1 != d[12] {
        return false;
    }

    let sum2: usize = d[0..13].iter().zip(W2).map(|(&v, w)| (v as usize) * w).sum();
    let rem2 = sum2 % 11;
    let check2 = if rem2 < 2 { 0 } else { (11 - rem2) as u8 };
    check2 == d[13]
}

/// Escapes a CSV cell and neutralizes Spreadsheet Formula Injection (`=`, `+`,
/// `-`, `@`, tab, carriage return) so exported CRM CSVs are safe to open in Excel/Calc.
pub fn csv_safe_cell(raw: &str) -> String {
    let trimmed_start = raw.trim_start_matches(' ');
    let neutralized = if matches!(
        trimmed_start.as_bytes().first(),
        Some(b'=' | b'+' | b'-' | b'@' | b'\t' | b'\r')
    ) {
        format!("'{raw}")
    } else {
        raw.to_string()
    };

    if neutralized.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", neutralized.replace('"', "\"\""))
    } else {
        neutralized
    }
}

/// Typed operational priority for field work orders (SPEC-008 / R3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkOrderPriority {
    /// Low priority / routine maintenance.
    Low,
    /// Standard operational priority.
    Normal,
    /// High priority / SLA window.
    High,
    /// Urgent dispatch.
    Urgent,
}

impl WorkOrderPriority {
    /// Parses a persisted or submitted priority slug.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "low" => Some(Self::Low),
            "normal" => Some(Self::Normal),
            "high" => Some(Self::High),
            "urgent" => Some(Self::Urgent),
            _ => None,
        }
    }

    /// Canonical persisted slug.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Normal => "normal",
            Self::High => "high",
            Self::Urgent => "urgent",
        }
    }
}

/// One checklist definition entry stored inside a `ServiceTemplate`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TemplateChecklistItem {
    /// Human-readable checklist instruction.
    pub label: String,
    /// Whether this item blocks work-order completion until checked.
    pub required: bool,
}

/// Parses and validates a JSON checklist array for a `ServiceTemplate`.
/// Rejects empty checklists, blank labels, or excessively large lists (> 50 items).
pub fn parse_template_checklist(raw_json: &str) -> Result<Vec<TemplateChecklistItem>, &'static str> {
    let parsed: Vec<TemplateChecklistItem> =
        serde_json::from_str(raw_json).map_err(|_| "Checklist JSON is invalid.")?;
    normalize_template_checklist(parsed)
}

/// Parses newline-separated checklist lines (prefix `!` or default required, prefix `?` optional).
pub fn parse_template_checklist_lines(raw_lines: &str) -> Result<Vec<TemplateChecklistItem>, &'static str> {
    let items: Vec<TemplateChecklistItem> = raw_lines
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            if let Some(rest) = line.strip_prefix('?') {
                TemplateChecklistItem {
                    label: rest.trim().to_string(),
                    required: false,
                }
            } else {
                TemplateChecklistItem {
                    label: line.strip_prefix('!').unwrap_or(line).trim().to_string(),
                    required: true,
                }
            }
        })
        .collect();
    normalize_template_checklist(items)
}

fn normalize_template_checklist(items: Vec<TemplateChecklistItem>) -> Result<Vec<TemplateChecklistItem>, &'static str> {
    if items.is_empty() {
        return Err("Service template must include at least one checklist item.");
    }
    if items.len() > 50 {
        return Err("Service template cannot exceed 50 checklist items.");
    }
    let mut cleaned = Vec::with_capacity(items.len());
    for item in items {
        let label = item.label.trim().to_string();
        if label.is_empty() || label.len() > 240 {
            return Err("Each checklist item label must be between 1 and 240 characters.");
        }
        cleaned.push(TemplateChecklistItem {
            label,
            required: item.required,
        });
    }
    Ok(cleaned)
}

/// Validates an IANA timezone identifier using Jiff's bundled timezone database.
pub fn validate_iana_timezone(tz: &str) -> Result<(), &'static str> {
    let trimmed = tz.trim();
    if trimmed.is_empty() {
        return Err("Timezone cannot be empty.");
    }
    // Validate against Jiff's bundled IANA TZ database.
    laravel::now()
        .in_tz(trimmed)
        .map(|_| ())
        .map_err(|_| "Invalid IANA timezone identifier.")
}

/// Parses either a UTC/offset ISO-8601 timestamp (e.g. `2026-12-10T09:00:00Z`)
/// or a local HTML `datetime-local` string (e.g. `2026-12-10T09:00`) interpreted
/// in the validated `tz` IANA timezone, returning a UTC `Timestamp`.
pub fn parse_schedule_timestamp(raw: &str, tz: &str) -> Result<Timestamp, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Scheduled timestamp is required.");
    }
    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        return Ok(ts);
    }
    if let Ok(civil_dt) = trimmed.parse::<civil::DateTime>() {
        return civil_dt
            .in_tz(tz)
            .map(|zoned| zoned.timestamp())
            .map_err(|_| "Could not interpret local datetime in the given timezone.");
    }
    Err("Invalid datetime format; use ISO-8601 UTC (YYYY-MM-DDTHH:MM:SSZ) or local YYYY-MM-DDTHH:MM.")
}

/// Returns `true` when two half-open scheduling windows `[start_a, end_a)` and
/// `[start_b, end_b)` overlap. Adjacent slots (`end_a == start_b`) do NOT conflict.
pub fn intervals_overlap(start_a: Timestamp, end_a: Timestamp, start_b: Timestamp, end_b: Timestamp) -> bool {
    start_a < end_b && end_a > start_b
}

/// Maximum size for a single work-order evidence upload (5 MiB).
pub const MAX_EVIDENCE_BYTES: usize = 5 * 1024 * 1024;

/// Validates filename safety, MIME allowlist, and byte size for private
/// work-order evidences (`SEC-008-01`). Returns canonical MIME string.
pub fn validate_evidence_upload(
    filename: &str,
    mime_type: &str,
    size_bytes: usize,
) -> Result<&'static str, &'static str> {
    let name = filename.trim();
    if name.is_empty() || name.len() > 200 {
        return Err("Evidence filename must be between 1 and 200 characters.");
    }
    if name.contains('/') || name.contains('\\') || name.contains("..") || name.contains('\0') {
        return Err("Invalid evidence filename.");
    }
    if size_bytes == 0 {
        return Err("Evidence file cannot be empty.");
    }
    if size_bytes > MAX_EVIDENCE_BYTES {
        return Err("Evidence file exceeds the 5 MiB limit.");
    }
    match mime_type.trim().to_ascii_lowercase().as_str() {
        "image/jpeg" | "image/jpg" => Ok("image/jpeg"),
        "image/png" => Ok("image/png"),
        "image/webp" => Ok("image/webp"),
        "application/pdf" => Ok("application/pdf"),
        _ => Err("Unsupported evidence MIME type; allowed: JPEG, PNG, WEBP, PDF."),
    }
}

/// Typed lifecycle status for customer equipment/assets (SPEC-010 / R4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetStatus {
    /// Operational in the field.
    Active,
    /// Under repair or preventive maintenance.
    Maintenance,
    /// Decommissioned / retired.
    Retired,
}

impl AssetStatus {
    /// Parses a persisted or submitted asset status slug.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "active" => Some(Self::Active),
            "maintenance" => Some(Self::Maintenance),
            "retired" => Some(Self::Retired),
            _ => None,
        }
    }

    /// Canonical persisted slug.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Maintenance => "maintenance",
            Self::Retired => "retired",
        }
    }
}

/// Typed lifecycle status for recurring service contracts (SPEC-006 / R4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContractStatus {
    /// Draft contract awaiting activation.
    Draft,
    /// Active recurring contract contributing to MRR.
    Active,
    /// Temporarily suspended.
    Paused,
    /// Term ended.
    Expired,
    /// Canceled.
    Canceled,
}

impl ContractStatus {
    /// Parses a persisted or submitted contract status slug.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "draft" => Some(Self::Draft),
            "active" => Some(Self::Active),
            "paused" => Some(Self::Paused),
            "expired" => Some(Self::Expired),
            "canceled" => Some(Self::Canceled),
            _ => None,
        }
    }

    /// Canonical persisted slug.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Expired => "expired",
            Self::Canceled => "canceled",
        }
    }

    /// Allowed contract lifecycle transitions.
    pub fn can_transition_to(self, next: Self) -> bool {
        use ContractStatus::*;
        matches!(
            (self, next),
            (Draft, Active)
                | (Draft, Canceled)
                | (Active, Paused)
                | (Active, Expired)
                | (Active, Canceled)
                | (Paused, Active)
                | (Paused, Canceled)
        )
    }
}

/// Typed lifecycle status for service desk support tickets (SPEC-007 / R4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketStatus {
    /// Newly opened incident.
    Open,
    /// Triaged and categorized.
    Triaged,
    /// Actively worked on (or escalated to a field work order).
    InProgress,
    /// Waiting on customer feedback or site access.
    WaitingCustomer,
    /// Incident resolved pending closure.
    Resolved,
    /// Formally closed.
    Closed,
    /// Canceled.
    Canceled,
}

impl TicketStatus {
    /// Parses a persisted or submitted ticket status slug.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "open" => Some(Self::Open),
            "triaged" => Some(Self::Triaged),
            "in_progress" => Some(Self::InProgress),
            "waiting_customer" => Some(Self::WaitingCustomer),
            "resolved" => Some(Self::Resolved),
            "closed" => Some(Self::Closed),
            "canceled" => Some(Self::Canceled),
            _ => None,
        }
    }

    /// Canonical persisted slug.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Triaged => "triaged",
            Self::InProgress => "in_progress",
            Self::WaitingCustomer => "waiting_customer",
            Self::Resolved => "resolved",
            Self::Closed => "closed",
            Self::Canceled => "canceled",
        }
    }

    /// Whether the ticket is closed/canceled (cannot escalate).
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Closed | Self::Canceled)
    }

    /// Allowed ticket workflow transitions.
    pub fn can_transition_to(self, next: Self) -> bool {
        use TicketStatus::*;
        matches!(
            (self, next),
            (Open, Triaged)
                | (Open, InProgress)
                | (Open, WaitingCustomer)
                | (Open, Resolved)
                | (Open, Canceled)
                | (Triaged, InProgress)
                | (Triaged, WaitingCustomer)
                | (Triaged, Resolved)
                | (Triaged, Canceled)
                | (InProgress, WaitingCustomer)
                | (InProgress, Resolved)
                | (InProgress, Canceled)
                | (WaitingCustomer, InProgress)
                | (WaitingCustomer, Resolved)
                | (WaitingCustomer, Canceled)
                | (Resolved, Closed)
                | (Resolved, InProgress)
        )
    }
}

/// Default `(sla_response_hours, sla_resolution_hours)` by ticket priority
/// when no active service contract overrides the SLA.
pub fn sla_hours_for_priority(priority: WorkOrderPriority) -> (i32, i32) {
    match priority {
        WorkOrderPriority::Urgent => (2, 8),
        WorkOrderPriority::High => (4, 16),
        WorkOrderPriority::Normal => (8, 48),
        WorkOrderPriority::Low => (24, 72),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_line_total_rejects_negative_and_overflow() {
        assert_eq!(checked_line_total(16, 15_000), Ok(240_000));
        assert!(checked_line_total(0, 15_000).is_err());
        assert!(checked_line_total(-1, 15_000).is_err());
        assert!(checked_line_total(1, -100).is_err());
        assert!(checked_line_total(1_000_000, i64::MAX / 10).is_err());
    }

    #[test]
    fn multi_item_totals_and_margin_work_without_floats() {
        let lines = [
            PricedLine {
                quantity: 4,
                unit_price_cents: 25_000,
                unit_cost_cents: 15_000,
                discount_cents: 5_000,
            },
            PricedLine {
                quantity: 1,
                unit_price_cents: 50_000,
                unit_cost_cents: 20_000,
                discount_cents: 0,
            },
        ];
        let totals = compute_quote_totals(&lines, 10_000).expect("valid totals");
        assert_eq!(totals.subtotal_cents, 145_000);
        assert_eq!(totals.total_cents, 135_000);
        assert_eq!(totals.cost_total_cents, 80_000);
        assert_eq!(margin_basis_points(135_000, 80_000), Some(4074));

        // Discount exceeding subtotal must fail.
        assert!(compute_quote_totals(&lines, 200_000).is_err());
    }

    #[test]
    fn validates_cpf_and_cnpj_check_digits() {
        // Valid CPF and CNPJ (algorithmically valid synthetic numbers)
        assert_eq!(
            validate_br_document(Some("52998224725"), "individual"),
            Ok(Some("529.982.247-25".to_string()))
        );
        assert_eq!(
            validate_br_document(Some("11222333000181"), "company"),
            Ok(Some("11.222.333/0001-81".to_string()))
        );
        // Invalid check digits & repeated digits rejected
        assert!(validate_br_document(Some("52998224726"), "individual").is_err());
        assert!(validate_br_document(Some("11111111111"), "individual").is_err());
        assert!(validate_br_document(Some("11222333000180"), "company").is_err());
        assert!(validate_br_document(Some("00000000000000"), "company").is_err());
        // Empty is allowed
        assert_eq!(validate_br_document(Some("   "), "company"), Ok(None));
    }

    #[test]
    fn csv_cell_neutralizes_formula_injection() {
        assert_eq!(csv_safe_cell("=CMD|' /C calc'!A0"), "'=CMD|' /C calc'!A0");
        assert_eq!(csv_safe_cell("+1+1"), "'+1+1");
        assert_eq!(csv_safe_cell("Condomínio, Bloco A"), "\"Condomínio, Bloco A\"");
    }

    #[test]
    fn scheduled_work_order_cannot_jump_directly_to_completed() {
        assert!(!WorkOrderStatus::Scheduled.can_transition_to(WorkOrderStatus::Completed));
        assert!(WorkOrderStatus::Scheduled.can_transition_to(WorkOrderStatus::EnRoute));
        assert!(WorkOrderStatus::InProgress.can_transition_to(WorkOrderStatus::Completed));
        assert!(WorkOrderStatus::Completed.can_reopen_to(WorkOrderStatus::InProgress));
    }

    #[test]
    fn scheduling_overlap_uses_half_open_intervals() {
        let t09: Timestamp = "2026-12-10T09:00:00Z".parse().unwrap();
        let t10: Timestamp = "2026-12-10T10:00:00Z".parse().unwrap();
        let t11: Timestamp = "2026-12-10T11:00:00Z".parse().unwrap();
        let t12: Timestamp = "2026-12-10T12:00:00Z".parse().unwrap();

        assert!(intervals_overlap(t09, t11, t10, t12));
        assert!(intervals_overlap(t10, t12, t09, t11));
        assert!(!intervals_overlap(t09, t11, t11, t12));
        assert!(!intervals_overlap(t11, t12, t09, t11));
    }

    #[test]
    fn validates_evidence_filename_mime_and_size() {
        assert_eq!(
            validate_evidence_upload("foto-1.png", "image/png", 1024),
            Ok("image/png")
        );
        assert!(validate_evidence_upload("../evil.png", "image/png", 1024).is_err());
        assert!(validate_evidence_upload("evil.html", "text/html", 1024).is_err());
        assert!(validate_evidence_upload("empty.jpg", "image/jpeg", 0).is_err());
        assert!(validate_evidence_upload("huge.pdf", "application/pdf", MAX_EVIDENCE_BYTES + 1).is_err());
    }
}
