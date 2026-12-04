//! `saas-kit` developer CLI (SPEC-001 FR-006).
//!
//! std-only by design: it must run before the app itself is configured.
//! Commands: `setup`, `doctor`, `make:module`. Others are gated on verified
//! framework capabilities and currently report their status honestly.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Write;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let root = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

    match args.first().map(String::as_str) {
        Some("setup") => setup(&root),
        Some("doctor") => doctor(&root),
        Some("make:module") => match args.get(1) {
            Some(name) => make_module(&root, name),
            None => {
                eprintln!("Usage: saas-kit make:module <Name>");
                ExitCode::FAILURE
            }
        },
        Some("new" | "make:crud" | "make:workflow" | "make:integration" | "upgrade") => {
            eprintln!(
                "saas-kit {}: not yet implemented — gated on verified framework capabilities (SPEC-001 FR-006). Available now: setup, doctor, make:module.",
                args[0]
            );
            ExitCode::FAILURE
        }
        _ => {
            println!(
                "saas-kit — Laravel Rust SaaS Kit CLI\n\nUsage:\n  saas-kit setup          Create .env from .env.example when missing\n  saas-kit doctor         Check toolchain, config, database, Redis, storage\n  saas-kit make:module N  Generate model + handler + spec + test for N\n"
            );
            ExitCode::SUCCESS
        }
    }
}

fn setup(root: &Path) -> ExitCode {
    let env_file = root.join(".env");
    if env_file.exists() {
        println!("[ok] .env already exists — left untouched");
    } else {
        match fs::copy(root.join(".env.example"), &env_file) {
            Ok(_) => println!("[ok] created .env from .env.example — set APP_KEY and DATABASE_URL"),
            Err(e) => {
                eprintln!("[fail] could not create .env: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    for dir in ["storage", "public"] {
        let _ = fs::create_dir_all(root.join(dir));
    }
    println!("Next: saas-kit doctor");
    ExitCode::SUCCESS
}

fn read_env(root: &Path) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    if let Ok(text) = fs::read_to_string(root.join(".env")) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                map.insert(k.trim().to_string(), v.trim().trim_matches('"').to_string());
            }
        }
    }
    map
}

fn check_tcp(label: &str, url: &str, default_port: u16) -> bool {
    // Minimal host:port extraction for postgres:// / redis:// URLs (no URL crate in std).
    let authority = url.split("://").nth(1).unwrap_or(url).split('/').next().unwrap_or("");
    let hostport = authority.rsplit('@').next().unwrap_or("127.0.0.1");
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse().unwrap_or(default_port)),
        None => (hostport.to_string(), default_port),
    };
    let addr = format!("{host}:{port}");
    match addr.parse::<std::net::SocketAddr>() {
        Ok(sock) => match TcpStream::connect_timeout(&sock, Duration::from_secs(2)) {
            Ok(_) => {
                println!("[ok] {label} reachable at {addr}");
                true
            }
            Err(e) => {
                println!(
                    "[fail] {label} unreachable at {addr}: {e} — start it (docker compose up -d postgres redis) and retry"
                );
                false
            }
        },
        Err(_) => {
            // Hostname that is not a literal IP: try DNS-resolving connect.
            match TcpStream::connect(&addr) {
                Ok(_) => {
                    println!("[ok] {label} reachable at {addr}");
                    true
                }
                Err(e) => {
                    println!("[fail] {label} unreachable at {addr}: {e}");
                    false
                }
            }
        }
    }
}

fn doctor(root: &Path) -> ExitCode {
    let ok_cell = std::cell::Cell::new(true);
    let check = |label: &str, pass: bool, hint: &str| {
        if pass {
            println!("[ok] {label}");
        } else {
            println!("[fail] {label} — {hint}");
            ok_cell.set(false);
        }
    };

    check(
        "Cargo.toml present",
        root.join("Cargo.toml").exists(),
        "run from the kit root",
    );
    check(".env present", root.join(".env").exists(), "run: saas-kit setup");

    let envs = read_env(root);
    let app_key = envs.get("APP_KEY").cloned().unwrap_or_default();
    check(
        "APP_KEY configured",
        !app_key.is_empty(),
        "generate one per docs and set APP_KEY in .env",
    );

    for cmd in ["cargo", "node", "npm"] {
        let found = env::var_os("PATH")
            .map(|p| env::split_paths(&p).any(|d| d.join(cmd).exists()))
            .unwrap_or(false);
        check(
            &format!("{cmd} on PATH"),
            found,
            &format!("install {cmd} (Rust 1.99+, Node 22/24)"),
        );
    }

    if let Some(url) = envs.get("DATABASE_URL").filter(|v| !v.is_empty()) {
        if !check_tcp("PostgreSQL (DATABASE_URL)", url, 5432) {
            ok_cell.set(false);
        }
    } else {
        check("DATABASE_URL configured", false, "set DATABASE_URL in .env");
    }
    if let Some(url) = envs.get("REDIS_URL").filter(|v| !v.is_empty()) {
        if !check_tcp("Redis (REDIS_URL)", url, 6379) {
            ok_cell.set(false);
        }
    } else {
        println!("[warn] REDIS_URL not set — cache/queue fall back to database drivers");
    }

    let storage = root.join("storage");
    let writable = fs::create_dir_all(&storage).is_ok()
        && fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(storage.join(".doctor-write-test"))
            .map(|mut f| f.write_all(b"ok").is_ok())
            .unwrap_or(false);
    let _ = fs::remove_file(storage.join(".doctor-write-test"));
    check("storage/ writable", writable, "fix permissions on storage/");

    if ok_cell.get() {
        println!("\nAll critical checks passed.");
        ExitCode::SUCCESS
    } else {
        println!("\nSome checks failed — fix the items above and re-run `saas-kit doctor`.");
        ExitCode::FAILURE
    }
}

fn to_snake(name: &str) -> String {
    let mut out = String::new();
    for (i, ch) in name.chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

fn write_new(path: &Path, content: &str) -> std::io::Result<()> {
    if path.exists() {
        println!("[skip] {} already exists", path.display());
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)?;
    println!("[create] {}", path.display());
    Ok(())
}

fn make_module(root: &Path, name: &str) -> ExitCode {
    let snake = to_snake(name);
    let plural = format!("{snake}s");

    let model = format!(
        "use laravel::model::{{factory, Faker, IntoCreate, create, model}};\nuse laravel::time::Timestamp;\n\n#[model]\npub struct {name} {{\n    pub id: i64,\n    pub name: String,\n    pub created_at: Timestamp,\n    pub updated_at: Timestamp,\n}}\n\n#[factory({name})]\npub struct {name}Factory;\n\nimpl {name}Factory {{\n    fn definition(fake: &mut Faker) -> impl IntoCreate<{name}> {{\n        create!({name} {{ name: fake.name() }})\n    }}\n}}\n"
    );
    let handler = format!(
        "use laravel::inertia::{{self, Page, props}};\nuse laravel::model::create;\nuse laravel::prelude::*;\n\nuse crate::models::{name};\n\n#[laravel::input(fills = {name})]\n#[validate(authenticated)]\npub struct New{name} {{\n    #[validate(required, max_length(255))]\n    pub name: String,\n}}\n\npub async fn index() -> laravel::Result<Page> {{\n    let items = {name}::query().order_by({name}::id.desc()).get().await?;\n    Ok(inertia::render(\"{name}s/Index\", props! {{ items }}))\n}}\n\npub async fn store(Valid(input): Valid<New{name}>) -> laravel::Result<Redirect> {{\n    let item = create!({name} {{ ..input }}).await?;\n    Ok(redirect!(show, &item))\n}}\n\npub async fn show(item: {name}) -> Page {{\n    inertia::render(\"{name}s/Show\", props! {{ item }})\n}}\n"
    );
    let spec = format!(
        "# SPEC-TODO: {name}\n\n- Status: SPECIFIED (generated by `saas-kit make:module {name}`)\n\n## Scope\nTODO: actors, FR/NFR/SEC requirements, Given/When/Then acceptance criteria.\nTenant rule: scope every query by TenantContext once Pro tenancy lands; never trust a client-supplied tenant id.\n"
    );
    let test = format!(
        "use laravel::testing::prelude::*;\n\n#[laravel::test]\nasync fn guests_cannot_list_{plural}(app: Application) {{\n    app.get(\"/{plural}\").await.assert_unauthorized();\n}}\n"
    );

    let steps = [
        (root.join(format!("src/models/{snake}.rs")), model),
        (root.join(format!("src/http/handlers/{plural}.rs")), handler),
        (root.join(format!("specs/generated-{snake}/spec.md")), spec),
        (root.join(format!("tests/{plural}.rs")), test),
    ];
    for (path, content) in &steps {
        if write_new(path, content).is_err() {
            eprintln!("[fail] could not write {}", path.display());
            return ExitCode::FAILURE;
        }
    }
    println!(
        "\nManual wiring (kept explicit so the build never breaks silently):\n  1. Add `mod {snake}; pub use {snake}::{{{name}, {name}Factory}};` to src/models/mod.rs\n  2. Add `pub mod {plural};` to src/http/handlers/mod.rs\n  3. Register routes in src/routes/web.rs and a migration for the `{plural}` table\n  4. Run: cargo test {plural}\n"
    );
    ExitCode::SUCCESS
}
