# Contributing

Follow `.specify/memory/constitution.md` and the framework skills in `.agents/skills/` (read the installed-version docs before using any Laravel Rust API — never guess from Laravel PHP). Conventional Commits, atomic changes. Gates: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked`, `npm run types:check`, `npm run check`, `npm run build`. Never disable tests to hide failures; never commit secrets.
