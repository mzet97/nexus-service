# Tasks — SPEC-023: AI Gateway

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Provider boundary (fake + OpenAI-compatible) | support/ai.rs | refusal unit test | VERIFIED |
| T-002 | Chat endpoint with pre-call token metering | handlers/ai.rs | tests/ai.rs | VERIFIED |
| T-003 | AI Playground page | Ai/Playground.tsx | render via suite | IMPLEMENTED |
| T-004 | BYOK encrypted credentials + persisted conversations | handlers/ai.rs config/chat, crypt encryption | tests/ai.rs | VERIFIED |
| T-005 | Streamed replies (word-chunked; upstream token streaming provider-dependent) | api_chat_stream (Streamed::channel) | tests/ai.rs stream test | IMPLEMENTED |
