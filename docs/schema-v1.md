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
- `disk`
  - `scope_path`, `total_bytes`, `free_bytes`, `source` : champs
- `uptime`
  - `seconds` : champ
- `context`
  - `user`, `hostname`, `shell`, `terminal` : champs
- `graph` (objet)
  - `nodes[]` : `{id, kind, label, details[{key,value}]}`
  - `edges[]` : `{from, to, kind, level, provenance}`
- `conflicts[]` : `{field, candidates[], note}`
  - candidat: `{value, level, source, method, freshness, limits[]}`
- `visibility_boundary` : `{label, reason}`
- `sobriety` : `{collect_time_us, render_time_us|null, subprocess_count, rss_kib|null, rss_hwm_kib|null, binary_bytes|null, notes[]}`

## Champ / Field

Chaque champ observé:
- `value`: valeur typée ou `null`
- `level`: `"MESURÉ" | "LU" | "DÉCLARÉ" | "INCONNU"`
- `provenance`: `{source, method, freshness, limits[]}`

## EN summary

- Deterministic JSON object, schema version 1.
- Every observed field carries `value|null`, proof `level`, and `provenance` (source/method/freshness/limits).
- Conflicts are explicit objects (no silent arbitration). A scope/perimeter difference is not a conflict.
- Graph is the full stratigraphic graph; default terminal view is the linearized path.
- `--redact` is fail-closed allowlist: only explicitly named fields are emitted.
- `sobriety` reports self-measured cost (collect time, render time, subprocess count, VmRSS/VmHWM, binary size).
