# Plan — SPEC-023: AI Gateway

- **Spec / Status:** SPEC-023 / APPROVED (slice 1)
- **Approach:** Provider resolution from env (`AI_PROVIDER=fake|openai-compatible`), fake forbidden in production, quota metered before any provider call. OpenAI-compatible means the standard chat-completions shape against a configurable base URL — no provider SDK and no invented framework APIs. Rejected: hard-wiring one vendor SDK into core, and metering after the call (quota must gate spend).
- **Surfaces:** `src/support/ai.rs`, `src/http/handlers/ai.rs` (`POST /api/v1/ai/chat`, `/ai` playground), `ai.tokens.monthly` plan limits.
- **Test strategy:** production-fake refusal (unit), fake chat + metering + guest 401 (`tests/ai.rs`).
