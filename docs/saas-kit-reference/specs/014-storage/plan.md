# Plan — SPEC-014: Storage & Files

- **Spec / Status:** SPEC-014 / APPROVED (slice 1)
- **Approach:** Framework storage (`laravel::storage`, local disk default, S3 via config) with server-generated tenant-namespaced keys; the DB row is the authorization anchor, the key never is. Base64 JSON uploads for the API slice (multipart web uploads reuse the same rules). Rejected: user-controlled paths (traversal) and public-by-default files.
- **Surfaces:** migration 000013, `src/models/stored_file.rs`, `src/http/handlers/files.rs`, plan key `storage.max_bytes`.
- **Test strategy:** `storage::fake("local")` isolation; tenant isolation, traversal and bad-payload negatives (`tests/files.rs`).
