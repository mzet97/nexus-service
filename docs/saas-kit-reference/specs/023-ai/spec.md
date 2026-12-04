# SPEC-023: AI Gateway

- **ID / Status:** SPEC-023 / SPECIFIED
- **Milestone / Edition:** M4 / Pro (optional module)

## Context / Problem / Objectives
Buyers increasingly build AI features; an optional, metered, provider-agnostic gateway is a foundation — never a core dependency.

## Scope
Provider abstraction (OpenAI, Gemini, Anthropic, OpenAI-compatible, local), chat + streaming via HTTP Client/streaming, prompt templates, token metering per org (SPEC-009 `ai.tokens.monthly`), rate/cost limits, optional BYOK with encrypted credentials, AI Playground demo page.

## Out of Scope
Agent frameworks, privileged tool execution without authorization, storing prompt content beyond documented retention.

## Functional Requirements
- FR-001: The gateway MUST be disable-able; the kit MUST run fully without any AI provider configured.
- FR-002: API keys MUST be encrypted at rest and never exposed to the frontend or logs.
- FR-003: Requests MUST enforce input/output size limits, timeouts and per-org token quotas before calling providers.
- SEC-001: Tool-calling integrations MUST treat model output as untrusted (prompt-injection guidance documented).

## Acceptance Criteria
- AC-001: Given no provider configured, when the app runs, then every non-AI feature works unchanged.
- AC-002: Given an org over its token quota, when a chat is attempted, then it is rejected before any provider call.

## Dependencies
SPEC-009 metering, SPEC-017 API patterns. Provider list re-validated against live docs at M4 start.
