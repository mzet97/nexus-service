#!/usr/bin/env python3
"""Require every cargo-audit ignore to have a current owner-approved record."""

from __future__ import annotations

import datetime as dt
import pathlib
import sys
import tomllib


ROOT = pathlib.Path(__file__).resolve().parent.parent
AUDIT_CONFIG = ROOT / ".cargo" / "audit.toml"
EXCEPTIONS_FILE = ROOT / ".security-advisories.toml"
MAX_EXCEPTION_DAYS = 90


def _date(value: str, field: str, advisory: str) -> dt.date:
    try:
        return dt.date.fromisoformat(value)
    except (TypeError, ValueError) as error:
        raise ValueError(f"{advisory}: {field} must be an ISO date") from error


def validate(audit: dict, ledger: dict, today: dt.date) -> list[str]:
    ignored = set(audit.get("advisories", {}).get("ignore", []))
    entries = ledger.get("exceptions", [])
    ids = [entry.get("id") for entry in entries]
    errors: list[str] = []

    if len(ids) != len(set(ids)):
        errors.append("security exception ledger contains duplicate advisory IDs")

    recorded = set(ids)
    for advisory in sorted(ignored - recorded):
        errors.append(f"{advisory}: cargo-audit ignore has no exception record")
    for advisory in sorted(recorded - ignored):
        errors.append(f"{advisory}: exception record is not present in cargo-audit ignore list")

    for entry in entries:
        advisory = entry.get("id", "unknown advisory")
        for field in ("owner", "approved_by", "rationale", "mitigation"):
            if not isinstance(entry.get(field), str) or not entry[field].strip():
                errors.append(f"{advisory}: {field} is required before the exception can pass")

        try:
            approved_at = _date(entry.get("approved_at"), "approved_at", advisory)
            expires_at = _date(entry.get("expires_at"), "expires_at", advisory)
        except ValueError as error:
            errors.append(str(error))
            continue

        if approved_at > today:
            errors.append(f"{advisory}: approval date is in the future")
        if expires_at <= today:
            errors.append(f"{advisory}: exception expired on {expires_at.isoformat()}")
        if expires_at - approved_at > dt.timedelta(days=MAX_EXCEPTION_DAYS):
            errors.append(f"{advisory}: exception must expire within {MAX_EXCEPTION_DAYS} days of approval")

    return errors


def main() -> int:
    try:
        audit = (
            tomllib.loads(AUDIT_CONFIG.read_text())
            if AUDIT_CONFIG.exists()
            else {"advisories": {"ignore": []}}
        )
        ledger = tomllib.loads(EXCEPTIONS_FILE.read_text())
        errors = validate(audit, ledger, dt.datetime.now(dt.timezone.utc).date())
    except (OSError, tomllib.TOMLDecodeError) as error:
        print(f"security exception check: {error}", file=sys.stderr)
        return 2

    if errors:
        print("Security advisory exceptions require owner approval:", file=sys.stderr)
        for error in errors:
            print(f"- {error}", file=sys.stderr)
        return 1

    print("Security advisory exception check passed.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
