# SPEC-004 — CRM

Status: IN_PROGRESS (M0/M1). First vertical slice IMPLEMENTED:
tenant-scoped Customers (company/individual, document, email, phone)
with web CRUD, RBAC (`crm.read`/`crm.write`), audit records and a
cross-tenant test (`tests/customers.rs`: foreign customers answer 404
and are never deleted by another tenant).

## Scope (full module, detailed at M1)

- FR-CRM-001 Customers PF/PJ with contacts, addresses, service
  locations (a customer has many service locations). NOT_STARTED.
- FR-CRM-002 Interactions history and notes. NOT_STARTED.
- FR-CRM-003 Leads and opportunities pipeline. NOT_STARTED.
- FR-CRM-004 Tags and segmentation. NOT_STARTED.
- FR-CRM-005 CSV import and authorized export. NOT_STARTED.

## Acceptance (slice)

- AC-CRM-001 Given two organizations, when a user lists customers,
  then only their organization's customers appear. (test)
- AC-CRM-002 Given a foreign customer id, when the user deletes it,
  then the response is 404 and the record still exists. (test)
- AC-CRM-003 Given the create form, when a valid customer is submitted,
  then it is stored in the active tenant with its kind. (test)
