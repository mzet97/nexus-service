# Gumroad product — ready-to-create copy (owner action)

Creating the Gumroad product requires the owner's Gumroad account; this
file holds the exact listing copy so publication is a paste operation.
Nothing here is published yet.

## Product name

Laravel Rust SaaS Kit — Full Source (Fair-Code)

## URL slug

laravel-rust-saas-kit

## Price

US$0+ (pay what you want) for the packaged Early Access release, with a
suggested US$49. Rationale: the license already carries the 1%-above-
US$10k/month donation clause; the Gumroad price buys the packaged,
checksum-verified release, the updates window and support, and keeps the
barrier at zero for indie developers. Revisit after the first 50 sales.

## Summary (short description)

A commercial SaaS starter kit on Laravel for Rust: auth, organizations
with RBAC, Stripe billing driven by signed webhooks, usage metering,
durable workflows, admin + audit, API keys, webhooks, files and an AI
gateway — 31 capabilities, every one implemented and covered by automated
tests (97 automated tests). Fair-code license: free below US$10,000/month revenue,
1% donation above it. No DRM, no license server.

## Description

Ship your SaaS in Rust. Skip rebuilding the foundations.

You get the complete source of the kit that powers the live demo
(login: demo@example.com), including:

- Authentication, sessions, e-mail verification and password reset
- Organizations, memberships and five-role RBAC with tenant isolation
  proven by tests (foreign tenants get 404s, never data)
- Stripe hosted checkout with signed-webhook subscription activation,
  validated end-to-end in Stripe sandbox; Asaas Pix behind the same boundary
- Idempotent usage metering and per-plan entitlements
- Durable workflows (onboarding, trial lifecycle, data export, deletion)
  that survive worker restarts — proven by a kill-and-recover drill
- Platform admin, append-only audit trail, hashed API keys shown once,
  signed outgoing webhooks, private files with signed download URLs
- AI gateway with per-organization encrypted keys and token metering
- `saas-kit` CLI (setup / doctor / make:module), Docker local stack,
  Community→full upgrade path with migration tests

Every claim above is verifiable in the repository: the capability matrix
is generated from the same catalog the app serves at /api/capabilities,
and a capability only reads "available" when tests cover it.

## What Gumroad handles

Gumroad is merchant of record: payment processing, global sales
tax/VAT, receipts and download delivery. After purchase, customers follow
the activation guide in the kit docs ("Getting the Kit") — verify
SHA256SUMS, run `saas-kit setup` and `saas-kit doctor`, and build.

## After creating the product (owner)

1. Paste the product URL into `.env` as `GUMROAD_PRODUCT_URL=https://…`
   and restart the app — the landing "Get the kit" CTA switches from
   Early Access to the live checkout automatically.
2. Upload `dist/early-access/` tarballs + `SHA256SUMS` as product files.
3. Keep this file in sync with the listing on every price/copy change.
