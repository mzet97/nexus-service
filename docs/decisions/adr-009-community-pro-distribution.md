# ADR-009: Community/Pro Distribution

- **Status:** Accepted (SPEC-027)

**Context.** One private source must yield a free Community edition and a commercial Pro edition without leaking proprietary code or crippling buyers with DRM.

**Decision.** Auditable generation: a generator copies tracked files minus a denylist and fails on secret patterns or Pro artifacts. Cargo features may compose code but are never the protection mechanism. The end state requires physical module separation so Community compiles standalone (generator candidate exists; standalone verification is the remaining gate). No runtime license server; buyer apps never phone home.

**Alternatives.** Shipping one repo with Pro code disabled by flags (prohibited: source leaks); invasive DRM/license enforcement (rejected commercially and ethically for this product).

**Consequences.** Module boundaries (core/community/pro) are architectural, not cosmetic; the leak scan runs in distribution checks and any failure blocks packaging.
