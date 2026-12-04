#!/bin/sh
# Licensing consistency audit for the fair-code model (ADR-013).
# Fails (exit 1) when the donation clause (threshold, rate, due window)
# diverges between public surfaces, when current-license claims from
# the old MIT/proprietary model survive outside history, or when a
# generated artifact lacks the unified license.
set -u

FAIL=0
err() { echo "LICENSING GAP: $1"; FAIL=1; }

# 1. The clause numbers must be identical in the source-of-truth files.
for f in LICENSE COMMERCIAL-LICENSE-FAQ.md README.md docs/decisions/adr-013-open-source-donation-model.md; do
    grep -q "US\$10,000" "$f" || err "$f lost the US\$10,000 threshold"
    grep -qE "donate 1%|donation of 1%|1% of that month|1% monthly" "$f" || err "$f lost the 1% rate"
done
grep -q "30 days" LICENSE || err "LICENSE lost the 30-day due window"

# 2. Old-model claims must not appear as current statements in public
#    surfaces (superseded files and history sections are exempt).
if grep -rn "Community edition (MIT" resources/js/ README.md 2>/dev/null; then
    err "stale MIT edition claim in a public surface"
fi
if grep -rn "Pro — planned\|not yet sold\|proprietary draft license" resources/js/pages/ src/ 2>/dev/null; then
    err "stale paid-edition claim in a public surface"
fi

# 3. Generated artifacts carry the unified license and FAQ, and the
#    community artifact never carries the proprietary draft.
if [ -d dist/early-access ]; then
    tar -tzf dist/early-access/laravel-rust-saas-kit-community-*.tar.gz 2>/dev/null | grep -q "LICENSE$" \
        || err "community artifact is missing LICENSE"
    tar -tzf dist/early-access/laravel-rust-saas-kit-community-*.tar.gz 2>/dev/null | grep -q "COMMERCIAL-LICENSE-FAQ.md" \
        || err "community artifact is missing the licensing FAQ"
    if tar -tzf dist/early-access/laravel-rust-saas-kit-community-*.tar.gz 2>/dev/null | grep -q "LICENSE-PRO-DRAFT"; then
        err "community artifact still ships the proprietary draft"
    fi
fi

if [ "$FAIL" -eq 0 ]; then
    echo "Licensing audit: OK (clause consistent, no stale claims, artifacts carry LICENSE + FAQ)"
fi
exit $FAIL
