# Plan — SPEC-020: Realtime

- **Spec / Status:** SPEC-020 / APPROVED (authorization slice)
- **Validation finding:** on laravel-rust 0.1.4, `POST /broadcasting/auth` denies everyone (403) unless the default broadcast connection is Reverb — Log/Discard connections short-circuit before callbacks. Tests and local dev therefore configure a Reverb connection (test keys); no Reverb server is needed to authorize.
- **Approach:** Private channels only, authorized by membership/self at subscribe time; payloads stay minimal. Rejected: public channels for tenant data (constitution), custom websocket auth (framework endpoint exists).
- **Surfaces:** `src/routes/channels.rs` (organizations.{organization}, users.{target}), `src/testing.rs` + env Reverb config.
- **Test strategy:** real session-cookie auth requests (acting_as does not exercise this endpoint faithfully): member 200, outsider 403, guest 403, self-only user channel (`tests/realtime.rs`).
