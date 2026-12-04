# Plan — SPEC-011: Notifications

- **Spec / Status:** SPEC-011 / APPROVED (slice 1 retroactive)
- **Approach:** Queued jobs carrying mailables first (invitation e-mail), on the framework mail system with fake-based tests. In-app center and preferences follow once a notifications store is validated on 0.1.4. Rejected: sending mail synchronously in handlers (latency + no retry) and building a custom mailer (framework-first).
- **Surfaces:** `src/mail/member_invited.rs`, `src/jobs/send_invitation_email.rs` (tries=3, backoff, timeout), dispatch in `invitations::store`.
- **Test strategy:** mail fake assertions on content/recipient (`tests/notifications.rs`) + dispatch integration through the real handler.
