# SPEC-011: Notifications

- **ID / Status:** SPEC-011 / SPECIFIED
- **Milestone / Edition:** M3 / Pro

## Context / Problem / Objectives
Users miss critical events (invitations, payment failures, workflow completions) without a notification system with preferences and delivery guarantees.

## Scope
Native notifications (mail, in-app, broadcast later), notification center, per-user and per-org preferences, templates, async delivery with retry, frequency control and dedupe. First consumer: invitation e-mail delivery (today the token is returned to the inviter).

## Out of Scope
Promotional campaigns, SMS/Slack channels (optional later), push providers.

## Actors / User Stories
Member (receives and reads), Org admin (org defaults), System (sends transactional events).

## Functional Requirements
- FR-001: Notifications MUST be tenant- and user-scoped; no cross-tenant visibility in lists, counts or badges.
- FR-002: Delivery MUST be asynchronous via queues (SPEC-012) with retry and dedupe keys.
- FR-003: Users MUST control channels per category (operational, transactional); transactional security notices cannot be fully muted.
- SEC-001: Notification content MUST NOT include secrets or full tokens beyond their single-delivery purpose.

## Acceptance Criteria
- AC-001: Given an invitation is created, when the job runs, then the invitee receives one e-mail and duplicates are suppressed.
- AC-002: Given another tenant's notification, when listed, then it never appears.

## Dependencies
SPEC-012 queues, SPEC-006 invitations, SPEC-020 for realtime delivery. Detailed plan/tasks at M3 start (progressive SDD).
