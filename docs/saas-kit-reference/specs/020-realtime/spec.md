# SPEC-020: Realtime

- **ID / Status:** SPEC-020 / SPECIFIED
- **Milestone / Edition:** M3 / Pro

## Context / Problem / Objectives
Live updates (notifications, workflow/job progress, team changes) over private channels without leaking tenant data.

## Scope
Broadcasting/Reverb (when validated on 0.1.x), private per-user and per-organization channels, authorization at subscribe time and re-evaluation on permission change, use cases: notifications, workflow status, export progress, subscription changes.

## Out of Scope
Public channels for private data, presence features, chat.

## Functional Requirements
- FR-001: Channels MUST be private and authorized at subscription; payloads carry minimal data.
- FR-002: Permission loss (role change/removal) MUST stop further delivery on reconnect at minimum.
- SEC-001: No tenant event may be broadcast on a channel another tenant can join.

## Acceptance Criteria
- AC-001: Given a member of org B, when they subscribe to org A's channel, then authorization fails.
- AC-002: Given a workflow status change, when it occurs, then only org members receive it.

## Dependencies
SPEC-011 notifications, SPEC-013 workflows, channel routes stub exists (`src/routes/channels.rs`). Validate Reverb support on the pinned framework version first (capability matrix).
