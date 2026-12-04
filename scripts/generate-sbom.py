#!/usr/bin/env python3
"""Generates a CycloneDX SBOM from Cargo.lock + package-lock.json."""
import json, pathlib, re, sys

root = pathlib.Path(__file__).resolve().parent.parent
components = []

cargo_lock = (root / "Cargo.lock").read_text()
for block in re.findall(r"\[\[package\]\]\n(.*?)(?=\n\[\[|\Z)", cargo_lock, re.S):
    name = re.search(r'name = "([^"]+)"', block)
    version = re.search(r'version = "([^"]+)"', block)
    if name and version:
        components.append({
            "type": "library", "name": name.group(1), "version": version.group(1),
            "purl": f"pkg:cargo/{name.group(1)}@{version.group(1)}",
        })

lock = json.loads((root / "package-lock.json").read_text())
for path, info in lock.get("packages", {}).items():
    if not path or "version" not in info:
        continue
    name = path.split("node_modules/")[-1]
    components.append({
        "type": "library", "name": name, "version": info["version"],
        "purl": f"pkg:npm/{name}@{info['version']}",
    })

sbom = {
    "bomFormat": "CycloneDX", "specVersion": "1.5", "version": 1,
    "metadata": {"component": {"type": "application", "name": "laravel-rust-saas-kit"}},
    "components": sorted(components, key=lambda c: c["purl"]),
}
out = root / "sbom.json"
out.write_text(json.dumps(sbom, indent=2) + "\n")
print(f"Wrote {out} with {len(components)} components")
