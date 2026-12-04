# ADR-002: Laravel Rust First

- **Status:** Accepted (Constitution II)

**Context.** The product's value is native Laravel Rust usage; every hand-rolled replacement erodes that and risks inventing APIs on a beta (0.x) framework.

**Decision.** Native framework capabilities are mandatory-first. External dependencies need a documented justification in the owning spec's research/plan. APIs are validated against the installed version's bundled docs plus minimal compile proofs; versions are pinned with committed lockfiles.

**Alternatives.** PHP-parity assumptions (prohibited); picking popular crates preemptively (rejected: dependency without a concrete need).

**Consequences.** Some features wait for framework validation (feature matrix tracks Planned/Blocked states); upgrades require regression runs, never automatic bumps of critical deps.
