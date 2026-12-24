# Lot de finition M-B — M-03 / M-10 (rapport SubQ transcrit, 2026-12-24)

Aucune modification hors des deux corrections. Aucun commit, push, merge, tag, release.

## État Git

- Initial (avant ce lot) : branche `feat/lot1-core`, HEAD `df87393fd1631c51fa4c0c78af7863384809e0a7`, 7 fichiers modifiés + `docs/schema-v1.schema.json` non suivi (lot M-B en attente de validation).
- Final : identique (même base, mêmes fichiers, plus les edits de ce lot).

## Liste exacte des fichiers modifiés / non suivis

Modifiés (`git diff --name-only`) :
- `crates/megafetch-cli/src/render/terminal.rs` (M-03)
- `crates/megafetch-cli/src/render/ai.rs` (M-03)
- `crates/megafetch-cli/tests/render.rs` (tests M-03)
- `docs/schema-v1.md` (note doc alignée)
- `docs/schema-v1.schema.json` (non suivi, M-10)

Fichiers déjà modifiés par le lot M-B (inchangés par ce lot) :
- `crates/megafetch-core/src/redact.rs`, `crates/megafetch-cli/src/main.rs`, `crates/megafetch-cli/src/render/json.rs`, `crates/megafetch-core/src/redact.rs`, `crates/megafetch-cli/src/render/ai.rs`, `crates/megafetch-cli/src/render/terminal.rs`, `crates/megafetch-cli/tests/render.rs`, `docs/schema-v1.md`.

Non suivi : `docs/schema-v1.schema.json` (doit être ajouté au commit si une validation suit).

## Correction 1 — M-03 : notice de rédaction alignée sur le masquage de l'enveloppe

Avant : les notices étaient affichées dès que `report.envelope.redaction.active` (c'est-à-dire dès qu'un `--redact` était actif), même quand `envelope` était masquée.

Modifications :
- `crates/megafetch-cli/src/render/terminal.rs:372` : `if report.envelope.redaction.active` → `if is_allowed(allowlist, F::ENVELOPE) && report.envelope.redaction.active`
- `crates/megafetch-cli/src/render/ai.rs:277` : même condition.
- `docs/schema-v1.md:55` : la phrase décrivant l'effet d'un `envelope` masqué mentionne désormais aussi la notice de rédaction.

Affichage préservé quand l'enveloppe est autorisée (condition conservée : `redaction.active` doit aussi être vrai).

Preuves (commande, binaire reconstruit) :
- `--redact=kernel.release` (terminal) → `Release: ...` et **plus de** `redaction: active (allowlist fail-closed, 1 champs autorisés)`.
- `--redact=envelope` (terminal) → en-tête `MegaFetch 0.1.0 (schéma 1)` + `redaction: active (allowlist fail-closed, 1 champs autorisés)`.
- `--ai --budget 4000 --redact=kernel.release` → plus de `redaction=allowlist-fail-closed count=1`.
- `--ai --budget 4000 --redact=envelope` → `megafetch schema=1 v=0.1.0` + `redaction=allowlist-fail-closed count=1`.

## Correction 2 — M-10 : `required` manquants dans `$defs`

`docs/schema-v1.schema.json` : ajout de `"required"` dans les 7 `$defs` (listes exactes = les noms de `properties` de chaque déf) :
- `system` : `os_name, os_version, os_id`
- `kernel` : `name, release, version, architecture`
- `cpu` : `model, affinity_allowed_count, affinity`
- `memory` : `total_kib, available_kib, scope_limit_kib, scope_limit_source, soft_limit_kib, soft_limit_source`
- `disk` : `scope_path, total_bytes, free_bytes, source`
- `uptime` : `seconds`
- `context` : `user, hostname, shell, terminal_type, tty_path`

Les sous-champs (`string_field`, `u64_field`) exigeaient déjà `value, level, state, provenance`. Le niveau racine n'a **pas** de `required` (sections optionnelles). `$schema` reste `https://json-schema.org/draft/2020-12/schema`.

Vérifié par script Python : pour les 7 `$defs`, `set(required) == set(properties)` ; racine sans `required`.

## Tests ajoutés (`crates/megafetch-cli/tests/render.rs`)

- `redaction_notice_present_when_envelope_allowed` — allowlist `[envelope]` : notice terminal (`redaction: active (allowlist fail-closed, 1 champs autorisés)`) et AI (`redaction=allowlist-fail-closed count=1`) présentes, et en-têtes `MegaFetch` / `megafetch schema=` présents.
- `redaction_notice_omitted_when_envelope_masked` — allowlist `[kernel.release]` : notices terminal/AI absentes, en-têtes aussi absents.

## Résultats de validation

1. `cargo fmt --all -- --check` → **OK** (aucune différence).
2. `cargo test --workspace` → **89 passed, 0 failed** :
   - cli lib : 5 passed
   - cli bin : 6 passed
   - cli render (`tests/render.rs`, dont les 2 nouveaux) : 16 passed
   - core lib : 11 passed
   - core lot1 : 51 passed
   (0 doctests)
3. `cargo clippy --workspace --all-targets -- -D warnings` → **OK** (no warnings).
4. Ajv v8 draft 2020-12 (`node /tmp/opencode/schema_check2.cjs <f>`) :

   Commande : `node /tmp/opencode/schema_check2.cjs /tmp/opencode/<f>` ; script : `/tmp/opencode/schema_check2.cjs` (compile `Ajv2020({allErrors:true,strict:false})` sur `/tmp/opencode/Megafetch/docs/schema-v1.schema.json`).

   | Fichier | VALID |
   |---|---|
   | `/tmp/opencode/mb_real3.json` (réelle complète, régénérée par `./target/debug/megafetch --json`) | true |
   | `/tmp/opencode/mb_partial.json` (partielle : envelope+kernel+sobriety, sections complètes) | true |
   | `/tmp/opencode/mb_redacted3.json` (`{}`, sortie expurgée via `--json --redact=`) | true |
   | `/tmp/opencode/mb_envonly.json` (`--json --redact=envelope`) | true |
   | `/tmp/opencode/mb_nulls.json` (valeurs null) | true |
   | `/tmp/opencode/schema_case_system_empty.json` (`{"system":{}}`) | false (required os_name/os_version/os_id manquants) |
   | `/tmp/opencode/schema_case_missing_os_name.json` (mb_real sans `system.os_name`) | false (required os_name manquant) |
   | `/tmp/opencode/mb_bad.json` (`sobriety.collect_time_us` en string) | false (type) |
   | `/tmp/opencode/mb_subset2.json` (sortie redactée avec `kernel` incomplet : seulement `release`) | false (kernel manque name/version/architecture) |

   Également : `python3 -m json.tool docs/schema-v1.schema.json` → OK (schéma JSON valide), `$schema` = draft 2020-12.

## Réserves restantes (à arbitrer séparément)

1. **Sorties redactées partielles au niveau des champs** : un `--redact` qui n'autorise qu'une partie des feuilles d'une section (ex. `--redact=kernel.release,sobriety,envelope`) produit un `kernel` contenant seulement `release`; le schéma (required sur `kernel`) la rejette. Les sorties complètes / partielles par section / expurgées restent valides.
2. Aucune réserve M-01/M-03 subsisterait après ce lot (notice alignée), sauf celles déjà signalées précédemment (opt-out explicite via `unredacted()`, absence de test dédié à `with_render_time_unknown()`, limites du scrub imbriqué quand structures autorisées).
