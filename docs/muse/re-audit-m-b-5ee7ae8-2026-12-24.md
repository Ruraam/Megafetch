# Ré-audit Muse — lot M-B sur code poussé (2026-12-24)

Le ré-audit via muse-cli côté SubQ était bloqué (aucun cookie
`hatch_sess`, muse-cli non authentifié) ; Muse a donc audité
directement le code poussé, sans passer par muse-cli.

## État vérifié

- `feat/lot1-core` @ `5ee7ae8133627c77640e2f7544ac9c21ba5dfe87`
  (`fix(lot1-mb): redaction/rendus/schema (M-01 M-03 M-10)`), parent
  `df87393`, main `2492e0a` inchangé, aucun tag.
- Diff `df87393..5ee7ae8` : exactement les 8 fichiers annoncés
  (main.rs, render/ai.rs, render/json.rs, render/terminal.rs,
  tests/render.rs, redact.rs, docs/schema-v1.md,
  docs/schema-v1.schema.json nouveau), +1410/−97.

## Reproduit par Muse (clone frais du commit)

- `cargo test --workspace` : **89 passed, 0 failed** (5+6+16+11+51),
  compteurs identiques au rapport SubQ.
- Sortie réelle `--json --redact=kernel.release,sobriety,envelope`
  validée contre `docs/schema-v1.schema.json` (jsonschema) : **OK**,
  le contrat B « compatible rédaction partielle » tient sur la sortie
  réelle, provenance masquée, aucune fuite de chemin/valeur dans
  l'échantillon.
- Cas négatifs rejetés par le schéma : `{"system":{}}` et
  `{"schema":1}`.

## Verdict Muse

GO clôture M-B côté Muse : périmètre M-01/M-03/M-10 exact, tests
reproduits, contrat M-10 prouvé sur sortie réelle. Réserves connues
inchangées (documentées dans le contrôle final). Clôture formelle et
suite (M-C, fusion éventuelle) sur décision de Rom ; ré-audit ChatGPT
sur le même commit recommandé par la doctrine d'audit croisé.
