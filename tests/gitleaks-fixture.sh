#!/bin/sh
set -eu

scanner=${1:-gitleaks}
fixture_dir=$(mktemp -d)
trap 'rm -rf "$fixture_dir"' EXIT HUP INT TERM

cat > "$fixture_dir/gitleaks.toml" <<'EOF'
[[rules]]
id = "synthetic-test-secret"
description = "Synthetic secret used to test the scanner"
regex = '''TEST_SECRET_[A-Z0-9]{20}'''
keywords = ["TEST_SECRET_"]
EOF
printf '%s\n' 'TEST_CREDENTIAL="TEST_SECRET_0123456789ABCDEF0123"' > "$fixture_dir/fixture.env"
set +e
"$scanner" dir --config "$fixture_dir/gitleaks.toml" --redact --no-banner --exit-code 1 "$fixture_dir" >/dev/null 2>&1
status=$?
set -e
if [ "$status" -ne 1 ]; then
    echo "Gitleaks did not detect the synthetic credential fixture." >&2
    exit 1
fi

echo "Gitleaks synthetic credential fixture detected."
