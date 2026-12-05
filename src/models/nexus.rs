//! Nexus models (M1 + R0 + R2 + R3): contacts, locations, catalog, pipeline
//! opportunities, multi-item revisionable quotes, versioned service templates,
//! work orders, private work-order evidences, hardened portal magic links,
//! and isolated portal sessions.

use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Customer, Organization, User};

/// A contact person of a customer.
#[model]
pub struct CustomerContact {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Customer.
    pub customer_id: i64,
    /// Display name.
    pub name: String,
    /// E-mail address.
    pub email: Option<String>,
    /// Phone number.
    pub phone: Option<String>,
    /// Role at the customer (e.g. manager, technical).
    pub role: Option<String>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Customer.
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
}

/// A place where service is delivered for a customer.
#[model]
pub struct ServiceLocation {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Customer.
    pub customer_id: i64,
    /// Label (e.g. headquarters, branch 2).
    pub label: String,
    /// Street address.
    pub address: String,
    /// City.
    pub city: Option<String>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Customer.
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
}

/// Standardized product or service in the tenant's commercial catalog (SPEC-005 / R2).
#[model]
pub struct CatalogItem {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// product | service.
    #[default]
    pub kind: String,
    /// Optional SKU / internal code (unique per organization when set).
    pub sku: Option<String>,
    /// Display name.
    pub name: String,
    /// Optional commercial description.
    pub description: Option<String>,
    /// Unit of measure (`un`, `h`, `m`, `kit`).
    #[default]
    pub unit: String,
    /// Unit cost in integer minor units (>= 0).
    #[default]
    pub cost_cents: i64,
    /// Selling price in integer minor units (>= 0).
    #[default]
    pub price_cents: i64,
    /// ISO 4217 currency code (defaults to BRL).
    #[default]
    pub currency: String,
    /// Estimated execution duration in minutes (for services).
    pub estimated_minutes: Option<i32>,
    /// Whether inventory control tracks stock movements for this item.
    #[default]
    pub track_inventory: bool,
    /// Whether this item is active for new quotes.
    #[default]
    pub active: bool,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Organization.
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}

/// A commercial lead or opportunity progressing through the sales pipeline (R2).
#[model]
pub struct SalesOpportunity {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Linked customer (nullable until lead is converted into a customer).
    pub customer_id: Option<i64>,
    /// Commercial owner user id.
    pub owner_user_id: Option<i64>,
    /// Opportunity title.
    pub title: String,
    /// Prospective contact/company name when not yet a CRM customer.
    pub lead_name: Option<String>,
    /// Prospective email.
    pub lead_email: Option<String>,
    /// Prospective phone.
    pub lead_phone: Option<String>,
    /// Lead source (`whatsapp`, `indicacao`, `site`, `outbound`, `outro`).
    #[default]
    pub source: String,
    /// lead | qualified | proposal | negotiation | won | lost.
    #[default]
    pub stage: String,
    /// Estimated commercial value in minor units (>= 0).
    #[default]
    pub estimated_cents: i64,
    /// ISO 4217 currency code.
    #[default]
    pub currency: String,
    /// Expected close date (`YYYY-MM-DD`).
    pub expected_close_date: Option<String>,
    /// Required loss reason when stage = `lost`.
    pub lost_reason: Option<String>,
    /// Draft quote generated from this opportunity, when converted.
    pub converted_quote_id: Option<i64>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Organization.
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    /// Customer.
    #[belongs_to]
    pub customer: BelongsTo<Option<Customer>>,
}

/// A commercial proposal. Draft quotes are editable with multiple items;
/// sent/approved quotes are immutable and evolve via explicit revisions.
#[model]
pub struct Quote {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Customer.
    pub customer_id: i64,
    /// Commercial number per organization (e.g. `ORC-0001`).
    pub quote_number: Option<String>,
    /// Optional target service location.
    pub service_location_id: Option<i64>,
    /// Commercial owner user id.
    pub owner_user_id: Option<i64>,
    /// Revision counter (`1`, `2`, ...).
    #[default]
    pub revision: i32,
    /// Originating quote id when created via `revise`.
    pub parent_quote_id: Option<i64>,
    /// Title.
    pub title: String,
    /// draft | sent | viewed | approved | rejected | expired | canceled | converted.
    #[default]
    pub status: String,
    /// ISO 4217 currency code (defaults to BRL).
    #[default]
    pub currency: String,
    /// Subtotal across lines before header discount.
    #[default]
    pub subtotal_cents: i64,
    /// Header-level commercial discount in minor units.
    #[default]
    pub discount_cents: i64,
    /// Total internal cost across lines in minor units (never exposed to portal).
    #[default]
    pub cost_total_cents: i64,
    /// Final total in integer minor units.
    #[default]
    pub total_cents: i64,
    /// Optimistic concurrency version.
    #[default]
    pub version: i32,
    /// Work order generated by conversion, when converted.
    pub converted_work_order_id: Option<i64>,
    /// Timestamp when approved.
    pub approved_at: Option<Timestamp>,
    /// Internal staff user who approved, if internal approval.
    pub approved_by_user_id: Option<i64>,
    /// Approval channel (`internal` | `portal`).
    pub approval_channel: Option<String>,
    /// Validity date (`YYYY-MM-DD`).
    pub valid_until: Option<String>,
    /// Payment terms.
    pub payment_terms: Option<String>,
    /// Execution deadline.
    pub execution_deadline: Option<String>,
    /// Commercial notes.
    pub notes: Option<String>,
    /// Terms and warranty conditions.
    pub terms: Option<String>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Customer.
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
}

/// One priced line of a quote.
#[model]
pub struct QuoteItem {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Quote.
    pub quote_id: i64,
    /// Optional source catalog item.
    pub catalog_item_id: Option<i64>,
    /// product | service.
    #[default]
    pub kind: String,
    /// Description.
    pub description: String,
    /// Unit of measure (`un`, `h`, `m`).
    #[default]
    pub unit: String,
    /// Quantity (>= 1).
    #[default]
    pub quantity: i32,
    /// Unit internal cost in minor units (>= 0).
    #[default]
    pub unit_cost_cents: i64,
    /// Unit price in integer minor units (>= 0).
    #[default]
    pub unit_price_cents: i64,
    /// Line-level discount in minor units (>= 0).
    #[default]
    pub discount_cents: i64,
    /// Display ordering within the quote.
    #[default]
    pub sort_order: i32,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Quote.
    #[belongs_to]
    pub quote: BelongsTo<Quote>,
}

/// A versioned operational service template with a checklist snapshot (SPEC-008 / R3).
#[model]
pub struct ServiceTemplate {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Stable code within the organization (e.g. `CFTV-INST`).
    pub code: String,
    /// Human-readable service template name.
    pub name: String,
    /// Monotonic version per `(organization_id, code)` (`1`, `2`, ...).
    #[default]
    pub version: i32,
    /// Estimated execution duration in minutes (>= 5).
    #[default]
    pub estimated_minutes: i32,
    /// JSON array of `{"label": string, "required": bool}` checklist items.
    pub checklist_json: String,
    /// Whether this version is active for creating new work orders.
    #[default]
    pub active: bool,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Organization.
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}

/// A unit of field work with an explicit state machine, optimistic version,
/// UTC+IANA scheduling fields, priority, and checklist gating.
#[model]
pub struct WorkOrder {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Customer.
    pub customer_id: i64,
    /// Service location.
    pub service_location_id: Option<i64>,
    /// Originating quote, when converted from one (unique when present).
    pub quote_id: Option<i64>,
    /// Sequential work-order number per organization (e.g. `OS-0001`).
    pub order_number: Option<String>,
    /// Operational priority (`low` | `normal` | `high` | `urgent`).
    #[default]
    pub priority: String,
    /// Optional source service template version used to seed the checklist.
    pub service_template_id: Option<i64>,
    /// Optional linked customer equipment/asset (`SPEC-010`).
    pub asset_id: Option<i64>,
    /// Optional linked recurring contract (`SPEC-006`).
    pub contract_id: Option<i64>,
    /// Optional originating preventive maintenance plan (`SPEC-011`).
    pub preventive_plan_id: Option<i64>,
    /// Idempotency cycle key (`YYYY-MM-DD`) for preventive maintenance generation.
    pub preventive_period_key: Option<String>,
    /// Title.
    pub title: String,
    /// draft | scheduled | assigned | en_route | on_site | in_progress | paused | awaiting_parts | awaiting_approval | completed | canceled.
    #[default]
    pub status: String,
    /// Optimistic concurrency version.
    #[default]
    pub version: i32,
    /// Legacy scheduled date label (YYYY-MM-DD), preserved for compatibility.
    pub scheduled_for: Option<String>,
    /// Scheduled start timestamp in UTC.
    pub scheduled_start_at: Option<Timestamp>,
    /// Scheduled end timestamp in UTC.
    pub scheduled_end_at: Option<Timestamp>,
    /// IANA timezone identifier (e.g. `America/Sao_Paulo`).
    #[default]
    pub timezone: String,
    /// Audited reason recorded when a scheduling conflict was explicitly overridden.
    pub conflict_override_reason: Option<String>,
    /// Assigned technician (user id).
    pub assigned_user_id: Option<i64>,
    /// Technical report written during execution or at completion.
    pub report: Option<String>,
    /// Timestamp when execution first entered `in_progress`.
    pub started_at: Option<Timestamp>,
    /// Timestamp when the order reached `completed`.
    pub completed_at: Option<Timestamp>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Customer.
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    /// Assigned user.
    #[belongs_to]
    pub assigned_user: BelongsTo<Option<User>>,
}

/// Private operational evidence (photo, document, or signature) attached to a work order.
#[model]
pub struct WorkOrderEvidence {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Parent work order.
    pub work_order_id: i64,
    /// Staff member who uploaded the evidence.
    pub uploaded_by_user_id: Option<i64>,
    /// photo | document | signature.
    #[default]
    pub kind: String,
    /// Optional caption describing the evidence.
    pub caption: Option<String>,
    /// Original sanitized filename.
    pub filename: String,
    /// Validated MIME type (`image/jpeg`, `image/png`, `image/webp`, `application/pdf`).
    pub mime_type: String,
    /// File size in bytes.
    #[default]
    pub size_bytes: i64,
    /// Server-generated key on the private `laravel::storage` disk.
    #[serde(skip)]
    pub storage_key: String,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Parent work order.
    #[belongs_to]
    pub work_order: BelongsTo<WorkOrder>,
}

/// A checklist line that gates work-order completion when required.
#[model]
pub struct WorkOrderChecklistItem {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Work order.
    pub work_order_id: i64,
    /// Label.
    pub label: String,
    /// Required items block completion.
    #[default]
    pub required: bool,
    /// Done.
    #[default]
    pub done: bool,
    /// Optimistic concurrency version.
    #[default]
    pub version: i32,
    /// Last applied idempotent client operation id.
    pub last_operation_id: Option<String>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Work order.
    #[belongs_to]
    pub work_order: BelongsTo<WorkOrder>,
}

/// Short-lived, single-use, CSPRNG magic-link token for customer portal login.
/// Only its SHA-256 digest is persisted; tokens without `expires_at` (legacy)
/// are unconditionally rejected.
#[model]
pub struct PortalToken {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Customer.
    pub customer_id: i64,
    /// SHA-256 hash of the plain token.
    #[serde(skip)]
    pub token_hash: String,
    /// Expiration timestamp (required; legacy NULL rows are invalid).
    pub expires_at: Option<Timestamp>,
    /// Timestamp when this magic link was redeemed (single-use).
    pub used_at: Option<Timestamp>,
    /// Timestamp when this token was explicitly revoked.
    pub revoked_at: Option<Timestamp>,
    /// Permitted portal scope (e.g. `portal.read_decide`).
    #[default]
    pub scope: String,
    /// Staff user who issued this token.
    pub created_by_user_id: Option<i64>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Customer.
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    /// Organization.
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}

/// Authenticated external customer portal session stored server-side and
/// bound to an encrypted `HttpOnly` cookie, completely isolated from staff sessions.
#[model]
pub struct PortalSession {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this session belongs to.
    pub organization_id: i64,
    /// Customer this session is restricted to.
    pub customer_id: i64,
    /// SHA-256 hash of the session cookie value.
    #[serde(skip)]
    pub token_hash: String,
    /// Permitted scope for this portal session.
    #[default]
    pub scope: String,
    /// Hard expiration timestamp.
    pub expires_at: Timestamp,
    /// Timestamp when logged out or revoked.
    pub revoked_at: Option<Timestamp>,
    /// Last observed activity timestamp.
    pub last_seen_at: Option<Timestamp>,
    /// When the session was created.
    pub created_at: Timestamp,
    /// When the session was last updated.
    pub updated_at: Timestamp,

    /// Customer.
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    /// Organization.
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}

/// Customer equipment/asset installed at a service location with a unique
/// authorized QR code (SPEC-010 / R4).
#[model]
pub struct CustomerAsset {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Customer who owns or operates the equipment.
    pub customer_id: i64,
    /// Optional service location where the asset is installed.
    pub service_location_id: Option<i64>,
    /// Sequential tenant asset tag (`ATV-0001`).
    pub asset_tag: String,
    /// Unique CSPRNG code embedded in the QR label (never leaks data publicly).
    pub qr_code: String,
    /// cctv_camera | nvr_dvr | access_control | network_switch | ups_power | alarm_panel | other.
    #[default]
    pub category: String,
    /// Equipment display name.
    pub name: String,
    /// Manufacturer / brand.
    pub manufacturer: Option<String>,
    /// Model designation.
    pub model: Option<String>,
    /// Hardware serial number.
    pub serial_number: Option<String>,
    /// Installation date (`YYYY-MM-DD`).
    pub installed_at: Option<String>,
    /// Warranty expiration date (`YYYY-MM-DD`).
    pub warranty_until: Option<String>,
    /// active | maintenance | retired.
    #[default]
    pub status: String,
    /// Technical notes.
    pub notes: Option<String>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Customer.
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    /// Organization.
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}

/// Recurring maintenance/support contract with SLA targets and integer-cent MRR (SPEC-006 / R4).
#[model]
pub struct ServiceContract {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Customer.
    pub customer_id: i64,
    /// Sequential contract number per organization (`CTR-0001`).
    pub contract_number: String,
    /// Contract title.
    pub title: String,
    /// draft | active | paused | expired | canceled.
    #[default]
    pub status: String,
    /// monthly | quarterly | semiannual | annual.
    #[default]
    pub billing_cycle: String,
    /// Recurring monthly value in integer minor units (>= 0).
    #[default]
    pub monthly_value_cents: i64,
    /// ISO 4217 currency code (defaults to BRL).
    #[default]
    pub currency: String,
    /// First-response SLA target in hours (>= 1).
    #[default]
    pub sla_response_hours: i32,
    /// Resolution SLA target in hours (>= sla_response_hours).
    #[default]
    pub sla_resolution_hours: i32,
    /// Included preventive/support visits per month (>= 0).
    #[default]
    pub included_visits_per_month: i32,
    /// Contract start date (`YYYY-MM-DD`).
    pub starts_on: String,
    /// Optional contract end date (`YYYY-MM-DD`).
    pub ends_on: Option<String>,
    /// Whether the contract auto-renews.
    #[default]
    pub auto_renew: bool,
    /// Commercial/operational notes.
    pub notes: Option<String>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Customer.
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    /// Organization.
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}

/// Service desk support ticket with automatic SLA tracking and atomic escalation to a work order (SPEC-007 / R4).
#[model]
pub struct ServiceTicket {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Customer.
    pub customer_id: i64,
    /// Optional service location.
    pub service_location_id: Option<i64>,
    /// Optional linked equipment/asset.
    pub asset_id: Option<i64>,
    /// Optional linked service contract (drives SLA targets).
    pub contract_id: Option<i64>,
    /// Staff member who opened the ticket.
    pub opened_by_user_id: Option<i64>,
    /// Staff member assigned to triage/handle the ticket.
    pub assigned_user_id: Option<i64>,
    /// Work order generated by atomic escalation, when escalated.
    pub work_order_id: Option<i64>,
    /// Sequential ticket number per organization (`CHM-0001`).
    pub ticket_number: String,
    /// Incident summary.
    pub title: String,
    /// Detailed description.
    pub description: Option<String>,
    /// low | normal | high | urgent.
    #[default]
    pub priority: String,
    /// open | triaged | in_progress | waiting_customer | resolved | closed | canceled.
    #[default]
    pub status: String,
    /// UTC deadline for first response.
    pub sla_response_due_at: Option<Timestamp>,
    /// UTC deadline for resolution.
    pub sla_resolution_due_at: Option<Timestamp>,
    /// Timestamp of first staff response/progression.
    pub first_responded_at: Option<Timestamp>,
    /// Timestamp when resolved.
    pub resolved_at: Option<Timestamp>,
    /// Optimistic concurrency version.
    #[default]
    pub version: i32,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Customer.
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    /// Organization.
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}

/// Recurring preventive maintenance plan that idempotently spawns work orders (SPEC-011 / R4).
#[model]
pub struct PreventivePlan {
    /// Unique identifier.
    pub id: i64,
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Customer.
    pub customer_id: i64,
    /// Optional service location.
    pub service_location_id: Option<i64>,
    /// Optional linked equipment/asset.
    pub asset_id: Option<i64>,
    /// Optional linked recurring contract.
    pub contract_id: Option<i64>,
    /// Optional versioned service template whose checklist is copied into generated OS.
    pub service_template_id: Option<i64>,
    /// Optional default technician assigned to generated OS.
    pub assigned_user_id: Option<i64>,
    /// Plan display title.
    pub title: String,
    /// Recurrence cadence in days (>= 7).
    #[default]
    pub frequency_days: i32,
    /// Next scheduled preventive generation date (`YYYY-MM-DD`).
    pub next_run_on: String,
    /// Date of last generated preventive cycle (`YYYY-MM-DD`).
    pub last_generated_on: Option<String>,
    /// Most recently generated work order id.
    pub last_work_order_id: Option<i64>,
    /// Whether this preventive plan is active.
    #[default]
    pub active: bool,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    /// Customer.
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    /// Organization.
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}
