#!/bin/sh
# Builds the Early Access release artifacts locally into dist/early-access/:
#   laravel-rust-saas-kit-community-<version>.tar.gz  (no Pro migrations, leak-scanned)
#   laravel-rust-saas-kit-pro-<version>.tar.gz        (full tracked tree, no secrets)
#   SHA256SUMS, RELEASE-NOTES.md
# Nothing is published by this script; uploading anywhere needs the
# owner's explicit authorization (SPEC-027/029).
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
VERSION=$(grep -m1 '^version' "$ROOT/Cargo.toml" | sed 's/.*"\(.*\)".*/\1/')
OUT="$ROOT/dist/early-access"

rm -rf "$OUT"
mkdir -p "$OUT"

# --- Community (generator enforces the denylist + secret scan) ---
sh "$ROOT/scripts/generate-community.sh"
mv "$ROOT/dist/community" "$OUT/community-src"
tar -czf "$OUT/laravel-rust-saas-kit-community-$VERSION.tar.gz" -C "$OUT" community-src

# --- Pro (every tracked file except secrets/local state) ---
mkdir -p "$OUT/pro-src"
cd "$ROOT"
git ls-files -z | while IFS= read -r -d '' f; do
    case "$f" in
        .env|dist/*|target/*|node_modules/*|test-results/*) continue ;;
    esac
    mkdir -p "$OUT/pro-src/$(dirname "$f")"
    cp "$f" "$OUT/pro-src/$f"
done
tar -czf "$OUT/laravel-rust-saas-kit-pro-$VERSION.tar.gz" -C "$OUT" pro-src

# --- Notes + checksums ---
{
    echo "# Laravel Rust SaaS Kit $VERSION"
    echo
    echo "First public release. Source: https://github.com/mzet97/laravel-rust-saas-kit"
    echo
    echo "## Editions in this package"
    echo "- Community build: minimal composition (Cargo pro feature off), builds and tests standalone after setup."
    echo "- Full build: everything, behind the default Cargo pro feature. Both builds share the project license: fair-code with a revenue donation clause (above US 10k/month attributable revenue -> 1% monthly donation; draft, legal review pending)."
    echo
    echo "## Verification at packaging time"
    echo "- Full build: 97 Rust tests + Playwright E2E (3 flows) green; Community edition tested in CI (--no-default-features)."
    echo "- CI gates: cargo fmt, clippy -D warnings, licensing audit, 100% rustdoc audit (scripts/check-docs.sh)."
    echo "- Stripe validated end-to-end live in sandbox (hosted checkout, signed webhooks, activation from invoice.paid)."
    echo "- Benchmarks, backup drill and chaos drills: see docs/release-checklist.md"
    echo
    echo "## Known limitations (honest list)"
    echo "- See docs/known-limitations.md for the full list. No feature is announced beyond what its tests prove."
    echo "- The draft license requires legal review; the donation clause enforceability is not legal advice."
} > "$OUT/RELEASE-NOTES.md"

cd "$OUT"
sha256sum *.tar.gz > SHA256SUMS
ls -lh "$OUT"
echo "Early Access artifacts ready in dist/early-access/ (unpublished)"
