# ADR-010: AI Provider Abstraction (Optional Gateway)

- **Status:** Accepted as direction (SPEC-023, M4)

**Context.** Many buyers build AI features, but AI must never become a hard dependency of a SaaS foundation, and provider lock-in ages fast.

**Decision.** An optional AI Gateway behind a provider trait (OpenAI, Gemini, Anthropic, OpenAI-compatible, local), using the framework HTTP Client and streaming. Usage is metered per tenant (`ai.tokens.monthly`, SPEC-009); BYOK credentials are encrypted; the kit runs fully with the gateway disabled.

**Alternatives.** Hard-wiring one provider SDK into core (rejected); building an agent framework in v1 (explicitly out of scope).

**Consequences.** Gateway lands as an opt-in module at M4; prompt-injection and tool-authorization guidance ship with it.
