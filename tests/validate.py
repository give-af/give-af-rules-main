#!/usr/bin/env python3
"""CI checks for the rules repo:
1. every rules/**/*.json validates against schema/rules.schema.json
2. registry.json is well-formed and every entry's path exists
3. every rules/**/*.json is listed in the registry (no orphans)
"""
import json
import sys
from pathlib import Path

import jsonschema

ROOT = Path(__file__).resolve().parent.parent
failures = []


def fail(msg):
    failures.append(msg)
    print(f"FAIL: {msg}")


schema = json.loads((ROOT / "schema" / "rules.schema.json").read_text())
validator = jsonschema.Draft202012Validator(schema)

rules_files = sorted((ROOT / "rules").rglob("*.json"))
if not rules_files:
    fail("no rules files found under rules/")
for f in rules_files:
    doc = json.loads(f.read_text())
    for err in validator.iter_errors(doc):
        fail(f"{f.relative_to(ROOT)}: schema violation: {err.message}")

registry = json.loads((ROOT / "registry.json").read_text())
if registry.get("version") != 1:
    fail(f"registry.json: unsupported version {registry.get('version')!r}")
registered = set()
for entry in registry.get("rulesets", []):
    for key in ("name", "game", "path", "version"):
        if key not in entry:
            fail(f"registry entry missing key {key!r}: {entry}")
    path = ROOT / entry["path"]
    if not path.is_file():
        fail(f"registry entry {entry.get('name')!r}: path does not exist: {entry['path']}")
    else:
        registered.add(str(path.relative_to(ROOT)))

for f in rules_files:
    rel = str(f.relative_to(ROOT))
    if rel not in registered:
        fail(f"rules file not listed in registry.json: {rel}")

if failures:
    print(f"\n{len(failures)} validation failure(s)")
    sys.exit(1)
print(f"OK: {len(rules_files)} rules file(s) valid, registry consistent ({len(registered)} entries)")
