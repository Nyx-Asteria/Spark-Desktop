#!/usr/bin/env python3
"""Generate the legacy inline catalog from authoritative community manifests."""
import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LIMIT = 2 * 1024 * 1024
IDENTITY = re.compile(r"https://github\.com/([A-Za-z0-9_.-]+)/([A-Za-z0-9_.-]+)", re.I)

def render():
    paths = sorted((ROOT / "Repositories").glob("*/*/Spark-Manifest.json"))
    if not 1 <= len(paths) <= 256:
        raise ValueError("Invalid community manifest count")
    repositories, seen = [], set()
    total = 0
    for path in paths:
        if path.resolve() != path or not path.is_file():
            raise ValueError(f"Unsafe manifest path: {path}")
        data = path.read_bytes()
        total += len(data)
        if total > LIMIT:
            raise ValueError("Community manifests exceed byte limit")
        item = json.loads(data)
        if item.get("schemaVersion") != 1 or any(k in item for k in ("kind", "repositories", "manifestReferences", "manifestIncludes")):
            raise ValueError(f"Expected individual schema-1 manifest: {path}")
        match = IDENTITY.fullmatch(item.get("repository", ""))
        identity = "/".join(match.groups()).lower() if match else ""
        expected = "/".join(path.relative_to(ROOT).parts[1:3]).lower()
        if not identity or identity != expected or identity in seen:
            raise ValueError(f"Invalid or duplicate repository identity: {path}")
        seen.add(identity)
        # Keep additive metadata readable by newer clients at the legacy URL.
        # Individual authors must retain only safe schema-1 distribution rules.
        # SPARK 1.0 treats every unmapped sibling in a mapped repository as
        # a fatal repository-wide mapping error. Keep such editions in the
        # full modular catalog only. Preserve wholly catalog-only repositories.
        mapped = {package for rule in item.get("distribution", []) for package in rule.get("packages", [])}
        if mapped:
            item["packages"] = [p for p in item["packages"] if p["id"] in mapped]
        repositories.append(item)
    output = json.dumps({"schemaVersion": 1, "kind": "spark-repositories", "repositories": repositories}, ensure_ascii=False, indent=2) + "\n"
    if len(output.encode("utf-8")) > LIMIT:
        raise ValueError("Generated catalog exceeds legacy input limit")
    return output

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    target = ROOT / "Spark-Repositories.json"
    output = render()
    if args.check:
        if not target.exists() or target.read_bytes() != output.encode("utf-8"):
            raise SystemExit("Legacy catalog is stale; run python3 tools/generate_catalog.py")
    else:
        target.write_bytes(output.encode("utf-8"))

if __name__ == "__main__":
    main()
