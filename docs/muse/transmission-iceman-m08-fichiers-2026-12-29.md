# MegaFetch M-08 — transmission Iceman des 3 fichiers, relayée par Rom le 2026-12-29

Provenance : contenu intégral des 3 fichiers non commités M-08,
affiché par Iceman sur demande Muse après la revue ChatGPT
(`revue-chatgpt-m08-2026-12-29.md`), relayé par Rom, transcrit
sans modification ci-dessous. Contrôle Muse : le SHA-256 de la
fixture recalculé depuis le contenu transcrit correspond
exactement à celui annoncé (`9aa0d39b…`), 4 lignes.

---

**Aucun fichier modifié pendant cette transmission.**

### 1) `.github/workflows/ci.yml`
- Chemin : `.github/workflows/ci.yml`
- Lignes : `64`
- SHA-256 : `45bd6d15f8d5048902219e24410a872136cc93e2fd2693ee2adf8b258b6ba439`

```yaml
name: CI

on:
  push:
  pull_request:

permissions:
  contents: read

jobs:
  checks:
    name: fmt / clippy / tests / schema
    runs-on: ubuntu-latest
    env:
      CARGO_TERM_COLOR: always
    steps:
      - name: Checkout
        uses: actions/checkout@v4

      - name: Rust toolchain (pinned)
        uses: dtolnay/rust-toolchain@1.85.0
        with:
          components: rustfmt, clippy

      - name: Format check
        run: cargo fmt --all -- --check

      - name: Clippy (deny warnings)
        run: cargo clippy --workspace --all-targets -- -D warnings

      - name: Tests (debug)
        run: cargo test --workspace

      - name: Tests (release)
        run: cargo test --workspace --release

      - name: Setup Python (for schema validation)
        uses: actions/setup-python@v5
        with:
          python-version: "3.12"

      - name: Install JSON Schema validator (pinned, Draft 2020-12)
        run: |
          python -m pip install --disable-pip-version-check             "attrs==26.1.0"             "jsonschema-specifications==2025.9.1"             "referencing==0.37.0"             "rpds-py==2026.12.2"             "jsonschema==4.23.0"

      - name: Build debug binary for schema validation
        run: cargo build -p megafetch-cli

      - name: Schema validation - full JSON output
        run: |
          set -euo pipefail
          ./target/debug/megafetch --json > /tmp/megafetch-full.json
          python ci/validate_schema.py --schema docs/schema-v1.schema.json --document /tmp/megafetch-full.json

      - name: Schema validation - partially redacted output (envelope kept, masked fields absent)
        run: |
          set -euo pipefail
          ./target/debug/megafetch --json --redact envelope,system.os_name,kernel.name > /tmp/megafetch-redacted.json
          python ci/validate_schema.py --schema docs/schema-v1.schema.json --document /tmp/megafetch-redacted.json

      - name: Schema validation - negative test (invalid document rejected)
        run: |
          set -euo pipefail
          python ci/validate_schema.py --schema docs/schema-v1.schema.json --document ci/fixtures/invalid_document.json --expect-invalid
```

### 2) `ci/validate_schema.py`
- Chemin : `ci/validate_schema.py`
- Lignes : `66`
- SHA-256 : `f997ebdeca2682a66b14f6e24399377272050245dc9409f266d49e880bac6600`

```python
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

    validator = Draft202012Validator(schema)
    errors = sorted(validator.iter_errors(doc), key=lambda e: list(e.absolute_path))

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
```

### 3) `ci/fixtures/invalid_document.json`
- Chemin : `ci/fixtures/invalid_document.json`
- Lignes : `4`
- SHA-256 : `9aa0d39b31ffce6fbed88fe26e335256892f4a1120aed66f32b1c7cd706a04e2`

```json
{
  "envelope": "not-an-object",
  "__invalid__": true
}
```

### `git status --short`
```
?? .github/
?? ci/
```

### Confirmation
- Aucun fichier suivi modifié.
- Rien de stagé.
- HEAD toujours `6bffaf0` (`6bffaf02ccd8bf3fcce4518298fec6da143b5366`, branche `feat/lot1-core`).
- `main` intacte `2492e0a` (`docs: dépôt documentaire créé, aucun code`).

Arrêt : en attente de transmission/revue ChatGPT et décision de Rom.
