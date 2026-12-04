#!/bin/sh
# Documentation coverage gate: every public Rust item must carry rustdoc
# in both editions, and every source file must carry at least a module
# or item doc comment. Fails the build on any regression.
set -e

RUSTDOCFLAGS="-D missing_docs" cargo doc --no-deps --locked >/dev/null
RUSTDOCFLAGS="-D missing_docs" cargo doc --no-deps --locked --no-default-features >/dev/null

python3 - <<'PY'
import glob, sys

files = glob.glob("src/**/*.rs", recursive=True) + glob.glob("database/**/*.rs", recursive=True)
missing = [f for f in files if "///" not in open(f).read() and "//!" not in open(f).read()]
if missing:
    print("Files without any documentation comment:")
    print("\n".join(missing))
    sys.exit(1)
print(f"Documentation audit: OK ({len(files)} files documented, rustdoc complete in both editions)")
PY
