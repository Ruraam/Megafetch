# Rapports de livraison — MegaFetch lot 1

> Export verbatim, le 2026-12-24, des rapports publiés dans la session OpenCode « Lot 1 stratigraphique de MegaFetch », à la demande de Rom (push sur GitHub). Aucun contenu nouveau : textes repris tels quels, dans l’ordre chronologique, avec leur date d’émission. Le lot 1-quater compte deux rapports (premier essai puis remplacement « 4 hauts »), conservés tous les deux.

## 2026-12-23 17:28 — GO reçu (Rom, 2026-12-23). Lot 1 exécuté localement (1A→1E), aucun push/fusion/tag/release/publication.

**GO reçu (Rom, 2026-12-23). Lot 1 exécuté localement (1A→1E), aucun push/fusion/tag/release/publication.**

- Référence lue : `Ruraam/Megafetch` (main, porte 0 gelée, commit `2492e0a`).
- Travail local : `/tmp/opencode/Megafetch`, branche `feat/lot1-core` (depuis `main`).
- Commit local : `1efc79a` `feat(lot1): cœur stratigraphique MegaFetch` (28 fichiers, +4389). Rien n’a été poussé.

**Livré (périmètre lot 1 uniquement)**
- **1A Modèle** : `Field<T>` (valeur|null, niveau `MESURÉ/LU/DÉCLARÉ/INCONNU`, source/méthode/fraîcheur/limites), `Conflict` (candidats + sources/fraîcheur/limites, aucun arbitrage), graphe nœuds/arêtes typées avec provenance, frontière explicite `au-delà : non observable depuis ce processus`, enveloppe (version, schéma 1, sondes+versions, conditions, limites, état de rédaction, aucun identifiant machine).
- **1B Sondes** : lecture directe `/proc`, `/sys`, env, `statvfs` (disque) ; racine procfs/sysfs injectable (`Roots::from_root`). 0 sous-processus en collecte standard (preuve structurelle : aucune utilisation de `std::process::Command` hors commentaires ; vérifié par grep).
- **1C Stratigraphie** : détections `natif`, `conteneur`, `PRoot` (interception ptrace), `UML`, `Termux`, `SSH`, `CI` avec indices + faux positifs connus ; indice faible seul (ex. `TracerPid` seul) ne suffit pas à affirmer PRoot ; natif = `DÉCLARÉ` (« aucun indice… »). Chemin linéarisé par défaut, graphe complet en JSON.
- **1D Rendus** : terminal sobre/ASCII (pas d’animation, `NO_COLOR`/`TERM=dumb` respectés), `--json` (schéma 1, ordre déterministe, graphe+conflits+enveloppe), `--ai --budget N` (borné, marque `[TRONQUÉ: budget atteint]`, mêmes niveaux), `--redact` allowlist fail-closed (champ non listé jamais émis). Autosobriété affichée dans chaque rendu (temps, sous-processus, RSS, taille binaire).
- **1E Qualification** (tout vert) :
  - `cargo fmt --all -- --check` OK
  - `cargo clippy --workspace --all-targets -- -D warnings` OK
  - `cargo test --workspace` OK (19 tests : 4 unit + 11 core fixtures + 4 cli)
  - `cargo test --workspace --release` OK
  - `cargo build --release` OK

**Preuves/exigences vérifiées**
- Zéro dépendance Cargo externe : `cargo tree -e normal --workspace` → `megafetch-cli -> megafetch-core` uniquement.
- Zéro sous-processus en collecte standard : aucun `Command` dans le code (seulement mentions en commentaires de preuve) ; `sobriety.subprocess_count=0`.
- `unsafe` (unique, justifié par écrit dans le code) : 2 blocs FFI `statvfs` dans `crates/megafetch-core/src/probe/disk.rs` (lecture taille/libre FS sans sous-processus ; alternative std inexistante ; pointeurs valides CString+buffer local). Aucun autre `unsafe`.
- Dépendances liées (binaire réel, mesuré) : `ldd target/release/megafetch` → `linux-vdso`, `libfastpath.so` (spécifique environnement), `libgcc_s.so.1`, `libc.so.6`, `ld-linux-aarch64.so.1` (dynamiquement lié). Aucune indépendance vis-à-vis de libc revendiquée.
- Contradictions/périmètres : hostname `/proc` vs `$HOSTNAME` → conflit rapporté (test) ; os-release (distribution) vs uname/procfs noyau → jamais conflit (test) ; limite cgroup mémoire ≠ RAM totale → pas un conflit (test). Frontière de visibilité présente (test). Champ absent = `INCONNU` avec raison (test). JSON déterministe (test). Détections fixtures natif/PRoot/UML/Termux/conteneur (tests). `--redact` fail-closed (test core + test JSON : champs non listés absents).

**Mesures brutes (non maquillées, machine d’exécution actuelle : aarch64, Debian PRoot observé par l’outil)**
- Méthode : 5 exécutions `./target/release/megafetch --json`, valeurs `sobriety.*` auto-mesurées (horloge monotone autour de `collect()`, VmRSS `/proc/self/status`, taille du binaire via `current_exe()`).
- `exec_time_us` (5 runs) : `5474, 2128, 2984, 2390, 2903` → médiane `2903 us` (2,90 ms), pire `5474 us` (5,47 ms).
- `rss_kib` : `1676–1680 KiB` (≈1,64 Mio).
- `subprocess_count` : `0, 0, 0, 0, 0`.
- `binary_bytes` : `592224` (592 Ko, release stripped/LTO).
- Cibles 5 ms / 1 Mio RSS / 0 sous-processus : **sous-processus = 0 atteint** ; **temps médian sous 5 ms, pire légèrement au-dessus (5,47 ms)** ; **RSS au-dessus de 1 Mio** sur cette machine. Écarts rapportés tels quels (objectifs non prioritaires sur l’exactitude).

**Smoke réel (cette machine, exemple de dégradation honnête)** : PRoot détecté (indices env), conflit CPU `cpuinfo=10` vs affinité `Cpus_allowed_list=9` (1 cœur visible) rapporté sans arbitrage, noyau/hostname illisibles en lecture procfs → `INCONNU` avec raison « Permission denied / indisponible », frontière visible.

**Hors périmètre respecté** : aucun lot 2–4, aucun réseau/télémétrie, aucune publication. Validation explicite de Rom requise avant toute action de push/fusion/tag/release.
## 2026-12-23 17:56 — Lot 1-bis exécuté localement (corrections/qualification uniquement). Aucun push/fusion/tag/release/publication.

**Lot 1-bis exécuté localement (corrections/qualification uniquement). Aucun push/fusion/tag/release/publication.**

- Dépôt local : `/tmp/opencode/Megafetch` (branche `feat/lot1-core`, depuis `main`).
- Commits locaux : `1efc79a` (lot 1 initial) + `5868472` (lot 1-bis, commit final).
- Archive audit (commit final lot 1-bis) : `/tmp/opencode/megafetch-lot1bis-5868472.tar.gz` (SHA-256 du binaire release dans le rapport).

## Réponses point par point

1. **Unsafe / statvfs (validation Rom requise)**
   - 2 blocs `unsafe` FFI dans `crates/megafetch-core/src/probe/disk.rs` (`statvfs`) : maintien **soumis à validation explicite de Rom** (non validé par moi).
   - Justification écrite dans le code : pas d’API std stable pour taille/espace FS ; /proc ne fournit pas ces valeurs ; 1 appel `statvfs(3)`, pointeurs valides (CString NUL, buffer local zéro-initialisé) ; aucune écriture hors buffer.
   - Alternatives sûres examinées : lecture /proc/sys/block (taille device, pas espace libre), parsing sortie commande (interdit : sous-processus), crate externe (interdit). Aucune alternative sûre équivalente sans FFI trouvée pour *total+libre* du FS courant.
   - ABI : struct `statvfs` Linux (`c_ulong`/`u64`) conforme au cas Linux aarch64/x86_64 glibc observé. **Risque ABI réel** sur bionic/musl/32-bit (layout différent possible) → non revendiqué portable hors Linux ciblé. Pas de preuve d’exécution x86-64/i7-860 ici.
   - Ajout lot 1-bis : repli `uname(2)` (2 blocs `unsafe`) dans `crates/megafetch-core/src/probe/os.rs` pour noyau/hostname quand procfs refusé (point 7). Même classe FFI ; justification écrite ; **maintien aussi soumis à validation explicite de Rom**. ABI `utsname` Linux 6×65 octets (Linux ciblé).

2. **Périmètre CPU (corrigé)**
   - `cpu.cores_visible` = CPU autorisés par affinité du processus (`Cpus_allowed_list`, LU). `/proc/cpuinfo` = CPU exposés (périmètre système visible) rapportés en limite.
   - Différence cpuinfo/affinité = **différence de périmètre, pas un conflit** (plus de conflit généré).
   - Test permanent ajouté : `cpuinfo_vs_affinity_is_perimeter_difference_not_conflict` + test fixture `cpu_perimeter_difference_not_conflict_fixture`.

3. **Autosobriété / mesures (brutes)**
   - Méthode collecte : `sobriety.exec_time_us` = horloge monotone autour de `collect()` (interne). `rss_kib` = VmRSS lu depuis `/proc/self/status` (instantané, pas pic). `subprocess_count=0` par conception (aucun `std::process::Command` dans le code ; vérifié par `grep` → seulement commentaires).
   - Vérification indépendante sous-processus : **strace absent** dans cet environnement (`execve` non vérifié par strace). Limite rapportée.
   - Binaire release (stripped, LTO, panic=abort) : `592224` octets, SHA-256 `e2fab1f9dcfc3c23f7f132e9af052885994bdc394bc473a1adf6c26afa5323c9`, ELF aarch64 dynamiquement lié. `ldd`: linux-vdso, `/usr/local/lib/libfastpath.so` (spécifique env), `libgcc_s.so.1`, `libc.so.6`, `ld-linux-aarch64.so.1`. Aucune indépendance libc revendiquée.
   - 5 runs `--json` (release, même machine) :
     - `collect_us` (interne) : `1947, 1716, 1793, 1780, 1750` — médiane `1780 us` (1,78 ms), pire `1947 us`.
     - `wall_us` total process (Python subprocess, inclut startup+render+stdio) : `27248, 4788, 4642, 4726, 4936` (1er run plus froid, suivants ~4,6–4,9 ms).
     - `rss_kib` instantané : `1740` constant. `subprocess_count` : `0`.
   - RSS max (méthode indépendante tentée) : `getrusage(RUSAGE_CHILDREN)` Python = `9696 KiB` (maxrss enfants, sémantique cumulative/plateforme) — **limite** : non équivalent au pic RSS autonome du binaire ; VmRSS instantané reste la mesure fiable rapportée.
   - Démarrages froid/chaud : approximation seulement (1er run plus lent) ; pas de purge caches (non autorisée/pertinente ici).

4. **Qualification matérielle**
   - Exécuté : aarch64 Debian sous PRoot (cet environnement) — smoke + tests + mesures.
   - Non exécuté : Termux, Debian UML, Debian x86-64 i7-860. **Aucune validation non exécutée revendiquée.**

5. **Robustesse (tests ajoutés, 19 existants conservés)**
   - Entrées malformées/tronquées/volumineuses : test `malformed_and_truncated_inputs_do_not_panic` (meminfo/cpuinfo/os-release/uptime/status malformés, version volumineuse 256 KiB) — pas de panic.
   - Neutralisation séquences de contrôle terminal : `sanitize_text` (C0/DEL/ESC) appliqué aux rendus terminal/AI ; test `terminal_control_sequences_are_neutralized`.
   - JSON : échappement contrôle, test structure équilibrée + Unicode (`json_is_valid_unicode_and_parseable_structure`).
   - Allowlist confidentialité : test JSON + test tous rendus (`redact_allowlist_in_all_renders` : JSON/terminal/AI ne contiennent aucun champ non autorisé).

6. **Documentation**
   - Ajout `docs/lot1-bis-qualification.md` (mesures brutes, limites, ABI, statut qualification, commandes). README/porte 0 existants non modifiés (gelés/normatifs) ; schéma JSON 1 inchangé (documenté par enveloppe `schema_version=1` + rendu JSON déterministe).

7. **Replis système (corrigé/justifié)**
   - Noyau (`ostype/release/version`) : repli `uname(2)` si procfs illisible, provenance `syscall:uname` + limite mentionnant l’échec procfs. Testé en smoke réel sur cet env (procfs refusé → valeurs uname obtenues).
   - Hostname : repli `uname(2).nodename` si `/proc/sys/kernel/hostname` et `$HOSTNAME` absents/illisibles. `gethostname()` non ajouté (redondant avec `uname().nodename` sur Linux ciblé) — absence justifiée.
   - Aucun sous-processus, aucune dépendance externe. Niveau/provenance explicites.

8. **Rapport / audit — interfaces & choix non spécifiés tranchés (lot 1)**
   - `cpu.cores_visible` = affinité processus (périmètre processus), cpuinfo en limite (corrigé lot 1-bis).
   - `context.user` = `$USER/$LOGNAME` (DÉCLARÉ) avec euid en limite ; pas de résolution `/etc/passwd` (pas de FFI getpwuid).
   - `context.shell` = `$SHELL` (DÉCLARÉ) + comm parent en limite ; fallback comm parent si `$SHELL` absent.
   - `context.terminal` = `TERM/TERM_PROGRAM/COLORTERM` + tty réel `/proc/self/fd/0` ; conflit signalé seulement si `TERM` interactif déclaré mais stdin non-tty.
   - `disk.*` = `statvfs(cwd)` (MESURÉ), `f_bavail` pour libre (disponible utilisateur), `f_frsize||f_bsize`.
   - `memory.scope_limit_kib` = cgroup v2 `memory.max` puis v1 `memory.limit_in_bytes` (si < seuil “pas de limite”).
   - Détection PRoot : indices forts = `PROOT_*` env / référence proot dans maps ; `TracerPid!=0` seul ignoré (faible, risque débogueur).
   - Graphe : nœud `env:*` courant + `kernel` + `beyond` frontière ; contexte SSH/CI en nœuds service (DÉCLARÉ) ; partage noyau modélisé par `shares_kernel`/`runs_on`.
   - `--redact` : argument = liste CSV de noms de champs (`field_names` stables) ; omission = tout exclu pour ce champ. `envelope/sobriety/graph/conflicts/visibility_boundary` sont des champs nommés aussi.
   - JSON : objet déterministe, rendu manuel (pas de serde), échappement C0/quotes/backslash.
   - `--ai` : texte ligne `clé=valeur [NIVEAU]`, troncature honnête avec marqueur.
   - Sortie terminal : ASCII, couleur désactivée par défaut (sobre/NO_COLOR-safe).

## Commandes qualification (exécutées, lot 1-bis)
- `cargo fmt --all -- --check` : OK
- `cargo clippy --workspace --all-targets -- -D warnings` : OK
- `cargo test --workspace` : OK (25 tests : 5 unit core + 13 integration core + 7 integration cli ; 19 originaux conservés + 6 ajoutés)
- `cargo test --workspace --release` : OK
- `cargo build --release` : OK

## Limitations restantes (honnêtes)
- Unsafe FFI `statvfs` + `uname` : en attente de validation explicite Rom ; ABI non prouvée hors Linux aarch64/x86_64 glibc.
- Pas de vérification strace runtime (strace absent) ; preuve sous-processus = statique + compteur.
- RSS max autonome non établi par outil externe fiable ici (getrusage enfants Python ambigu) ; VmRSS instantané seulement.
- Temps rendu non isolé par compteur interne (approximation wall-collect).
- Pas de qualification Termux/UML/i7-860 exécutée.
- Détection hôte au-delà du périmètre impossible par conception (frontière explicite).

**Blocage demandé (respecté) :** maintien des blocs unsafe soumis à validation explicite de Rom avant toute consolidation/publication. Lots 2–4 hors périmètre. Aucune action de publication effectuée.
## 2026-12-23 18:32 — Lot 1-ter poussé (correctif ciblé, audit Muse). Aucune fusion/tag/release.

**Lot 1-ter poussé (correctif ciblé, audit Muse). Aucune fusion/tag/release.**

- Branche : `feat/lot1-core` (seule)
- Head local = head distant vérifié : `a8d9fdf8e222e022ea68f1e5490e49adb312cdf1` (`git ls-remote` confirmé)
- Historique : `a8d9fdf` (lot 1-ter) ← `5868472` (lot 1-bis) ← `0376c70` (lot 1) ← `2492e0a` (porte 0)

**Correction point 6 (traçabilité)**
- Le parent/commit lot 1 réel est `0376c70` (hash git). Le `1efc79a` cité dans un rapport intermédiaire était une erreur de transcription ; corrigé ici et dans `docs/lot1-bis-qualification.md`.
- Taille binaire aarch64 inchangée lot 1 → 1-bis → 1-ter : `592224` octets à chaque build release. Explication (observation, pas promesse) : binaire stripped+LTO+panic=abort déjà petit ; les ajouts (fallback uname, sanitize, bornes, compteurs) ont été absorbés par optimisation/l’alignement/sections, sans changement de taille de fichier. SHA-256 change à chaque build (binaire différent) : lot 1-ter `3053c23e47525ba6205d661b6d6ec08242804806fb6dac8868db3cf4816d1ae1`.

**Correctifs appliqués (lot 1-ter)**
1. **Non-UTF8 env (majeur, reproduit Muse)** : `std::env::vars_os()` + conversion lossy explicite (U+FFFD), plus de `vars()` panic. Test permanent `non_utf8_env_does_not_panic` (vecteur `\xff\xfe`).
2. **Unsafe gardes ABI strictes (arbitrage Rom validé sous gardes)** : 4 blocs FFI (`statvfs` + `uname`) activés uniquement sur `target_os="linux" && target_pointer_width="64" && (aarch64||x86_64)` ; hors garde => repli `None` → champ `INCONNU` motivé. Assertions compile-time `sizeof(UtsName)==390`, `sizeof(Statvfs)==112`. Android/bionic (Termux) non prouvé = non activé (target_os android ≠ linux), pas d’analogie.
3. **Lectures bornées** : plafond `256 KiB` par lecture (`MAX_READ_BYTES`), détection dépassement (+1 octet), marqueur `[TRONQUÉ: lecture plafonnée à 256 KiB]` ajouté. Test `bounded_read_truncates_large_file`.
4. **Autosobriété** : `collect_time_us` (nom exact, monotone autour de `collect()` uniquement), `render_time_us` (mesuré autour du rendu, 2 passes CLI pour l’inclure), `rss_kib` (VmRSS instantané), `rss_hwm_kib` (VmHWM pic, /proc/self/status). Notes/limites dans la sortie.
5. **Docs** : `docs/schema-v1.md` (JSON schéma 1 EN/FR), README synchronisé, qualification mise à jour.
6. **Mineurs** : `cpu.cores_visible` → `cpu.affinity_allowed_count` (schéma 1 non publié) ; `--redact` avertit sur nom de champ inconnu (stderr) ; fallback utilisateur étiqueté `euid:<n>`.

**5 commandes Cargo (résultats réels)**
- `cargo fmt --all -- --check` : OK (`FMT:OK`)
- `cargo clippy --workspace --all-targets -- -D warnings` : OK (`Finished dev`, `CLIPPY:OK`)
- `cargo test --workspace` : OK (`TEST:OK`) — 7 (cli integration) + 5 (core unit) + 15 (core integration) + 2×0 doctests = **27 tests passés, 0 échec** (les 25 existants conservés + 2 ajoutés lot 1-ter)
- `cargo test --workspace --release` : OK (`TESTREL:OK`) — mêmes compteurs (27 passés, 0 échec)
- `cargo build --release` : OK (`BUILDREL:OK`)

**Mesures brutes (release, aarch64 Linux, Debian PRoot, procfs noyau refusé → repli uname actif)**
- Binaire : `592224` octets, SHA-256 `3053c23e47525ba6205d661b6d6ec08242804806fb6dac8868db3cf4816d1ae1`, ELF aarch64 stripped LTO dynamiquement lié (`linux-vdso`, `libfastpath.so` env, `libgcc_s`, `libc.so.6`, `ld-linux-aarch64`). Aucune indépendance libc revendiquée.
- 5 runs `--json` (wall = process total Python subprocess, inclut startup+render+stdio ; collect/render = auto-mesure interne) :
  - run1: `wall_us=38424 collect_us=17727 render_us=201 rss_kib=1704 hwm_kib=2032 sub=0`
  - run2: `wall_us=26293 collect_us=11178 render_us=148 rss_kib=1704 hwm_kib=2032 sub=0`
  - run3: `wall_us=23824 collect_us=9787  render_us=178 rss_kib=1704 hwm_kib=2032 sub=0`
  - run4: `wall_us=25323 collect_us=10462 render_us=207 rss_kib=1704 hwm_kib=2028 sub=0`
  - run5: `wall_us=24215 collect_us=10145 render_us=186 rss_kib=1704 hwm_kib=2032 sub=0`
- Lecture : collecte médiane ~10462 us (10,5 ms), pire 17727 us ; rendu 148–207 us ; VmRSS 1704 KiB ; VmHWM 2028–2032 KiB ; subprocess 0. (Collecte plus lente qu’avant sur cet env ; variance/environnement + chemins fallback/lectures bornées possibles — non maquillé, exactitude prioritaire.)

**Limitations restantes**
- Unsafe FFI `statvfs`/`uname` : gardes ABI strictes en place, mais validation réelle seulement sur cet env aarch64 glibc/PRoot ; x86-64/i7-860, Termux/bionic, UML non qualifiés. Android/bionic désactivé par garde (repli INCONNU) jusqu’à preuve.
- Troncature lecture signalée par marqueur dans contenu (et plafond constant) ; pas encore un champ de provenance structuré “truncated=true” dédié.
- `render_time_us` mesuré en 2 passes (inclut le coût de rendu observé ; la 2e passe est le rendu final imprimé).
- Pas de vérification runtime strace (absent) — preuve sous-processus = statique + compteur.
- RSS pic = VmHWM (Linux procfs) ; pas de maxrss autonome externe fiable.
- Aucune fusion main / tag / release. Lots 2–4 hors périmètre. Ré-audit Muse du head `a8d9fdf` requis avant toute fusion.
## 2026-12-23 19:16 — Lot 1-quater poussé (réserves mineures). Aucune fusion/tag/release.

**Lot 1-quater poussé (réserves mineures). Aucune fusion/tag/release.**

- Branche : `feat/lot1-core` (seule)
- Head local = head distant vérifié : `b45d812f654f63af093981275f1b35de3e159332` (`git ls-remote` confirmé)
- Historique : `b45d812` (lot 1-quater) ← `a8d9fdf` (lot 1-ter) ← `5868472` (lot 1-bis) ← `0376c70` (lot 1) ← `2492e0a`

**1. Troncature structurée (corrigé)**
- `read_to_string_meta()` → `ReadText { text, truncated }` ; contenu lu **sans marqueur**. Marqueur supprimé des valeurs.
- Limite provenance structurée ajoutée sur champ concerné : `lecture plafonnée à 256 KiB (truncated=true)` (via `truncation_limit()`), propagée aux champs concernés (cpu model/affinité, mémoire total/dispo, uptime) quand lecture tronquée.
- Tests : `bounded_read_truncation_is_structured_not_in_value` (nouveau) + `bounded_read_truncates_large_file` (nom conservé du 1-ter, corps mis à jour pour exiger absence de marqueur + `truncated=true`). Les 27 tests existants avant 1-quater sont conservés (1 corps ajusté pour conformité point 1) ; total 28.

**2. A/B collecte (diagnostic, même session/env, alterné, warmup 2, 10 runs chacun, binaire release)**
- `5868472` (lot 1-bis) : `collect_us` median=`2399`, min=`2334`, max=`2873` (bruts: `2334,2335,2384,2394,2404,2425,2873,2411,2399,2340`) ; `render_us=None` (non instrumenté sur cette version) ; `rss_kib=1716..1720`.
- `b45d812` candidat (lot 1-quater) : `collect_us` median=`2111`, min=`2013`, max=`2215` (bruts: `2178,2059,2215,2073,2143,2013,2078,2111,2066,2127`) ; `render_us=42-46` ; `rss_kib=1688..1692` ; `hwm_kib=2260..2264`.
- **Conclusion** : aucune régression démontrée en A/B alterné (candidat légèrement plus rapide dans cette session). Les ~10,5 ms rapportés au lot 1-ter étaient une variance d’environnement/session non reproduite en A/B. Aucune optimisation appliquée.

**3. Documentation**
- `docs/lot1-bis-qualification.md` mis à jour (section 1-quater + A/B brut + conclusion). Limites Termux/UML/i7-860 inchangées (non exécutées).

**5 commandes Cargo (résultats réels)**
- `cargo fmt --all -- --check` : OK
- `cargo clippy --workspace --all-targets -- -D warnings` : OK (`Finished dev profile`)
- `cargo test --workspace` : OK — 7 (cli integration) + 5 (core unit) + 16 (core integration) + 2×0 doctests = **28 passés, 0 échec**
- `cargo test --workspace --release` : OK — **28 passés, 0 échec**
- `cargo build --release` : OK

**Limitations restantes (honnêtes)**
- Propagation `truncated=true` en provenance faite pour cpu/mémoire/uptime (lecteurs méta) ; autres sondes lisent encore via `read_to_string()` (contenu propre, sans marqueur) mais n’ajoutent pas la limite de troncature si un jour tronquées — à compléter si un champ concerné apparaît.
- Unsafe FFI `statvfs`/`uname` sous gardes ABI strictes ; validation réelle uniquement aarch64 glibc/PRoot cet env. x86-64 i7-860 / Termux-bionic / UML non exécutés.
- Pas de strace runtime (absent) ; preuve sous-processus statique + compteur.
- `render_time_us` mesuré en 2 passes (rendu final imprimé).
- RSS pic = VmHWM procfs (Linux) ; pas de maxrss autonome externe.
- Aucune fusion main / tag / release. Lots 2–4 hors périmètre. Ré-audit Muse du head `b45d812` puis clôture/fusion sur validation Rom.
## 2026-12-23 19:37 — Lot 1-quater (remplacement, 4 hauts uniquement) poussé sur `feat/lot1-core`. Aucune fusion/tag/release.

**Lot 1-quater (remplacement, 4 hauts uniquement) poussé sur `feat/lot1-core`. Aucune fusion/tag/release.**

- Head local = head distant vérifié : `05c95e21bfe5f07ec3cd7a66ae26583e0671b5cc` (`git ls-remote` confirmé)
- Base : `b45d812...` → `05c95e2`

**Correctifs (4 hauts) + non-régression**
- **F-01 (panic `--ai --budget 8`, UTF-8)** : troncature bornée sur frontière `is_char_boundary` (contenu + marqueur), plus aucun `truncate`/slice non sûr ; troncature signalée quand elle a lieu (marqueur, avec repli préfixe sûr si budget minuscule). Test `ai_budget_small_no_panic_and_bounded` (budgets 0..=64).
- **F-02 (panic argv non-UTF-8)** : `std::env::args_os()` + conversion lossy explicite (U+FFFD) ; aucun panic. Test `non_utf8_arg_no_panic` (binaire réel, arg `0xff 0xfe` → exit code 2, pas de signal).
- **F-05 (fuites `--redact`)** : `scrub_report()` appliqué avant rendu quand redact actif. Champs non autorisés → valeur/provenance vidées. Champs autorisés → valeur/niveau conservés, **provenance masquée** (évite fuite chemins/valeurs). Conflits filtrés aux champs autorisés + candidats/source/méthode/limites masqués. Graphe : si non autorisé vidé ; si autorisé labels/details/provenance scrubés (pas de valeurs embarquées). Enveloppe en mode redact : conditions/limitations/sondes scrubées. Test `redact_no_leak_graph_conflict_provenance` (cwd secret, hostname/TERM divergents, allowlist partielle ; vérifie JSON+terminal+AI sans fuite).
- **F-08 (lecture non bornée `/proc/self/exe`)** : `File::open` + lecture bornée à 64 octets max (en-tête ELF), plus de `std::fs::read` du binaire entier. Test `elf_header_read_bounded_f08` (faux exe 1 MiB avec en-tête valide).

**Hors périmètre respecté (réserve, non touché)** : F-03, F-04, F-06, F-07, F-09..F-35, troncature structurée, diagnostic collecte PRoot.

**5 commandes Cargo (résultats réels)**
- `cargo fmt --all -- --check` : OK
- `cargo clippy --workspace --all-targets -- -D warnings` : OK (`Finished dev profile`)
- `cargo test --workspace` : OK — 10 (cli integration) + 5 (core unit) + 17 (core integration) + 2×0 doctests = **32 passés, 0 échec**
- `cargo test --workspace --release` : OK — **32 passés, 0 échec**
- `cargo build --release` : OK

*(27 tests existants avant ce round conservés ; +5 non-régressions ajoutés : F-01, F-02, F-05, F-08, + le test de troncature structuré déjà présent au head précédent.)*

**Limitations restantes (honnêtes)**
- `--redact` sûr mais agressif : provenance des champs autorisés masquée (valeurs conservées) ; labels/détails de graphe scrubés même si graph autorisé (évite fuite, réduit lisibilité).
- F-03/F-04/F-06/F-07/F-09..F-35 et troncature structurée/diagnostic PRoot toujours en réserve.
- Unsafe FFI `statvfs`/`uname` sous gardes ABI strictes (validation réelle aarch64 glibc/PRoot uniquement).
- Pas de strace runtime (absent) ; preuve sous-processus statique + compteur.
- Termux/UML/i7-860 non exécutés.
- Aucune fusion main / tag / release. Ré-audit Muse du head `05c95e2` requis avant clôture/fusion.
## 2026-12-23 19:49 — Lot 1-quinquies (partiel) poussé sur `feat/lot1-core` — traitement incomplet du mandat F-03..F-35. Aucune fusion/tag/release.

**Lot 1-quinquies (partiel) poussé sur `feat/lot1-core` — traitement incomplet du mandat F-03..F-35. Aucune fusion/tag/release.**

- Head local = head distant vérifié : `753f5eeac89b4d0d50766010222bda1923228dad`
- Base : `05c95e2` (4 hauts) → `753f5ee`

**Faits (correctifs appliqués dans cette passe)**
- **F-03** : sortie stdout via `Write` (lock + `write_all`/`flush`, erreurs ignorées) — plus de panique EPIPE sur `print!`.
- **F-04** : arithmétique cpuset en `checked_add/checked_sub` (overflow => `None`).
- **F-11** : détection tty sur fd `0/1/2` (pas stdin seul) ; source provenance mise à jour.
- **F-16** : repli `MemAvailable -> MemFree` signalé en méthode + limite (`MemAvailable absent, repli sur MemFree (moins précis)`).
- **F-17** : `CI=false/0/no/""` ignoré (pas de faux positif CI).
- **F-22** : `Level` sans `Ord/PartialOrd` dérivé ; `rank()` explicite ajouté.
- **F-29** : neutralisation bidi/format (`U+202A..U+202E`, `U+2066..U+2069`, `U+2028/U+2029`) dans `sanitize_text`.
- Déjà au head précédent (conservés) : F-01, F-02, F-05, F-08.

**5 commandes Cargo (résultats réels, ce head)**
- `cargo fmt --all -- --check` : OK
- `cargo clippy --workspace --all-targets -- -D warnings` : OK
- `cargo test --workspace` : OK — 10 (cli) + 5 (core unit) + 17 (core integration) = **32 passés, 0 échec**
- `cargo test --workspace --release` : OK — **32 passés, 0 échec**
- `cargo build --release` : OK

**Non fait / restant (à traiter — mandat incomplet)**
- F-06 avertissement `--redact` inconnu “véridique” (avertissement existe, à valider/ajuster), F-07 en-têtes/avis rédaction cohérents avec allowlist.
- F-09/F-10 double rendu / temps de collecte honnêtes (double passe déjà présente pour render_time ; à revoir selon définition exacte attendue).
- F-12 niveaux de preuve env-seul = DÉCLARÉ jamais LU (PRoot/Termux).
- F-13 graphe multi-couches co-détectées + détections exposées dans le rapport.
- F-14 cgroup ancêtres `memory.max` + `splitn(3,':')`.
- F-15 provenance os-release réelle en repli `/usr/lib`.
- F-18 clé `processor` exacte.
- F-19 détection PRoot ciblée (libproot/.proot/loader), pas sous-chaîne libre.
- F-20 conflit hostname / F-21 repli cwd : choix à corriger ou documenter dans schéma/provenance.
- F-23/F-24 Android/Termux (pas d’activation FFI Bionic par analogie ; cpuinfo aarch64 Android/propriétés système — fixtures ou limite documentée).
- F-25/F-26 tous champs allowlistés rendus terminal/IA (ou retirés de l’allowlist documentée).
- F-27 troncature IA toujours signalée (cas marqueur > budget restant à durcir selon attente), F-28 `--json + --ai` = erreur.
- F-30 tests portables `std::env::temp_dir()` (plus de `/tmp` en dur), F-31 couverture zones corrigées.
- F-32 inventaire sondes conditionnel, F-33 docs/README/porte-0 §3/compteurs synchronisés.
- F-34 code mort retiré/justifié, F-35 invariants/lectures répétées nettoyés.

**Limites/risques**
- Couverture F-03..F-35 partielle ; non-régressions permanentes ajoutées seulement pour F-01/F-02/F-05/F-08 (et existants). Les correctifs de cette passe n’ont pas tous un test dédié.
- `--redact` reste agressif (provenance masquée sur champs autorisés) mais sans fuite.
- Validation Termux/UML/i7-860 non exécutée. Aucune fusion/tag/release. Ré-audit Muse requis.
## 2026-12-23 20:37 — Lot 1-sexies (bloquants E-01 à E-06) poussé sur `feat/lot1-core`. Aucune fusion/tag/release.

**Lot 1-sexies (bloquants E-01 à E-06) poussé sur `feat/lot1-core`. Aucune fusion/tag/release.**

- Head local = head distant vérifié : `37ec5b8ab9f760ecd2a197a14298efef27f5026f` (`git ls-remote` confirmé)
- Historique : `37ec5b8` (1-sexies) ← `753f5ee` ← `05c95e2` ← `b45d812` ← `a8d9fdf` ← `5868472` ← `0376c70` ← `2492e0a`

**Correctifs E-01 à E-06**
- **E-01** : lecture bornée → `ReadText { text, truncated }` ; si tronquée, coupe au dernier `\n` inclus (aucune ligne inachevée parsée) ; `truncated` propagé à tous les champs (dont `total_kib` et `affinity_allowed_count`) et agrégé dans `envelope.limitations`. Tests aux offsets exacts autour de `MAX_READ_BYTES` (meminfo, status CPU, os-release, `/proc/sys/kernel/osrelease`).
- **E-02** : résolution cgroup via `/proc/self/mountinfo` (racine de montage réelle, échappements `\040`) + `/proc/self/cgroup` (`splitn(3, ':')`) ; ancêtres visibles jusqu'au point de montage ; minimum des `memory.max` finis ; états explicites `limited|unlimited|unreadable|not_mounted|outside_visible_hierarchy|absent` ; `memory.high` = limite souple séparée (`soft_limit_kib/source`). Fixtures hiérarchiques parent/enfant + chaque état.
- **E-03** : `context.terminal_type` (DÉCLARÉ, TERM/TERM_PROGRAM/COLORTERM) séparé de `context.tty_path` (LU, fd 0/1/2) ; pseudo-conflit TERM sans tty supprimé ; vrai conflit (fds vers ttys différents) = état `conflit` explicite dans le modèle et le JSON, plus jamais `INCONNU` pour deux valeurs connues ; porte 0 amendée + schéma.
- **E-04** : toutes les couches détectées deviennent des nœuds typés (plus d’élection par priorité), détections exposées dans `Report` et les 3 rendus ; imbrications ajoutées seulement si prouvées ; `Host`, noyau hôte, noyau UML, `VisibilityBoundary` distincts ; linéarisation par parcours BFS explicite, arêtes triées (jamais l’ordre d’insertion). Cas UML+Termux et PRoot+conteneur+Termux testés.
- **E-05** : niveau d’arête = minimum des nœuds reliés ; provenance issue de l’observation réelle (`syscall:uname` en repli, jamais procfs codé en dur) ; env seule = DÉCLARÉ (PRoot, Termux, conteneur ; `container=0` rejeté) ; signature UML précise (plus de `contains("uml")`) ; indice fort non écrasé ; cwd en échec = INCONNU motivé (jamais `/` en LU) ; source réelle `/usr/lib/os-release` ; provenance exacte du scope disque.
- **E-06** : README + porte 0 amendée : lot 1 = Linux GNU (dont Debian sous PRoot Termux) ; Termux natif Bionic = sous-lot de qualification ultérieur ; FFI désactivées par gardes ABI, champs `INCONNU` motivés, aucune activation par analogie, aucune validation Termux revendiquée.

Les constats M-01 à M-10 et L-01/L-02 n’ont pas été touchés (réserve).

**5 commandes Cargo (résultats réels)**
- `cargo fmt --all -- --check` : OK
- `cargo clippy --workspace --all-targets -- -D warnings` : OK
- `cargo test --workspace` : OK — 11 (CLI intégration) + 8 (core unitaires) + 38 (core intégration) = **57 passés, 0 échec** (32 antérieurs conservés, corps adaptés seulement là où le mandat change la sémantique : conflit explicite, UML comme noyau, cgroup via mountinfo)
- `cargo test --workspace --release` : OK — **57 passés, 0 échec**
- `cargo build --release` : OK

**Mesures brutes (release, cet environnement aarch64 Debian sous PRoot)**
- Binaire : `657760` octets ; SHA-256 `c61f76b19c588ebb79286cf2b0f3812faa41e9bbe8f2dd6c28207c76b87366c3` ; ELF aarch64 stripped, lié dynamiquement (libc/libgcc_s + libfastpath.so spécifique env).
- 5 runs `--json` :
  - `collect_us` : `16280, 29198, 34527, 37120, 27145` → médiane `29198 µs`, pire `37120 µs`
  - `render_us` : `262, 262, 265, 274, 239`
  - `rss_kib` : `728, 728, 1784, 724, 728` ; `hwm_kib` identiques
  - `subprocess_count` : `0` partout
- Lecture honnête : temps de collecte élevé et très variable dans cet environnement PRoot (cible 5 ms non atteinte ici, aucune optimisation prématurée appliquée) ; le RSS varie avec la session. Aucune mesure maquillée.
- Smoke réel : PRoot détecté `[LU]` (composant PRoot ciblé dans maps), `terminal_type` DÉCLARÉ, `tty_path` INCONNU (pas de tty), cgroup `state=absent` (contrôleur mémoire non exposé dans ce PRoot), aucun sous-processus.

**Limitations restantes (honnêtes)**
- `scope_limit_source` peut être `absent` (contrôleur mémoire non activé/exposé) en plus des quatre états demandés.
- Détection PRoot par indices (env/maps ciblés) : pas de preuve syscall directe ; TracerPid seul jamais utilisé.
- Imbrications entre environnements ajoutées uniquement si un chemin l’atteste ; sinon aucune arête (les couches restent des nœuds frères).
- Unsafe `statvfs`/`uname` sous gardes ABI strictes ; validation réelle seulement aarch64 glibc/PRoot ici ; Termux/Bionic désactivé, x86-64/i7-860 et UML non exécutés.
- Pas de strace runtime (absent) : preuve sous-processus statique + compteur.
- Tests adaptés : 3 corps modifiés pour suivre la sémantique exigée (conflit explicite, UML=noyau, cgroup=mountinfo) ; aucun test supprimé.
- Ré-audit Muse du head `37ec5b8` requis avant clôture/fusion ; M/L en réserve pour une tranche ultérieure sur décision de Rom.
## 2026-12-23 22:40 — Lot 1-septies (reliquats E-01/E-02/E-04) poussé sur `feat/lot1-core`. Aucune fusion/tag/release.

**Lot 1-septies (reliquats E-01/E-02/E-04) poussé sur `feat/lot1-core`. Aucune fusion/tag/release.**

- Head local = head distant vérifié : `89d2a123d7190c08bc14d96a963c25ff78917515`
- Historique : `89d2a12` ← `37ec5b8` (1-sexies) ← `753f5ee` ← …

**Correctifs**
- **E-01 (propagation systématique)** : tout champ INCONNU ou repli conserve les limites de sa lecture.
  - `cpu.model` introuvable après cpuinfo tronqué → limite `truncated=true` (test dédié)
  - `cpu.affinity` inconnu après status tronqué → limite (test dédié)
  - branche inconnue d’uptime (format inattendu + lecture tronquée) → limite (test dédié)
  - hostname et shell via `read_to_string_trim_meta` (plus de `read_to_string_trim` perdant la troncature) → limite (tests dédiés)
  - Conséquence testée : un INCONNU après troncature n’est plus indistinguable d’un champ absent.
- **E-02 (états cgroup discriminés)**
  - mountinfo illisible → `state=unreadable`, jamais `not_mounted`
  - cgroup2 monté sans entrée `0::` → `state=unreadable` explicite, **aucun repli v1 silencieux** (même avec un montage v1 memory présent)
  - `missing` exploité : ancêtre sans fichier rapporté dans les limites finales
  - `absent` distinct de `not_mounted` (libellé explicite « n’est pas not_mounted »)
  - plusieurs montages cgroup2 : candidats essayés jusqu’à racine compatible ; sinon `outside_visible_hierarchy` motivé listant les essayés
  - fixtures : mountinfo illisible, `0::` absent, montages multiples, hiérarchie partielle
- **E-04 (qualification graphe)**
  - nœuds de service SSH/CI présents dans le parcours terminal : la linéarisation est une forêt déterministe (racines secondaires triées), plus d’exclusion silencieuse (test)
  - couches sœurs sans imbrication prouvée : aucune arête inventée entre environnements (test)
  - UML détecté par hostfs seul : niveau **DÉCLARÉ** (jamais LU) et libellé « noyau UML possible (hostfs seul, faux positif possible) » (test)

M-01 à M-10 et L-01/L-02 non touchés.

**5 commandes Cargo (résultats réels)**
- `cargo fmt --all -- --check` : OK
- `cargo clippy --workspace --all-targets -- -D warnings` : OK
- `cargo test --workspace` : OK — 11 (CLI) + 8 (core unitaires) + 47 (core intégration) = **66 passés, 0 échec** (57 du lot 1-sexies conservés)
- `cargo test --workspace --release` : OK — **66 passés, 0 échec**
- `cargo build --release` : OK

**Mesures brutes (release, cet environnement aarch64 Debian PRoot)**
- Binaire : `723296` octets ; SHA-256 `10af62f9163fcd750ba54ad698dcea25ed64439b8fe81ce082c2dec83a02036f`
- 5 runs `--json` : `collect_us` = `7253, 12315, 5280, 4787, 4608` (médiane `5280 µs`, pire `12315 µs`) ; `render_us` = `122, 115, 104, 101, 97` ; `rss_kib` = `1808` partout ; `hwm_kib` = `1808–1812` ; `subprocess_count` = `0` partout.
- Honnête : variance PRoot importante sur le temps de collecte ; aucune optimisation prématurée appliquée.

**Limitations restantes**
- Détection PRoot par indices ciblés (env/maps) ; pas de preuve syscall directe.
- Unsafe `statvfs`/`uname` sous gardes ABI ; validation réelle seulement aarch64 glibc/PRoot ici ; Termux/Bionic désactivé, x86-64/i7-860/UML non exécutés.
- Pas de strace runtime (absent).
- Nœuds SSH/CI placés en racines secondaires de la forêt (leur arête pointe vers le shell) : visibles, mais hors chaîne principale.
- cgroup : `absent` ajouté aux états documentés (contrôleur mémoire non exposé), en plus des quatre états exigés.
- Ré-audit Muse **puis** ChatGPT du head `89d2a12` requis avant tranche M/CI et validation de Rom.
## 2026-12-23 22:50 — Lot 1-septies-bis (reliquats E-01/E-02) poussé sur `feat/lot1-core`. Aucune fusion/tag/release.

**Lot 1-septies-bis (reliquats E-01/E-02) poussé sur `feat/lot1-core`. Aucune fusion/tag/release.**

- Head local = head distant vérifié : `4fdb00f5d6635055043a8e682de40de080f53d18`
- Historique : `4fdb00f` ← `89d2a12` (1-septies) ← `37ec5b8` ← …

**Correctifs**
- **E-01 (branches hostname)**
  - Conflit procfs/$HOSTNAME : le candidat procfs **et** la provenance du champ en conflit portent `truncated=true` (test permanent).
  - Repli uname après lecture procfs tronquée sans valeur (contenu uniquement des sauts de ligne) : la limite de troncature de cette lecture est conservée dans la provenance du repli (test permanent).
- **E-02 (hiérarchie partielle)**
  - Distinction faite : observation partielle (≥1 ancêtre lu + ≥1 manquant) → `state=partial`, valeur **INCONNU**. Jamais `unlimited`, jamais le minimum visible présenté comme limite effective certaine ; `minimum observé … (NON garanti effectif)` et les ancêtres manquants restent en provenance.
  - `soft_fields` (memory.high) applique la même règle et n’ignore plus `chain.missing`.
  - Absence totale de lecture = `absent` (distinct de `not_mounted` et `partial`).
  - Attente du test `e02_partial_hierarchy_missing_ancestor_reported` revue en conséquence (autorisé par le mandat) ; tests permanents hard **et** soft ajoutés.

M-01 à M-10 et L-01/L-02 non touchés.

**5 commandes Cargo (résultats réels)**
- `cargo fmt --all -- --check` : OK
- `cargo clippy --workspace --all-targets -- -D warnings` : OK
- `cargo test --workspace` : OK — 11 (CLI) + 8 (core unitaires) + 50 (core intégration) = **69 passés, 0 échec** (66 du lot 1-septies conservés, une attente revue comme autorisé)
- `cargo test --workspace --release` : OK — **69 passés, 0 échec**
- `cargo build --release` : OK

**Mesure brute du binaire final** : `723296` octets ; SHA-256 `6cc2e9c18796dccdd2704c4dc0b6c338997d89418a6710a551c81d879505ef3f`.

**Limitations restantes**
- `state=partial` est un état ajouté aux états documentés (unlimited/unreadable/not_mounted/outside_visible_hierarchy/absent) : il exprime une observation partielle, jamais une preuve.
- Détection PRoot par indices ciblés ; pas de preuve syscall directe.
- Unsafe `statvfs`/`uname` sous gardes ABI ; validation réelle seulement aarch64 glibc/PRoot ici ; Termux/Bionic désactivé, x86-64/i7-860/UML non exécutés.
- Pas de strace runtime (absent).
- Ré-audit **Muse puis ChatGPT** du head `4fdb00f` requis ; tranche M + CI seulement après GO des deux audits et validation de Rom.
## 2026-12-23 23:09 — Micro-correctif `soft_fields` poussé sur `feat/lot1-core`. Aucune fusion/tag/release.

**Micro-correctif `soft_fields` poussé sur `feat/lot1-core`. Aucune fusion/tag/release.**

- Head local = head distant vérifié : `6ffc5e42689f10ff25b5e8f47c3149083a230d42`
- Historique : `6ffc5e4` ← `4fdb00f` ← …

**Correctif**
- `soft_fields()` : la branche `chain.unreadable` non vide ajoute désormais `chain.missing` à la provenance (`N ancêtre(s) sans fichier: …`), exactement comme `hard_fields()`, tout en conservant la priorité de l’état `unreadable`.
- Non-régression permanente : `micro_soft_unreadable_keeps_missing_ancestors` (hiérarchie où `memory.high` est illisible à un niveau et absent à d’autres ; vérifie `state=unreadable` **et** la présence des ancêtres manquants dans les limites).

Aucun autre changement. M-01 à M-10 et L-01/L-02 non touchés.

**5 commandes Cargo (résultats réels)**
- `cargo fmt --all -- --check` : OK
- `cargo clippy --workspace --all-targets -- -D warnings` : OK
- `cargo test --workspace` : OK — 11 (CLI) + 8 (core unitaires) + 51 (core intégration) = **70 passés, 0 échec** (69 conservés)
- `cargo test --workspace --release` : OK — **70 passés, 0 échec**
- `cargo build --release` : OK

**Mesure brute** : binaire release SHA-256 `f446afa0fd16a4c0bdbb1d3be73d2f083db1c6b39a61ad90183b0e9d34dc1909`.

**Limitations restantes**
- `state=partial` (observation partielle) et `absent` restent des états ajoutés aux quatre états exigés, documentés dans le schéma.
- Détection PRoot par indices ciblés ; pas de preuve syscall directe.
- Unsafe `statvfs`/`uname` sous gardes ABI ; validation réelle seulement aarch64 glibc/PRoot ici ; Termux/Bionic désactivé, x86-64/i7-860/UML non exécutés.
- Pas de strace runtime (absent).
- Ré-audit **Muse puis ChatGPT** du head `6ffc5e4` requis ; tranche M + CI seulement après GO des deux audits et validation de Rom.
## 2026-12-24 02:28 — Ré-audit indépendant — HEAD `6ffc5e42689f10ff25b5e8f47c3149083a230d42`

# Ré-audit indépendant — HEAD `6ffc5e42689f10ff25b5e8f47c3149083a230d42`

## Verdict : **GO** (clôture du reliquat `soft_fields`)

Aucun bloqueur fonctionnel relevé dans le périmètre audité. Ce GO ne vaut **pas** GO pour la tranche M + CI, qui reste soumise aux deux audits et à la validation de Rom.

Audit effectué en lecture seule (`git show/log/diff/grep` uniquement) : aucun checkout, build, test, commit ni modification. Arbre de travail propre au démarrage de l’audit.

---

## Preuves vérifiées / déclarations / hypothèses

| Statut | Éléments |
|---|---|
| **Vérifié par inspection** | HEAD local = `6ffc5e4…` ; diff `4fdb00f..6ffc5e4` limité à 2 fichiers (`memory.rs` +10/−1, `lot1.rs` +25) ; code de `soft_fields`/`hard_fields` ; test ajouté ; comptage statique des `#[test]` = **70** (51 core intégration + 11 CLI + 8 unitaires) ; schéma et porte-0 amendée |
| **Déclaré par le rapport (non rejoué, contrainte lecture seule)** | `fmt`/clippy OK, 70/70 debug et release, build OK, SHA-256 du binaire |
| **Déduit (sans exécution)** | le nouveau test échoue nécessairement avant le correctif : l’ancienne branche `unreadable` n’émettait qu’une seule limite sans le segment « sans fichier » |

## 1. Correction sémantique de `soft_fields()` — conforme

La branche `chain.unreadable` non vide construit désormais la provenance en deux temps : limite `state=unreadable: …`, puis, si `chain.missing` est non vide, `N ancêtre(s) sans fichier: …`. Le retour reste `(Field::unknown, "state=unreadable")` : **priorité d’état inchangée**, aucun nouvel état inventé, aucune valeur fabriquée. Le correctif est additif sur la seule provenance.

## 2. Cohérence `hard_fields()` / `soft_fields()` — alignée sur le point audité

| Branche | `hard_fields` | `soft_fields` (après correctif) |
|---|---|---|
| `unreadable` (+ `missing`) | `unreadable` + note manquants | `unreadable` + manquants ✅ |
| partiel (`read_any` + `missing`) | `partial`, minimum observé « NON garanti effectif » | identique ✅ |
| `limited` / `unlimited` | — | identiques ✅ |
| `absent` | liste les manquants | mention générique seulement ⚠️ (voir réserves) |

## 3. Nouveau test — pertinent et discriminant

`micro_soft_unreadable_keeps_missing_ancestors` crée une hiérarchie où `a/b/memory.high` est un **répertoire** (lecture → `unreadable`) et où `memory.high` est **absent** à la racine et en `a` (`missing` ×2). Il vérifie la priorité (`soft_limit_source == "state=unreadable"`) **et** la présence de « sans fichier » dans les limites. Avant le correctif, la seconde assertion échoue : le test borne donc exactement le défaut.

Limites du test (non bloquantes) : il ne vérifie ni le compte exact (2) ni les chemins des manquants, ni que `soft_limit_kib.value` est `None`, ni le chemin v1 (`memory.soft_limit_in_bytes`, qui partage pourtant la même fonction).

## 4. Absence de régression M-01…M-10, L-01/L-02 — vérifiée sur le diff

Le commit ne touche que la branche `unreadable` de `soft_fields` et ajoute un test. Aucune signature, aucun autre branchement, aucun autre fichier : **aucune surface de régression** sur les réserves M/L par ce commit.

## 5. Provenance et états du schéma — conformes, deux dettes documentaires mineures

- Aucun nouvel état : `state=unreadable` existait déjà ; les manquants restent de la provenance libre, comme pour la limite dure.
- ⚠️ `docs/schema-v1.md` énumère `limited|unlimited|unreadable|not_mounted|outside_visible_hierarchy|absent` pour `scope_limit_source` mais **omet `partial`** (émis depuis le lot 1-septies-bis, documenté dans le rapport de qualification). Énumération incomplète, pas d’invention de valeur.
- ⚠️ `model.rs` décrit le niveau d’un champ en conflit comme le « meilleur niveau des candidats », alors que le code (`Level::min`), le schéma et la porte-0 amendée disent le **minimum**. Commentaire erroné, comportement correct.

## 6. Défauts bloquants restants dans le lot 1 — aucun bloquant fonctionnel

Inspection des points sensibles déjà audités : les 4 `unsafe` FFI restent sous gardes ABI strictes (Linux 64-bit aarch64/x86_64, assertions de taille), aucun `Command` hors test CLI, `FieldState::Conflict` distinct d’`INCONNU`, cgroup résolu par mountinfo avec états discriminés. Aucun défaut de nature à rouvrir un NO-GO lot 1 n’a été relevé dans ce périmètre.

Réserves mineures non bloquantes consignées pour la tranche suivante :

1. `soft_fields` en état `absent` ne liste pas les ancêtres manquants (contrairement à `hard_fields`) — détail de provenance seulement, l’état reste juste.
2. `scrub_report` ne scrube pas `soft_limit_kib/source` (les trois rendus les filtrent par allowlist à l’émission, donc pas de fuite observable ; asymétrie de défense en profondeur avec la limite dure).
3. Formulations divergentes : « sans fichier de limite » (dur) vs « sans fichier » (souple).
4. Dette documentaire des points 5 ci-dessus (schéma sans `partial`, commentaire « meilleur niveau »).

## Conclusion

**GO** pour la clôture du lot 1 sur ce reliquat : correction sémantiquement juste, cohérente avec `hard_fields`, test permanent discriminant, diff strictement borné. Les réserves ci-dessus sont documentaires mineures, sans impact sur les états ni les valeurs rapportées.

**Pas de GO implicite pour M + CI** : décision réservée aux deux audits indépendants et à la validation de Rom.
## 2026-12-24 02:38 — Compte rendu final — clôture du reliquat `soft_fields`

# Compte rendu final — clôture du reliquat `soft_fields`

**HEAD concerné :** `6ffc5e42689f10ff25b5e8f47c3149083a230d42` sur `feat/lot1-core` (vérifié localement, arbre propre ; `main` toujours à `2492e0a`).

**Périmètre clôturé :** dans `soft_fields()`, la branche `chain.unreadable` non vide ajoute désormais `chain.missing` à la provenance (« N ancêtre(s) sans fichier: … »), avec **priorité `state=unreadable` inchangée**, aucune valeur fabriquée, aucun nouvel état. Non-régression permanente : `micro_soft_unreadable_keeps_missing_ancestors`. L’audit indépendant en lecture seule conclut **GO pour la clôture de ce reliquat uniquement** ; son rapport est conservé dans le présent compte rendu. Les résultats `fmt`/clippy/70 tests/build annoncés dans le rapport de livraison sont des **déclarations du rapport, non rejouées par l’audit** (lecture seule ; seul le comptage statique de 70 tests a été vérifié par inspection).

**Réserves restantes (hors périmètre, non corrigées conformément aux consignes) :**

- Tranche **M-01 à M-10** et **L-01/L-02** : inchangées, toujours en réserve.
- Dettes documentaires mineures relevées par l’audit : énumération des états cgroup dans `docs/schema-v1.md` sans `state=partial` ; commentaire `model.rs` (« meilleur niveau ») contredit par le code et le schéma (minimum) ; branche `absent` de `soft_fields` ne listant pas les ancêtres manquants ; `scrub_report` ne scrubant pas `soft_limit_*` (filtrage allowlist à l’émission suffisant, asymétrie de défense en profondeur).

**Confirmations :** aucune fusion de `feat/lot1-core` dans `main`, aucun tag, aucune release, aucune publication au-delà du push de branche déjà effectué à ce HEAD, aucune extension de périmètre ni correctif supplémentaire appliqué.

Ce GO est **limité à la clôture de `soft_fields`**. Il ne vaut autorisation ni pour la tranche M, ni pour la CI, ni pour une fusion, ni pour une release.
