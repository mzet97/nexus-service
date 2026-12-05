# SPEC-010 — Equipment / Assets & Authorized QR Tagging

**Status:** VERIFIED (R4 — Recurring Operations)
**Depends on:** `SPEC-004` (CRM), `SPEC-008` (Field Service), `SPEC-032` (Security & RBAC)

## 1. Objective

Track every installed customer asset (cameras, NVRs/DVRs, access controllers, switches, UPS, alarm panels) with serial numbers, warranty dates, service history, and scannable QR labels protected by authenticated multi-tenant resolution.

## 2. Requirements

- **FR-010-01:** Users with `Permission::AssetsManage` can register equipment (`customer_assets`) linked to a tenant `customer_id` and optional `service_location_id`, assigning a sequential `asset_tag` (`ATV-0001`) and a CSPRNG `qr_code` (`laravel::str::random(24)`).
- **FR-010-02:** Asset detail view (`GET /assets/{id}`) displays technical specifications, warranty status, linked work orders, linked preventive plans, and a scannable pure-Rust QR code SVG (`/assets/{id}/qr.svg`).
- **SEC-010-01 (Authorized QR Resolution):** `GET /assets/qr/{code}` requires authentication (`Authenticated<User>`), verifies `asset.organization_id == active_tenant.id` (`404` for other tenants, redirect to `/login` when unauthenticated), and redirects to `/assets/{id}`. Unauthenticated or cross-tenant scans NEVER disclose equipment or customer data.
- **FR-010-03:** Users with `Permission::AssetsManage` can transition asset status (`active`, `maintenance`, `retired`) with audit logging.

## 3. Acceptance Criteria (Given/When/Then)

- **AC-010-01:** Given an asset created in Org 1 with `qr_code`, when an authenticated technician in Org 1 opens `/assets/qr/{code}`, then HTTP `303` redirects to `/assets/{id}`; when a user in Org 2 opens `/assets/qr/{code}`, HTTP `404` is returned; when an anonymous caller opens it, redirect to `/login` occurs.
- **AC-010-02:** Given an asset in Org 1, when `/assets/{id}/qr.svg` is requested by Org 1 staff, HTTP `200` returns valid `image/svg+xml` containing `<svg`; Org 2 receives `404`.
