# MegaFetch — Lot 1-bis (qualification / corrections)

Statut: travail local, non publié. Commit final lot 1-bis: voir `git log -1`.

## Périmètre
Corrections et qualification du lot 1 uniquement. Aucune fonctionnalité lot 2-4.

## Corrections appliquées (retour SubQ/Muse)
1. **Unsafe/statvfs (point 1)** — justification détaillée ajoutée dans le code.
   - But: taille/espace libre du FS du périmètre courant sans sous-processus.
   - Alternative sûre: aucune API std stable pour statvfs/statfs; /proc ne fournit pas ces tailles.
   - Périmètre: 1 appel FFI `statvfs(3)`, pointeurs valides (`CString` NUL-terminé, buffer local zéro-initialisé).
   - ABI: `struct statvfs` Linux (champs c_ulong/u64) vérifié par usage sur aarch64 Linux glibc (cet environnement). **Non revendiqué portable hors Linux ciblé (bionic/musl/32-bit: layout potentiellement différent).**
   - Maintien soumis à validation explicite de Rom.
2. **Repli uname(2) (point 7)** — ajouté pour noyau/hostname quand procfs refusé (cas observé en PRoot).
   - Même classe FFI/unsafe, justification écrite dans le code, maintien soumis à validation explicite de Rom.
   - ABI: `struct utsname` Linux 6×65 octets (Linux glibc/musl aarch64/x86_64). Non revendiqué hors Linux ciblé.
   - gethostname non ajouté séparément: `uname().nodename` couvre le besoin; absence de gethostname justifiée par redondance.
3. **CPU périmètre (point 2)** — différence cpuinfo/affinité traitée comme **différence de périmètre**, pas un conflit. `cpu.cores_visible` = CPU autorisés par affinité (périmètre processus), avec limite mentionnant le comptage cpuinfo. Test permanent ajouté.
4. **Robustesse (point 5)** — tests entrées malformées/tronquées/volumineuses, neutralisation séquences de contrôle terminal (C0/DEL/ESC) dans rendus terminal/AI, JSON valide UTF-8/structure équilibrée, allowlist fail-closed vérifiée sur JSON/terminal/AI.
5. **Mesures (point 3)** — voir section mesures.

## Mesures brutes (cet environnement)
Environnement observé (auto-rapporté): Linux aarch64, Debian GNU/Linux 13 (trixie) sous PRoot (interception ptrace), /proc/sys/kernel/* illisible (Permission denied) — replis uname(2) actifs.

Binaire release (`cargo build --release`, stripped, LTO, panic=abort):
- Taille: 592224 octets
- SHA-256: `e2fab1f9dcfc3c23f7f132e9af052885994bdc394bc473a1adf6c26afa5323c9`
- `file`: ELF 64-bit LSB pie executable, ARM aarch64, dynamically linked, for GNU/Linux 3.7.0, stripped
- `ldd`: linux-vdso, `/usr/local/lib/libfastpath.so` (spécifique environnement), `libgcc_s.so.1`, `libc.so.6`, `ld-linux-aarch64.so.1`
- Aucune indépendance vis-à-vis de libc revendiquée.

Exécutions (5 runs, `megafetch --json`, release):
- `sobriety.exec_time_us` (collecte, horloge monotone dans le processus): `1947, 1716, 1793, 1780, 1750` (médiane 1780 µs, pire 1947 µs)
- `wall_us` total process (Python subprocess, inclut startup+render+stdio): `27248, 4788, 4642, 4726, 4936` (1er run plus froid; runs suivants ~4.6-4.9 ms)
- `sobriety.rss_kib` (VmRSS instantané /proc/self/status): `1740` KiB constant sur les 5 runs
- `sobriety.subprocess_count`: `0` sur les 5 runs
- RSS max (getrusage RUSAGE_CHILDREN, Python, KiB Linux): `9696` KiB — **limite méthode**: mesure côté parent Python, sémantique maxrss enfants cumulative/plateforme; non équivalente au pic RSS autonome du binaire. VmRSS instantané = 1740 KiB.

Vérification sous-processus:
- Preuve structurelle: `grep` ne trouve `Command` que dans commentaires de preuve (aucun `std::process::Command` dans le chemin de collecte).
- Preuve runtime indépendante (strace execve): **non exécutée** (strace absent dans cet environnement). Limite rapportée.

## Qualification matérielle (point 4)
- Aarch64 Debian PRoot (cet environnement): exécuté (smoke + mesures + tests).
- Termux: non exécuté ici.
- Debian UML: non exécuté ici.
- Debian x86-64 i7-860: non exécuté ici.
Aucune validation non exécutée n'est revendiquée.

## Limites connues
- Binaire lié dynamiquement à libc/libgcc_s (+ libfastpath.so spécifique env).
- 2 FFI unsafe (statvfs, uname) — justification écrite, maintien soumis à validation explicite de Rom.
- ABI struct statvfs/utsname: vérifié Linux aarch64/x86_64 glibc; pas revendiqué pour bionic/musl/32-bit.
- RSS max autonome non mesuré par outil externe indépendant (strace/time absents); VmRSS instantané seulement.
- Collecte/rendu: temps collecte mesuré en interne; temps rendu non isolé par compteur interne (approximation wall-collect inclut startup).
- Pas de replis gethostname séparé (uname nodename suffit) ni sethostname.
- Détection PRoot: indices env/proc/maps; TracerPid seul ignoré (faible).

## Commandes qualification (lot 1-bis)
- `cargo fmt --all -- --check` : OK
- `cargo clippy --workspace --all-targets -- -D warnings` : OK
- `cargo test --workspace` : OK (25 tests: 5 unit core + 13 integration core + 7 integration cli)
- `cargo test --workspace --release` : OK
- `cargo build --release` : OK

## Lot 1-ter (correctif ciblé, audit Muse)

Arbitrage Rom: maintien unsafe validé sous gardes ABI strictes.

- **Non-UTF8 env**: `std::env::vars_os()` + conversion lossy explicite (U+FFFD), test permanent (`non_utf8_env_does_not_panic`).
- **Gardes ABI**: `statvfs` et `uname` activés uniquement sur `target_os=linux`, `target_pointer_width=64`, `aarch64|x86_64`; sinon repli `None` => champ `INCONNU` motivé. Assertions taille struct compile-time (`UtsName=390`, `Statvfs=112`). Android/bionic non prouvé => non activé (target_os android != linux).
- **Lectures bornées**: plafond 256 KiB par lecture (`MAX_READ_BYTES`), marqueur de troncature ajouté au contenu lu ; test `bounded_read_truncates_large_file`.
- **Autosobriété**: `collect_time_us` (nom exact, collecte uniquement), `render_time_us` (rendu, mesuré en 2 passes CLI), `rss_kib` (VmRSS instantané), `rss_hwm_kib` (VmHWM pic). Limites documentées dans les notes.
- **Renommage**: `cpu.cores_visible` -> `cpu.affinity_allowed_count` (schéma 1 non publié). `--redact` avertit sur nom de champ inconnu (stderr). Utilisateur fallback étiqueté `euid:<n>`.
- **Parent/historique**: le commit lot 1 est `0376c70` (hash réel git) ; un rapport intermédiaire avait cité `1efc79a` par erreur de transcription — corrigé ici.

Mesures et hash finaux: voir rapport de livraison lot 1-ter.

## Lot 1-quater (réserves mineures)

- **Troncature structurée**: `read_to_string_meta()` retourne `{text, truncated}` sans marqueur dans le contenu. `truncation_limit()` ajoute `lecture plafonnée à 256 KiB (truncated=true)` dans la provenance du champ concerné. Aucune valeur observée ne contient le marqueur. Tests: `bounded_read_truncation_is_structured_not_in_value`, `bounded_read_truncates_large_file` (nom conservé, corps corrigé).
- **A/B collecte (même session, alterné, warmup 2, 10 runs chacun)**:
  - `5868472` (lot 1-bis): collect_us median=`2399`, min=`2334`, max=`2873` (all=`2334,2335,2384,2394,2404,2425,2873,2411,2399,2340`)
  - `a8d9fdf`/1-quater candidat: collect_us median=`2111`, min=`2013`, max=`2215` (all=`2178,2059,2215,2073,2143,2013,2078,2111,2066,2127`), render_us ~`42-46`
  - Conclusion: pas de régression démontrée sur A/B alterné ; la mesure 10,5 ms rapportée au lot 1-ter était une variance d'environnement/session (pas reproductible en A/B). Aucune optimisation appliquée.
- **Qualification Termux/UML/i7-860**: toujours non exécutée.

## Lot 1-sexies (bloquants E-01 à E-06)

- **E-01 troncature** : `ReadText { text, truncated }` ; en cas de troncature, le texte est
  coupé au dernier `\n` inclus (jamais de ligne inachevée) ; `truncated` propagé à tous les
  champs issus de la lecture (total/available mémoire, affinité + compteur, modèle CPU,
  uptime, os-release, /proc/sys/kernel/*) et agrégé dans `envelope.limitations`.
  Tests aux offsets exacts autour de `MAX_READ_BYTES` (meminfo, status CPU, os-release, noyau).
- **E-02 cgroup** : résolution montage/hiérarchie via `/proc/self/mountinfo` +
  `/proc/self/cgroup` (parse `splitn(3, ':')`, ancêtres visibles jusqu'au point de montage,
  minimum des `memory.max` finis). États explicites : `limited`, `unlimited`, `unreadable`,
  `not_mounted`, `outside_visible_hierarchy`, `absent`. `memory.high` = limite souple
  séparée. Fixtures hiérarchiques parent/enfant + états.
- **E-03 terminal** : `context.terminal_type` (DÉCLARÉ, env) séparé de `context.tty_path`
  (LU, fd 0/1/2) ; pseudo-conflit TERM sans tty supprimé ; vrai conflit tty = état
  `conflit` explicite (jamais `INCONNU` pour deux valeurs connues). Porte 0 amendée + schéma.
- **E-04 graphe** : toutes les couches détectées = nœuds typés (aucune élection),
  détections exposées dans `Report` et les 3 rendus ; imbrications seulement si prouvées ;
  `Host`, noyau hôte, noyau UML, `VisibilityBoundary` distincts ; linéarisation BFS
  déterministe (arêtes triées), jamais l'ordre d'insertion. Cas UML+Termux et
  PRoot+conteneur+Termux testés.
- **E-05 provenance/niveaux** : niveau d'arête = minimum des nœuds reliés ; provenance issue
  de l'observation réelle (`syscall:uname` en repli) ; env seule = DÉCLARÉ (PRoot, Termux,
  conteneur ; `container=0` rejeté) ; signature UML précise (plus de `contains("uml")`) ;
  indice fort non écrasé par une détection déclarée ; cwd en échec = INCONNU motivé ;
  source réelle `/usr/lib/os-release` ; provenance exacte du scope disque.
- **E-06 périmètre Android** : README + porte 0 amendée : lot 1 = Linux GNU (dont Debian
  sous PRoot Termux) ; Termux natif Bionic = sous-lot de qualification ultérieur, FFI
  désactivées par gardes ABI, champs `INCONNU` motivés, aucune activation par analogie,
  aucune validation Termux revendiquée.

Compteurs : 57 tests (11 CLI intégration + 8 core unitaires + 38 core intégration),
debug et release. Les 32 tests antérieurs sont conservés (corps adaptés uniquement quand
le mandat change la sémantique : conflit explicite, UML comme noyau, cgroup via mountinfo).

## Lot 1-septies (reliquats E-01/E-02/E-04)

- **E-01** : tout champ INCONNU ou repli conserve les limites de la lecture qui l'a produit.
  Cas couverts par tests dédiés : `cpu.model` introuvable après cpuinfo tronqué, `cpu.affinity`
  après status tronqué, branche inconnue d'uptime, hostname et shell via lecture méta
  (`read_to_string_trim_meta`) au lieu de la lecture simple. Un INCONNU après troncature
  n'est plus indistinguable d'un champ absent.
- **E-02** : erreur de lecture de mountinfo = `unreadable` (jamais `not_mounted`) ;
  cgroup2 monté sans entrée `0::` = `unreadable` explicite sans repli v1 silencieux ;
  `missing` exploité dans les limites finales ; `absent` distinct de `not_mounted` ;
  plusieurs montages cgroup2 essayés jusqu'à racine compatible (sinon
  `outside_visible_hierarchy` motivé listant les candidats). Fixtures ajoutées :
  mountinfo illisible, `0::` absent, montages multiples, hiérarchie partielle.
- **E-04** : les nœuds SSH/CI sont désormais présents dans le parcours terminal
  (forêt : racines secondaires déterministes, plus d'exclusion silencieuse) ;
  couches sœurs sans imbrication prouvée = aucune arête inventée (test) ;
  UML détecté par hostfs seul = niveau DÉCLARÉ et libellé « faux positif possible ».

Compteurs : 66 tests (11 CLI + 8 core unitaires + 47 core intégration), debug et release.
Les 57 tests du lot 1-sexies sont conservés.

## Lot 1-septies-bis (reliquats E-01/E-02)

- **E-01 hostname** : en conflit procfs/$HOSTNAME, le candidat procfs et la provenance du champ
  portent `truncated=true` ; le repli uname après lecture procfs tronquée sans valeur conserve
  aussi cette limite. Tests permanents sur les deux branches.
- **E-02 hiérarchie partielle** : une observation partielle (au moins un ancêtre lu, au moins un
  manquant) donne `state=partial`, valeur INCONNU : jamais `unlimited`, jamais le minimum visible
  présenté comme limite effective certaine ; observations partielles conservées en provenance.
  Même règle pour `soft_fields` (memory.high), qui n'ignore plus `chain.missing`.
  Une absence totale de lecture reste `absent` (distinct de `not_mounted` et de `partial`).
  L'attente du test de hiérarchie partielle a été revue en conséquence ; tests hard et soft ajoutés.

Compteurs : 69 tests (11 CLI + 8 core unitaires + 50 core intégration), debug et release.
Les 66 tests du lot 1-septies sont conservés (une attente de test revue comme autorisé).
