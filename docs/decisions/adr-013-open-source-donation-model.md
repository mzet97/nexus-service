# ADR-013: Open Source with Revenue Donation Clause (supersedes ADR-009)

- **Status:** Accepted (owner decision, 2026-12-02); license text is a draft pending legal review

**Context.** The owner replaced the Community (MIT) + Pro (proprietary) model with a single public codebase under one license carrying a donation duty above a revenue threshold.

**Decision.** The whole kit ships under `LICENSE`: free use, modification and commercial application-building; in any month where attributable gross revenue exceeds US$10,000, 1% of that month's gross revenue is donated to the project. Self-reported, in good faith, with no DRM, license server or phone-home (unchanged from ADR-009's anti-DRM stance). Reselling the kit itself as a competing product needs written permission. Honest labeling: this is a fair-code/source-available model, not OSI-approved open source, and the FAQ says so.

**Consequences.** The Cargo `pro` feature becomes a pure composition switch (minimal Community-style builds), not an edition gate. `LICENSE-COMMUNITY` and `LICENSE-PRO-DRAFT` are marked superseded and kept for history. Donation channel and reporting format must be published with the first public release; enforceability and tax treatment require legal review before commercial reliance.
