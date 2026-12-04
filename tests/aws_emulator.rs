#![cfg(feature = "pro")]

use laravel::storage;
use laravel::testing::prelude::*;

/// Proves the framework S3 disk against the LocalStack emulator.
/// Skips (with a printed reason) when the emulator is not reachable, so
/// the suite stays green on machines without the aws profile running.
#[laravel::test]
async fn s3_disk_round_trips_against_the_emulator(app: Application) -> laravel::Result<()> {
    let _ = &app;

    if std::net::TcpStream::connect("127.0.0.1:4566").is_err() {
        eprintln!("LocalStack not reachable on :4566 — skipping emulator proof");
        return Ok(());
    }

    let disk = storage::disk("s3")?;
    disk.put("tenants/proof/hello.txt", "hello emulator").await?;
    let contents = disk.get("tenants/proof/hello.txt").await?;
    assert_eq!(contents, "hello emulator");
    disk.delete("tenants/proof/hello.txt").await?;
    assert!(disk.missing("tenants/proof/hello.txt").await?);

    Ok(())
}
