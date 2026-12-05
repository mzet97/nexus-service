//! Typed domain RBAC (SPEC-032, FIND-003).
//!
//! Replaces ad-hoc string permission checks with typed `Role` and
//! `Permission` enums so CRM permissions never silently grant field,
//! portal, finance, or administration privileges.

use std::fmt;

/// Typed organization role within a tenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// Organization owner with full tenant control.
    Owner,
    /// Organization administrator.
    Admin,
    /// Operations manager (work orders, scheduling, technicians, reports).
    OperationsManager,
    /// Sales representative (CRM, quotes, commercial pipeline).
    SalesRep,
    /// Dispatcher (scheduling and technician assignment).
    Dispatcher,
    /// Field technician (sees and executes only assigned work orders).
    Technician,
    /// Finance manager (billing, receivables/payables, reconciliation).
    FinanceManager,
    /// Inventory manager (stock and procurement).
    InventoryManager,
    /// Support agent (service desk and customer assistance).
    SupportAgent,
    /// Legacy SaaS Kit billing role (kept for backward compatibility).
    Billing,
    /// Legacy SaaS Kit member role (kept for backward compatibility).
    Member,
    /// Read-only tenant viewer.
    Viewer,
}

impl Role {
    /// Parses a persisted role string; unknown values fail closed (`None`).
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "owner" => Some(Self::Owner),
            "admin" => Some(Self::Admin),
            "operations_manager" => Some(Self::OperationsManager),
            "sales_rep" | "sales" => Some(Self::SalesRep),
            "dispatcher" => Some(Self::Dispatcher),
            "technician" => Some(Self::Technician),
            "finance_manager" => Some(Self::FinanceManager),
            "inventory_manager" => Some(Self::InventoryManager),
            "support_agent" => Some(Self::SupportAgent),
            "billing" => Some(Self::Billing),
            "member" => Some(Self::Member),
            "viewer" => Some(Self::Viewer),
            _ => None,
        }
    }

    /// Canonical persisted role slug.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Admin => "admin",
            Self::OperationsManager => "operations_manager",
            Self::SalesRep => "sales_rep",
            Self::Dispatcher => "dispatcher",
            Self::Technician => "technician",
            Self::FinanceManager => "finance_manager",
            Self::InventoryManager => "inventory_manager",
            Self::SupportAgent => "support_agent",
            Self::Billing => "billing",
            Self::Member => "member",
            Self::Viewer => "viewer",
        }
    }

    /// Returns whether this role grants the given typed permission.
    pub fn grants(self, permission: Permission) -> bool {
        use Permission::*;
        match self {
            Self::Owner | Self::Admin => true,
            Self::OperationsManager => matches!(
                permission,
                OrganizationRead
                    | CrmCustomersRead
                    | SalesQuotesRead
                    | SalesQuotesConvert
                    | SchedulingRead
                    | SchedulingAssign
                    | SchedulingReschedule
                    | FieldOrdersReadAll
                    | FieldOrdersReadAssigned
                    | FieldOrdersCreate
                    | FieldOrdersAssign
                    | FieldOrdersExecute
                    | FieldOrdersComplete
                    | FieldOrdersReopen
                    | AssetsRead
                    | AssetsManage
                    | ContractsRead
                    | ServiceDeskRead
                    | ServiceDeskManage
                    | PreventiveManage
                    | FilesRead
                    | FilesWrite
                    | ReportsExport
            ),
            Self::SalesRep => matches!(
                permission,
                OrganizationRead
                    | CrmCustomersRead
                    | CrmCustomersCreate
                    | CrmCustomersUpdate
                    | SalesQuotesRead
                    | SalesQuotesCreate
                    | SalesQuotesEdit
                    | SalesQuotesSend
                    | SalesQuotesApprove
                    | SalesQuotesConvert
                    | AssetsRead
                    | ContractsRead
                    | ContractsManage
                    | ServiceDeskRead
                    | PortalAccessManage
                    | FilesRead
                    | FilesWrite
            ),
            Self::Dispatcher => matches!(
                permission,
                OrganizationRead
                    | CrmCustomersRead
                    | SchedulingRead
                    | SchedulingAssign
                    | SchedulingReschedule
                    | FieldOrdersReadAll
                    | FieldOrdersReadAssigned
                    | FieldOrdersCreate
                    | FieldOrdersAssign
                    | AssetsRead
                    | ContractsRead
                    | ServiceDeskRead
                    | ServiceDeskManage
                    | PreventiveManage
                    | FilesRead
            ),
            Self::Technician => matches!(
                permission,
                OrganizationRead
                    | SchedulingRead
                    | FieldOrdersReadAssigned
                    | FieldOrdersExecute
                    | FieldOrdersComplete
                    | AssetsRead
                    | ServiceDeskRead
            ),
            Self::FinanceManager | Self::Billing => {
                matches!(
                    permission,
                    OrganizationRead | BillingRead | BillingManage | ContractsRead | ContractsManage | ReportsExport
                )
            }
            Self::InventoryManager => {
                matches!(
                    permission,
                    OrganizationRead | FieldOrdersReadAll | AssetsRead | FilesRead
                )
            }
            Self::SupportAgent => matches!(
                permission,
                OrganizationRead
                    | CrmCustomersRead
                    | FieldOrdersReadAll
                    | FieldOrdersCreate
                    | AssetsRead
                    | ContractsRead
                    | ServiceDeskRead
                    | ServiceDeskManage
                    | FilesRead
            ),
            // Legacy member role: operational read/write for M1 compatibility,
            // but cannot reopen completed orders, manage billing, or manage API/webhooks.
            Self::Member => matches!(
                permission,
                OrganizationRead
                    | ProjectsRead
                    | ProjectsWrite
                    | FilesRead
                    | FilesWrite
                    | CrmCustomersRead
                    | CrmCustomersCreate
                    | CrmCustomersUpdate
                    | SalesQuotesRead
                    | SalesQuotesCreate
                    | SalesQuotesEdit
                    | SalesQuotesSend
                    | SalesQuotesApprove
                    | SalesQuotesConvert
                    | SchedulingRead
                    | FieldOrdersReadAll
                    | FieldOrdersReadAssigned
                    | FieldOrdersCreate
                    | FieldOrdersExecute
                    | FieldOrdersComplete
                    | AssetsRead
                    | AssetsManage
                    | ContractsRead
                    | ContractsManage
                    | ServiceDeskRead
                    | ServiceDeskManage
                    | PreventiveManage
                    | PortalAccessManage
            ),
            Self::Viewer => matches!(
                permission,
                OrganizationRead
                    | ProjectsRead
                    | FilesRead
                    | CrmCustomersRead
                    | SalesQuotesRead
                    | SchedulingRead
                    | FieldOrdersReadAll
                    | AssetsRead
                    | ContractsRead
                    | ServiceDeskRead
            ),
        }
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Typed domain and platform permissions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Permission {
    /// View organization metadata.
    OrganizationRead,
    /// Manage organization settings and members.
    OrganizationManage,
    /// Read CRM customers, contacts, and service locations.
    CrmCustomersRead,
    /// Create CRM customers, contacts, and service locations.
    CrmCustomersCreate,
    /// Update CRM customers, contacts, and service locations.
    CrmCustomersUpdate,
    /// Archive or delete CRM customers.
    CrmCustomersArchive,
    /// View commercial quotes.
    SalesQuotesRead,
    /// Create draft quotes.
    SalesQuotesCreate,
    /// Edit draft quotes.
    SalesQuotesEdit,
    /// Send quotes to customers.
    SalesQuotesSend,
    /// Internally approve or reject quotes.
    SalesQuotesApprove,
    /// Convert approved quotes into work orders.
    SalesQuotesConvert,
    /// View schedule and technician calendar.
    SchedulingRead,
    /// Assign technicians to work orders.
    SchedulingAssign,
    /// Reschedule work orders.
    SchedulingReschedule,
    /// View every work order in the organization.
    FieldOrdersReadAll,
    /// View work orders assigned to the authenticated user.
    FieldOrdersReadAssigned,
    /// Create work orders.
    FieldOrdersCreate,
    /// Assign work orders to technicians.
    FieldOrdersAssign,
    /// Transition active work orders and update checklists.
    FieldOrdersExecute,
    /// Complete work orders once required checklist items are done.
    FieldOrdersComplete,
    /// Reopen completed or canceled work orders (privileged action).
    FieldOrdersReopen,
    /// View customer assets/equipment and resolve authorized QR labels.
    AssetsRead,
    /// Register and update customer assets/equipment.
    AssetsManage,
    /// View recurring service contracts and SLA definitions.
    ContractsRead,
    /// Create and manage recurring service contracts.
    ContractsManage,
    /// View service desk support tickets and SLA status.
    ServiceDeskRead,
    /// Open, triage, transition, and escalate service desk tickets.
    ServiceDeskManage,
    /// Create, toggle, and run preventive maintenance plans.
    PreventiveManage,
    /// Issue or rotate customer portal access links.
    PortalAccessManage,
    /// View billing and subscriptions.
    BillingRead,
    /// Manage billing and subscriptions.
    BillingManage,
    /// Read stored files.
    FilesRead,
    /// Upload and delete stored files.
    FilesWrite,
    /// Read demo projects (kit foundation).
    ProjectsRead,
    /// Write demo projects (kit foundation).
    ProjectsWrite,
    /// Export operational or financial reports.
    ReportsExport,
    /// Manage organization API keys.
    ApiManage,
    /// Manage outgoing webhooks.
    WebhooksManage,
}

impl Permission {
    /// Maps legacy string permission names used by inherited SaaS Kit handlers.
    pub fn from_legacy(value: &str) -> Option<Self> {
        match value {
            "organization.read" => Some(Self::OrganizationRead),
            "organization.manage" | "members.manage" => Some(Self::OrganizationManage),
            "billing.read" => Some(Self::BillingRead),
            "billing.manage" => Some(Self::BillingManage),
            "projects.read" => Some(Self::ProjectsRead),
            "projects.write" => Some(Self::ProjectsWrite),
            "files.read" => Some(Self::FilesRead),
            "files.write" => Some(Self::FilesWrite),
            "crm.read" => Some(Self::CrmCustomersRead),
            "crm.write" => Some(Self::CrmCustomersCreate),
            "api.manage" => Some(Self::ApiManage),
            "webhooks.manage" => Some(Self::WebhooksManage),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn technician_sees_only_assigned_and_cannot_reopen_or_issue_portal() {
        assert!(Role::Technician.grants(Permission::FieldOrdersReadAssigned));
        assert!(Role::Technician.grants(Permission::FieldOrdersExecute));
        assert!(Role::Technician.grants(Permission::FieldOrdersComplete));
        assert!(!Role::Technician.grants(Permission::FieldOrdersReadAll));
        assert!(!Role::Technician.grants(Permission::FieldOrdersReopen));
        assert!(!Role::Technician.grants(Permission::PortalAccessManage));
        assert!(!Role::Technician.grants(Permission::CrmCustomersArchive));
        assert!(!Role::Technician.grants(Permission::BillingManage));
    }

    #[test]
    fn billing_role_cannot_read_field_orders_or_mutate_crm() {
        assert!(Role::Billing.grants(Permission::BillingRead));
        assert!(Role::Billing.grants(Permission::BillingManage));
        assert!(!Role::Billing.grants(Permission::FieldOrdersReadAll));
        assert!(!Role::Billing.grants(Permission::FieldOrdersReadAssigned));
        assert!(!Role::Billing.grants(Permission::CrmCustomersCreate));
        assert!(!Role::Billing.grants(Permission::PortalAccessManage));
    }

    #[test]
    fn unknown_role_fails_closed() {
        assert_eq!(Role::parse("superhacker"), None);
    }
}
