#!/usr/bin/env python3
"""Validation JSON Schema (Draft 2020-12) pour MegaFetch.

Validateur indépendant du produit. Usage:
  python3 ci/validate_schema.py --schema docs/schema-v1.schema.json --document out.json
  python3 ci/validate_schema.py --schema docs/schema-v1.schema.json --document bad.json --expect-invalid
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator


def load_json(path: str) -> object:
    return json.loads(Path(path).read_text(encoding="utf-8"))


def _error_sort_key(err: object) -> tuple[tuple[str, str], ...]:
    # Clé homogène : jamais de comparaison str/int sur des chemins mixtes.
    path = getattr(err, "absolute_path", ())
    return tuple((type(part).__name__, str(part)) for part in path)


def main() -> int:
    p = argparse.ArgumentParser()
    p.add_argument("--schema", required=True)
    p.add_argument("--document", required=True)
    p.add_argument("--expect-invalid", action="store_true")
    args = p.parse_args()

    from importlib.metadata import version

    print(f"jsonschema_version={version('jsonschema')}")
    print("draft=Draft2020-12")

    schema = load_json(args.schema)
    doc = load_json(args.document)

    # Valide le schéma lui-même contre la méta-norme Draft 2020-12.
    Draft202012Validator.check_schema(schema)
    print("schema_meta: OK")

    fc = Draft202012Validator.FORMAT_CHECKER
    available_formats = sorted(getattr(fc, "checkers", {}).keys())
    print(f"format_checker=enabled available={available_formats}")

    validator = Draft202012Validator(schema, format_checker=fc)
    errors = sorted(validator.iter_errors(doc), key=_error_sort_key)

    if args.expect_invalid:
        if not errors:
            print("RESULT: UNEXPECTEDLY_VALID")
            return 1
        print(f"RESULT: INVALID ({len(errors)} error(s))")
        for err in errors[:10]:
            path = ".".join(str(x) for x in err.absolute_path) or "<root>"
            print(f" - {path}: {err.message}")
        return 0

    if errors:
        print(f"RESULT: INVALID ({len(errors)} error(s))")
        for err in errors[:20]:
            path = ".".join(str(x) for x in err.absolute_path) or "<root>"
            print(f" - {path}: {err.message}")
        return 1

    print("RESULT: VALID")
    return 0


if __name__ == "__main__":
    sys.exit(main())
