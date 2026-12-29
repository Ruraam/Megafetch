# MegaFetch — Schéma JSON 1 / JSON Schema 1

Statut: schéma 1 (lot 1). Non publié comme contrat stable externe avant lots suivants.

## Rendu / Output

`megafetch --json` émet un objet JSON avec un ordre de champs stable (sérialisation manuelle, ordre fixe).
La sortie n'est pas globalement déterministe à entrée système identique : des champs varient selon la collecte
(`collect_time_us`, `render_time_us`, `rss_*`, horodatage/fraîcheur, valeurs observées). À rapport identique,
les rendus JSON/terminal/AI sont stables (même entrée => même sortie de rendu).

## Structure (FR)

- `envelope` (objet) — reproductibilité
  - `megafetch_version` (string)
  - `schema_version` (number, =1)
  - `probes` (array d'objets `{name, version, state, detail}`)
    - `state` : `"utilisée" | "désactivée" | "illisible"` — état observé de la sonde pendant la collecte.
      `utilisée` = sonde réellement tentée avec au moins une source exploitable (contenu non vide/valide) ;
      `désactivée` = capacité non tentée car garde ABI (FFI Linux 64-bit aarch64/x86_64 uniquement) ;
      `illisible` = sonde tentée mais lecture/appel en échec, contenu vide/invalide/inexploitable ou
      absence totale de donnée exploitable. Une lecture réussie mais vide ou malformée ne suffit pas
      à marquer `utilisée`.
    - `detail` : motif factuel (source lue, champs exploitables, garde ABI ou erreur).
    - L'inventaire décrit les sondes du chemin de collecte avec leur état observé ;
      les replis conditionnels `uname-kernel` et `uname-hostname` n'apparaissent que
      s'ils sont tentés ou bloqués par une garde ABI. Aucune sonde n'est annoncée
      `utilisée` sans tentative observée et source exploitable ; une garde ABI non activée
      est `désactivée`, une lecture en échec ou inexploitable est `illisible`.
    - `procfs-kernel` décrit uniquement la lecture procfs (`/proc/sys/kernel/*`) : une garde ABI
      sur le repli `uname(2)` ne modifie pas son état ; le repli est suivi séparément par
      `uname-kernel` (et `uname-hostname`) uniquement lorsqu'il est évalué.
    - `statvfs-disk` n'apparaît pas dans l'inventaire si le préalable `getcwd` échoue : aucun appel
      `statvfs(3)` n'est alors tenté. Quand elle est inscrite, `désactivée` signifie garde ABI sans
      appel et `illisible` signifie appel `statvfs(3)` effectivement tenté puis en échec.
    - `strat-detect` est `utilisée` pour une détection positive ou une détection négative observée
      (lectures non vides réussies ou variables d'environnement pertinentes observées) ; sans
      aucune donnée exploitable, elle est `illisible`.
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

## Alias / compatibilité

- Clés JSON : noms stables du schéma (`kernel.architecture`, `memory.*`, `system.os_name`, ...).
- Clés AI (mode `--ai`) : compatibilité conservée ; certains noms sont des alias historiques :
  `system.os` (= `system.os_name`), `kernel.arch` (= `kernel.architecture`), `mem.*` (= `memory.*`).
  Les champs `system.os_version`, `system.os_id`, `kernel.version`, `mem.*_source`, `disk.scope_path`, `disk.source`
  sont également émis en AI quand autorisés.
- Quand l'enveloppe est masquée (`--redact` sans `envelope`), l'en-tête version/schéma et la notice de rédaction (`redaction: active ...` / `redaction=allowlist-fail-closed count=N`) sont omis des rendus terminal/AI.

## JSON Schema

Un schéma machine lisible est fourni : `docs/schema-v1.schema.json` (JSON Schema, draft 2020-12).

Contrat du schéma (draft 2020-12) :
- Les sections racines (`envelope`, `system`, `kernel`, `cpu`, `memory`, `disk`, `uptime`, `context`, `graph`, `detections`, `conflicts`, `visibility_boundary`, `sobriety`) restent optionnelles.
- Les feuilles d'une section (`system.*`, `kernel.*`, ...) peuvent être absentes lorsqu'elles sont masquées par `--redact` (ex. `kernel` avec seulement `release`).
- Une section, lorsqu'elle est présente, doit contenir au moins une propriété (`minProperties: 1`).
- Quand l'enveloppe est présente et `redaction.active` est faux (sortie sans redaction), chaque section présente doit contenir toutes ses feuilles (required conditionnel via `if`/`then`).
- Les contraintes de types et la `required` interne des champs (`value`, `level`, `state`, `provenance`) sont conservées.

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

- JSON object with stable field ordering (manual serialization), schema version 1.
- Same report input => same rendered output; values depending on runtime measurement (timings/RSS/freshness) may vary across collections.
- Every observed field carries `value|null`, proof `level`, and `provenance` (source/method/freshness/limits).
- Conflicts are explicit objects (no silent arbitration). A scope/perimeter difference is not a conflict.
- Graph is the full stratigraphic graph; default terminal view is the linearized path.
- `--redact` is fail-closed allowlist: only explicitly named fields are emitted.
- `sobriety` reports self-measured cost (collect time, render time, subprocess count, VmRSS/VmHWM, binary size).
- `state` is explicit: a conflict is never encoded as unknown.
- Bounded reads never expose a partial line; truncation lives in provenance limits, never in values.
- Platform scope of lot 1: Linux GNU (including Debian under PRoot in Termux, and UML). Native Termux/Bionic is a later qualification sub-lot: ABI-guarded FFI stays disabled there and affected fields are UNKNOWN with a reason.
