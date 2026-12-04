# Research — AWS via Emulator (LocalStack)

- **Date:** 2026-12-02
- **Setup:** LocalStack 3.8.1 via `docker compose --profile aws up -d localstack` (host podman/docker through `distrobox-host-exec`), services s3,sqs,ses on :4566. No real AWS account or budget used.
- **Dependency finding:** enabling the framework `s3` feature today fails fresh resolution (`aws-sdk-s3 >=1.163` needs the nonexistent `crypto-bigint ^0.7.10`). Pinned `aws-sdk-s3 = "=1.90.0"` in Cargo.toml, which resolves and compiles; revisit the pin when the ecosystem unblocks. The `ses` feature resolves through aws-sdk-sesv2 with the same pin set.
- **Proven:** bucket `kit-files` created; framework S3 disk round-trip (put/get/delete) via `tests/aws_emulator.rs` (skips with a printed reason when the emulator is down); SES `verify-email-identity` accepted; SQS queue `kit-jobs` created.
- **Emulator divergence notes:** LocalStack SES requires the direct verify call before sending (same as prior LocalStack experience); SQS queue URLs use `*.localhost.localstack.cloud` hostnames inside the compose network.
