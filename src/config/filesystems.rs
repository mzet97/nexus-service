use laravel::config::filesystems::{Filesystems, S3Disk};
use laravel::config::{self, Env};

/// Filesystem disks. The `s3` disk exists only when an S3 endpoint is
/// configured (LocalStack in development, real S3/MinIO in production),
/// so the Community/local default remains the local disk.
#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    if let Some(endpoint) = env.get::<String>("AWS_ENDPOINT")
        && !endpoint.is_empty()
    {
        let bucket = env
            .get::<String>("AWS_BUCKET")
            .unwrap_or_else(|| "kit-files".to_string());
        let region = env
            .get::<String>("AWS_DEFAULT_REGION")
            .unwrap_or_else(|| "us-east-1".to_string());

        filesystems.add_disk(
            "s3",
            S3Disk::new(&bucket, &region)
                .credentials(
                    env.get::<String>("AWS_ACCESS_KEY_ID")
                        .unwrap_or_else(|| "test".to_string()),
                    env.get::<String>("AWS_SECRET_ACCESS_KEY")
                        .unwrap_or_else(|| "test".to_string()),
                )
                .endpoint(&endpoint)
                .path_style(),
        );
    }

    filesystems
}
