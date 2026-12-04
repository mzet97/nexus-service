# Tasks — SPEC-014: Storage

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Files schema + model (tenant-namespaced keys) | migration 000013 | suite | VERIFIED |
| T-002 | Upload/list/download/delete API with RBAC + plan bytes limit | handlers/files.rs | tests/files.rs (2) | VERIFIED |
| T-003 | Signed temporary download URLs (5 min) | storage::temporary_url | download test | VERIFIED |
| T-004 | Orphan cleanup job (rows without blobs, daily) | jobs/prune_orphan_files.rs | tests/jobs.rs | VERIFIED |
| T-005 | Multipart web UI uploads | — | — | PLANNED (SPEC-002) |
| T-006 | S3/MinIO production disk validation | — | — | PLANNED |
