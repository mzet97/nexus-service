# Security Policy

Report vulnerabilities privately to the project owner; do not open public issues for undisclosed flaws. Never commit secrets, credentials, or production keys. Local demo credentials in `.env.example`/Compose are for development only and must never be enabled in production.

Release gates (Pro): cross-tenant isolation, authn/authz, payment webhooks, idempotency, migrations, backup/restore, secret protection, dependency audit, and Community/Pro separation must all be verified with evidence before any commercial availability claim. See `docs/security/threat-model.md`.
