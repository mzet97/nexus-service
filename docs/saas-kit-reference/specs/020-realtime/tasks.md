# Tasks — SPEC-020: Realtime

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Private org/user channel authorization | routes/channels.rs | tests/realtime.rs (2) | VERIFIED |
| T-002 | Broadcast events (ProjectCreated, MemberJoined) | src/events/mod.rs, dispatch sites | tests/realtime.rs | VERIFIED |
| T-003 | Echo frontend wiring (useEcho on dashboard) | app.tsx configureEcho, Dashboard.tsx | build + E2E green | IMPLEMENTED |
| T-004 | Permission-loss re-evaluation on reconnect | — | — | PLANNED |
