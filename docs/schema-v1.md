# MegaFetch — Schéma JSON 1 / JSON Schema 1

Statut: schéma 1 (lot 1). Non publié comme contrat stable externe avant lots suivants.

## Rendu / Output

`megafetch --json` émet un objet JSON déterministe (ordre stable, même entrée => même sortie).

## Structure (FR)

- `envelope` (objet) — reproductibilité
  - `megafetch_version` (string)
  - `schema_version` (number, =1)
  - `probes` (array d'objets `{name, version}`)
  - `measurement_conditions` (array string)
  - `limitations` (array string)
  - `redaction` (objet `{active, mode, allowed_fields[]}`)
- `system` (objet, si autorisé par redact)
  - `os_name`, `os_version`, `os_id` : champs
- `kernel`
  - `name`, `release`, `version`, `architecture` : champs
- `cpu`
  - `model`, `affinity_allowed_count`, `affinity` : champs
- `memory`
  - `total_kib`, `available_kib`, `scope_limit_kib`, `scope_limit_source` : champs
  - `soft_limit_kib`, `soft_limit_source` : limite souple (`memory.high`) séparée
  - `scope_limit_source` et `soft_limit_source` portent un état explicite (même espace d'états) : `state=limited|unlimited|unreadable|not_mounted|outside_visible_hierarchy|absent|partial`
  - Compatibilité (additif) : l'ajout de `partial` élargit l'énumération du schéma ; cette valeur est déjà émise par le code lot 1 pour une hiérarchie cgroup partiellement observable. La sémantique des autres états est inchangée.
- `disk`
  - `scope_path`, `total_bytes`, `free_bytes`, `source` : champs
- `uptime`
  - `seconds` : champ
- `context`
  - `user`, `hostname`, `shell` : champs
  - `terminal_type` (DÉCLARÉ : TERM/TERM_PROGRAM/COLORTERM), `tty_path` (LU : fd 0/1/2) : champs séparés
- `graph` (objet)
  - `nodes[]` : `{id, kind, label, level, details[{key,value}]}`
  - `edges[]` : `{from, to, kind, level, provenance}` ; `level` = minimum des niveaux reliés
- `detections[]` : `{name, level, indices[], false_positives[]}` (aucune élection exclusive)
- `conflicts[]` : `{field, candidates[], note}`
  - candidat: `{value, level, source, method, freshness, limits[]}`
- `visibility_boundary` : `{label, reason}`
- `sobriety` : `{collect_time_us, render_time_us|null, subprocess_count, rss_kib|null, rss_hwm_kib|null, binary_bytes|null, notes[]}`

## Champ / Field

Chaque champ observé:
- `value`: valeur typée ou `null`
- `level`: `"MESURÉ" | "LU" | "DÉCLARÉ" | "INCONNU"`
- `state`: `"connu" | "inconnu" | "conflit"` — un conflit n'est jamais représenté comme `INCONNU`
- `provenance`: `{source, method, freshness, limits[]}` (une lecture tronquée porte
  `truncated=true` et le plafond dans `limits`, jamais dans la valeur)

## Règles normatives

- Conflit : `state="conflit"`, `value=null`, `level` = minimum des niveaux candidats,
  objet `conflicts[]` associé ; aucun arbitrage silencieux.
- Différence de périmètre ≠ conflit (ex. RAM hôte vs limite cgroup, cpuinfo vs affinité).
- `os-release` (distribution) et `uname` (noyau) ne sont jamais un conflit.
- Variable d'environnement seule = DÉCLARÉ, jamais LU.
- Toute détection de niveau faible reste DÉCLARÉE ou INCONNUE, jamais MESURÉE.

## EN summary

- Deterministic JSON object, schema version 1.
- Every observed field carries `value|null`, proof `level`, and `provenance` (source/method/freshness/limits).
- Conflicts are explicit objects (no silent arbitration). A scope/perimeter difference is not a conflict.
- Graph is the full stratigraphic graph; default terminal view is the linearized path.
- `--redact` is fail-closed allowlist: only explicitly named fields are emitted.
- `sobriety` reports self-measured cost (collect time, render time, subprocess count, VmRSS/VmHWM, binary size).
- `state` is explicit: a conflict is never encoded as unknown.
- Bounded reads never expose a partial line; truncation lives in provenance limits, never in values.
- Platform scope of lot 1: Linux GNU (including Debian under PRoot in Termux, and UML). Native Termux/Bionic is a later qualification sub-lot: ABI-guarded FFI stays disabled there and affected fields are UNKNOWN with a reason.
