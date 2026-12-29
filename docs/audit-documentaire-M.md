# Audit documentaire M-01 à M-10 — MegaFetch lot 1

> Export verbatim, le 2026-12-24, des textes publiés dans la session OpenCode, à la demande de Rom (push sur GitHub). **Statut inchangé par cet export :** les définitions originales M-01…M-10 restent introuvables (rapports A/B1/B2/B3 indisponibles) ; la correspondance M↔thèmes est une reconstruction hypothétique non ratifiée ; M-01…M-10 restent 10/10 non résolus ; le reliquat « soft_fields » est clôturé dans son périmètre ; L-01/L-02 hors périmètre ; aucun GO de merge/tag/release ne découle de ce document.

## 2026-12-24 03:43 — Audit documentaire indépendant — tranche M-01 à M-10

# Audit documentaire indépendant — tranche M-01 à M-10

**Référence préservée :** branche `feat/lot1-core`, HEAD `6ffc5e42689f10ff25b5e8f47c3149083a230d42`, `main` `2492e0a`. `soft_fields` non rouvert, L-01/L-02 hors périmètre, quatre dettes `soft_fields` maintenues dans leur registre distinct. Audit strictement en lecture seule (`git show`/`grep`/`ls-tree` sur l’arbre du HEAD) : aucun checkout, fetch, build, test, exécution, commit, push ou envoi.

**Constat préalable déterminant :** `git grep "M-01…M-10"` sur le HEAD retourne **zéro occurrence** dans le dépôt, et les mandats reproduits dans cette conversation ne donnent aucun intitulé M. Les définitions normatives M-01…M-10 ne figurent donc ni dans les sources ni dans les pièces versées. Les fiches ci-dessous sont une **reconstruction thématique** à partir des réserves F encore ouvertes au HEAD, explicitement marquée hypothétique : chaque verdict vise le *thème*, et l’identifiant exact reste **à confirmer contre les rapports Muse/ChatGPT d’origine** avant toute décision. Légende : **C** = constaté dans les sources du HEAD · **D** = déduit · **V** = à vérifier.

---

## Fiches (thèmes reconstruits, correspondance F indicative)

### M-01 — Modes `--json` et `--ai` compatibles en silence (ex-F-28)
1. **Problème/impact :** l’utilisateur demande JSON+IA, obtient silencieusement l’IA (ou une erreur trompeuse), sans sortie conforme à l’un des modes demandés.
2. **État démontré (C) :** dans `args.rs`, `--json` pose `Mode::Json`, puis `--ai` force `Mode::Ai` après la boucle ; `--ai` sans `--budget` échoue avec « --ai requiert --budget N » même si `--json` est présent. Aucun rejet « modes incompatibles ».
3. **Preuves/limites :** lecture directe de `parse()` ; aucun test CLI sur cette combinaison n’existe (les tests passent par le binaire ou les rendus).
4. **Cause probable (D) :** drapeaux `json`/`ai` non confrontés en fin de parsing.
5. **Correction envisageable (non décidée) :** refuser `--json`+`--ai` avec erreur dédiée (code 2), indépendamment de l’ordre et de `--budget`.
6. **Critères mesurables :** les 4 combinaisons (ordre × avec/sans budget) produisent l’erreur explicite ; `--json` seul et `--ai --budget N` seul inchangés.
7. **Tests :** unitaires `args::parse` (nouveaux), intégration binaire exit code 2.
8. **Dépendances :** indépendant ; préalable naturel avant tout test CLI élargi.
9. **Risque résiduel :** faible.
10. **Verdict thème (C) : important** (exactitude de l’interface). Identifiant M exact : **à requalifier**.

### M-02 — Champs allowlistés muets en terminal/IA (ex-F-25/F-26)
1. **Problème/impact :** un champ explicitement autorisé par `--redact` n’apparaît pas dans un rendu, rompant la promesse inverse de l’allowlist ; à l’inverse, `detections` sort en terminal/IA via le seul gate `GRAPH`.
2. **État démontré (C, comptage par rendu) :** champs présents dans `field_names::all()` mais **jamais** émis en terminal : `kernel.version`, `memory.scope_limit_source`, `memory.soft_limit_source`, `disk.scope_path`, `disk.source`, `envelope` (hors en-tête). En IA, s’y ajoutent `system.os_version`, `system.os_id`, `cpu.affinity`. Le JSON, lui, les émet tous.
3. **Preuves/limites :** extraction exhaustive des constantes `F::*` par renderer ; limites : le terminal affiche le nom du noyau/shell dans le graphe, ce qui ne remplace pas les champs sources.
4. **Cause probable (D) :** renders terminal/IA écrits avant l’ajout de `soft_limit_*`, `detections`, `terminal_type/tty_path` (ces derniers ont été ajoutés ensuite).
5. **Correction envisageable :** soit rendre chaque champ partout, soit le retirer de `all()`/de la doc allowlist — arbitrage Rom requis (voir synthèse).
6. **Critères :** matrice 32 champs × 3 rendus vérifiée automatiquement ; aucun champ autorisé muet, aucun champ non autorisé présent.
7. **Tests :** test paramétré d’allowlist par rendu (un champ à la fois), y compris `detections` seul et `graph` seul.
8. **Dépendances :** dépend de M-03 (gating `detections`) ; touche les trois renderers.
9. **Risque résiduel :** moyen (surface de fuite si gating mal aligné).
10. **Verdict thème (C) : important.**

### M-03 — Redact CLI : avertissement, en-têtes et gating (ex-F-06/F-07, partiellement)
1. **Problème/impact :** incohérences entre ce que `--redact` promet, annonce et émet.
2. **État démontré (C) :** (a) l’avertissement « champ inconnu ignoré » existe dans `main.rs`, mais le nom inconnu reste dans `envelope.redaction.allowed_fields` donc réémis en JSON si `envelope` est autorisé ; (b) en-têtes terminal/IA affichent version+schéma inconditionnellement (mitigé en CLI par le scrub qui les passe à `[redacted]`/0) ; (c) l’avis de rédaction terminal/IA s’affiche dès `redaction.active`, sans gate `ENVELOPE` ; (d) `detections` est gaté par `GRAPH` en terminal/IA, par `DETECTIONS` en JSON.
3. **Preuves/limites :** lecture de `main.rs`, `terminal.rs`, `ai.rs` ; le chemin CLI complet (scrub avant rendu) atténue (b) — à vérifier par fixture, non exécuté ici.
4. **Cause probable (D) :** en-têtes et avis écrits avant l’allowlist stricte ; pas de fonction rendue unique « champ autorisé ? ».
5. **Correction envisageable :** définir une règle unique (en-tête/avis gatés ou documentés comme métadonnées toujours présentes ; noms inconnus retirés de l’état publié ; `detections` lié à `DETECTIONS` ou à `GRAPH`, à arbitrer).
6. **Critères :** pour chaque allowlist partielle, les trois rendus ne contiennent ni valeur ni provenance d’un champ non autorisé, et l’avis est présent/absent selon la règle choisie, testé.
7. **Tests :** matrice allowlist×rendus complétant les tests de fuite existants (F-05), cas champ inconnu.
8. **Dépendances :** fortement couplé à M-02 ; à traiter dans le même lot logique.
9. **Risque résiduel :** moyen (confidentialité de façade).
10. **Verdict thème (C) : important.**

### M-04 — Double rendu et honnêteté de `render_time_us` (ex-F-09/F-10)
1. **Problème/impact :** le temps affiché n’est pas celui du rendu affiché — contraire au principe « mesurer ce qui est affiché ».
2. **État démontré (C) :** `main.rs` rend une première fois (`_output` jeté) pour mesurer, injecte `render_time_us`, puis **re-rend** et affiche la seconde sortie. La valeur publiée mesure donc la première passe, pas la seconde.
3. **Preuves/limites :** lecture directe ; les deux passes sont déterministes à état égal (D), mais leur durée peut différer.
4. **Cause probable (C) :** auto-référence inévitable (le temps de rendu est dans le rendu) résolue par duplication plutôt que par mesure de la passe finale.
5. **Correction envisageable :** mesurer la passe affichée avec une valeur provisoire documentée, ou ne publier que le temps de la première passe en le nommant exactement, ou retirer le champ du rendu (arbitrage).
6. **Critères :** la valeur affichée correspond à la passe effectivement imprimée, ou sa nature approchée est écrite dans `notes`.
7. **Tests :** intégration vérifiant présence/cohérence du champ ; pas de test de durée fiable en unitaire (on ne peut qu’asseoir la sémantique).
8. **Dépendances :** indépendant fonctionnellement ; lié à la philosophie de mesure (M-06).
9. **Risque résiduel :** faible (écart de quelques µs), mais atteinte à l’exactitude revendiquée.
10. **Verdict thème (C) : important en exactitude, mineur en impact.**

### M-05 — Troncature IA à budget minuscule (ex-F-27)
1. **Problème/impact :** sous le seuil du marqueur, la troncature n’est signalée que par un préfixe ambigu ; à budget 0, jamais.
2. **État démontré (C) :** le code tronque sur frontière UTF-8 et tente le marqueur `[TRONQUÉ: budget atteint]` ; si le budget < marqueur, seul un préfixe sûr est émis (ex. `[`). Le test existant ne borne que `len ≤ budget` (0..=64), pas la présence du signalement.
3. **Preuves/limites :** lecture de la boucle de bornage ; longueur exacte du marqueur déductible du littéral.
4. **Cause probable (C) :** tension intrinsèque budget < signal minimum.
5. **Correction envisageable :** budget minimal rejeté proprement (erreur CLI si budget < seuil) **ou** marqueur court garanti dès 1 octet, à arbitrer.
6. **Critères :** pour tout budget accepté, soit sortie complète, soit marqueur complet présent ; budgets refusés = erreur explicite, jamais de sortie tronquée muette.
7. **Tests :** budgets 0..=64 + seuil exact du marqueur, assertion de présence du marqueur complet.
8. **Dépendances :** même fichier que M-02/M-04 (render IA) ; indépendant sémantiquement.
9. **Risque résiduel :** faible.
10. **Verdict thème (C) : mineur.**

### M-06 — Tests non portables : `/tmp/opencode` en dur (ex-F-30)
1. **Problème/impact :** la suite peut échouer sur une machine sans ce préfixe (CI, Termux, autre utilisateur).
2. **État démontré (C) :** `tmpdir()` des deux fichiers de tests construit `/tmp/opencode/megafetch-test-<nom>-<pid>` en littéral ; aucun `std::env::temp_dir()`.
3. **Preuves/limites :** grep exhaustif (2 occurrences, exactement les deux helpers).
4. **Cause probable (C) :** commodité d’environnement de développement.
5. **Correction envisageable :** `temp_dir().join(...)` + nettoyage, sans toucher aux assertions.
6. **Critères :** suite verte avec `TMPDIR` redirigé vers un dossier temporaire vierge ; aucun chemin absolu en dur.
7. **Tests :** la suite elle-même est le test ; ajouter un cas TMPDIR personnalisé si le harnais le permet.
8. **Dépendances :** préalable à toute CI portable ; indépendant du code produit.
9. **Risque résiduel :** faible.
10. **Verdict thème (C) : mineur** (bloquant seulement pour une CI externe).

### M-07 — Inventaire de sondes inconditionnel (ex-F-32)
1. **Problème/impact :** l’enveloppe de reproductibilité annonce des sondes jamais exécutées (ex. FFI désactivée), ce qui fausse la reproductibilité revendiquée.
2. **État démontré (C) :** `probe_inventory()` retourne toujours les mêmes 9 `ProbeInfo` (dont `statvfs-disk`, `procfs-kernel`), quelle que soit la plateforme ou l’échec de lecture ; aucun état par sonde.
3. **Preuves/limites :** lecture de `collect.rs` ; le schéma décrit `probes` comme « sondes utilisées et leurs versions » — l’écart est donc entre schéma et code.
4. **Cause probable (D) :** inventaire déclaratif écrit avant les gardes ABI.
5. **Correction envisageable :** ne lister que les sondes effectivement tentées, avec état (`utilisée/désactivée/illisible`) — arbitrage sur le format (schéma 1 non publié, renommage libre).
6. **Critères :** sur fixture Bionic simulée (gardes off), aucune sonde FFI annoncée comme utilisée ; sur Linux, liste = sondes réellement appelées.
7. **Tests :** fixture plateforme désactivée via cfg de test ou injection ; test d’enveloppe sur fixture courante.
8. **Dépendances :** couplé à M-10 (Android) et à la sémantique d’enveloppe.
9. **Risque résiduel :** faible à moyen (exactitude de l’enveloppe).
10. **Verdict thème (C) : mineur à important** selon l’usage futur de l’enveloppe par `diff/compare` (lots ultérieurs, hors périmètre).

### M-08 — Documentation désynchronisée (ex-F-33 + dettes `soft_fields`)
1. **Problème/impact :** un lecteur (ou un futur `diff`) est induit en erreur sur les états et niveaux réellement émis.
2. **État démontré (C) :** `schema-v1.md` omet `state=partial` de l’énumération cgroup ; `model.rs` dit « meilleur niveau » là où code/schéma/porte-0 disent minimum ; le schéma décrit encore le graphe par « linearized path » alors que le rendu est un parcours BFS en forêt ; compteurs de tests absents des docs (ils vivent dans les rapports de livraison).
3. **Preuves/limites :** comparaison ligne à ligne schéma/code/porte-0 amendée (cette dernière est, elle, synchronisée sur CPU-périmètre et conflit explicite).
4. **Cause probable (D) :** docs rédigées par paliers sans passe finale de synchronisation.
5. **Correction envisageable :** passe documentaire unique (schéma, README, qualification) — **sans rouvrir le correctif `soft_fields`**, les dettes restant dans leur registre distinct déjà constitué.
6. **Critères :** chaque valeur d’état émise apparaît dans le schéma ; chaque affirmation du schéma est vérifiable dans le code ; compteurs datés et sourcés (déclarés vs rejoués).
7. **Tests :** relecture croisée ; éventuellement test qui énumère les états émis par fixtures et les confronte à une liste documentée codée en test.
8. **Dépendances :** dépend des arbitrages M-02/M-03/M-07 (la doc suit les décisions, pas l’inverse).
9. **Risque résiduel :** faible.
10. **Verdict thème (C) : mineur.**

### M-09 — Couverture ciblée et dette de lecture (ex-F-31/F-34/F-35)
1. **Problème/impact :** des zones sensibles (args, cgroup v1, validation JSON) n’ont pas de filet, et des lectures non-méta perdent la troncature sur des chemins secondaires.
2. **État démontré (C) :** aucun test direct de `args::parse` (un seul test binaire non-UTF8) ; aucun fixture cgroup v1 (`memory.limit_in_bytes` n’apparaît que dans le code) ; la « validité JSON » des tests est un équilibrage d’accolades, pas un parseur ; `read_chain` (cgroup) et les lectures de détection (`strat`) utilisent encore les variantes non-méta, donc sans propagation `truncated` (impact pratique faible : fichiers minuscules ou indices, pas des champs) ; `/proc/self/status` est relu plusieurs fois par collecte (`read_ppid`/`read_euid`/cpu/RSS).
3. **Preuves/limites :** grep des zones citées ; absence de test prouvée par absence d’occurrence, pas par exécution.
4. **Cause probable (D) :** croissance par correctifs ciblés sans passe de couverture.
5. **Correction envisageable :** tests args (table des modes/erreurs), fixture v1 complète, validateur JSON structurel renforcé (aucune dépendance externe possible : arbitrage), migration des lectures restantes en méta **seulement si** un champ en dépend.
6. **Critères :** chaque branche de `parse`, de `detect_scope_limit` (v1 incluse) et du bornage IA est couverte par au moins un fixture nommé.
7. **Tests :** ce sont eux, le livrable ; non-régression = les 70 tests actuels inchangés passent toujours.
8. **Dépendances :** M-06 (portabilité) est un préalable pratique ; M-01/M-05 fournissent les cas à couvrir.
9. **Risque résiduel :** moyen tant que les zones restent sans filet.
10. **Verdict thème (C) : important** pour la CI future, mineur pour le lot clos.

### M-10 — Android/Termux natif et qualification (ex-F-23/F-24)
1. **Problème/impact :** sur Bionic, noyau/disque restent `INCONNU` (FFI désactivées) ; le format `cpuinfo` Android n’a jamais été exercé.
2. **État démontré (C) :** gardes `target_os="linux"` explicites dans `disk.rs`/`os.rs` avec raison motivée ; README et porte-0 amendée documentent le périmètre réduit ; **aucune** exécution Termux/UML/x86-64 dans les pièces versées. Le parseur CPU accepte déjà les clés `Hardware`/`Processor` (fallback ARM), sans fixture Android.
3. **Preuves/limites :** sources et docs ci-dessus ; limites : aucun appareil, aucune fixture `cpuinfo` Android réelle dans le dépôt.
4. **Cause probable (C) :** arbitrage Rom antérieur (pas d’activation par analogie).
5. **Correction envisageable :** qualification séparée sur device (fixtures `cpuinfo`/propriétés système capturées, puis décision d’activer les FFI Bionic) — **aucun code avant preuve**.
6. **Critères :** exécutions réelles Termux (et, séparément, UML et x86-64) rapportées avec mesures brutes ; à défaut, limitation maintenue telle quelle.
7. **Tests :** fixtures dérivées de captures réelles uniquement.
8. **Dépendances :** dépend d’un environnement externe ; indépendant de M-01…M-09.
9. **Risque résiduel :** nul si la limitation reste affichée ; élevé si on activait par analogie (exclu).
10. **Verdict thème (C) : mineur documenté** (pas un défaut du lot clos).

---

## Synthèse transversale

**Matrice de dépendances (D = déduit des fichiers partagés) :**

|  | M-01 | M-02 | M-03 | M-04 | M-05 | M-06 | M-07 | M-08 | M-09 | M-10 |
|---|---|---|---|---|---|---|---|---|---|---|
| **M-01** modes | — | | D(args) | | | | | | D(tests args) | |
| **M-02** champs muets | | — | **fort** | D(render) | D(IA) | | | D(doc) | D(tests matrice) | |
| **M-03** redact CLI | | **fort** | — | | D(avis IA) | | | D(doc) | D(tests fuite) | |
| **M-04** double rendu | | | | — | D(IA) | | | | | |
| **M-05** troncature IA | | | | D | — | | | | D(tests budgets) | |
| **M-06** temp_dir | | | | | | — | | | **préalable** | D(CI) |
| **M-07** sondes | | | | | | | — | D(schéma) | | D(valeur si Bionic) |
| **M-08** doc | | D | D | | | | D | — | | |
| **M-09** couverture | D | D | D | | D | **fort** | | | — | D(fixtures) |
| **M-10** Android | | | | | | | D | D(périmètre) | D(fixtures) | — |

**Risques communs :** (i) exactitude des promesses (allowlist, enveloppe, temps) — le cœur de marque du projet ; (ii) surface `main`/`args`/rendus partagée par M-01…M-05 (conflits d’édition si lots parallèles) ; (iii) aucun risque réseau/sécurité nouveau identifié dans les thèmes (pas de `Command` hors test, pas de réseau).

**Regroupables :** M-02+M-03 (un seul lot « cohérence redact/rendus ») ; M-04+M-05 (lot « honnêteté des rendus IA/temps »). **Indépendants :** M-06, M-07, M-10. M-08 est un lot documentaire terminal, après décisions. M-09 est transversal : il se distribue dans chaque lot plutôt qu’en lot unique.

**Ordre recommandé (proposition, non ratifiée) :** 0) arbitrage Rom sur la correspondance M↔rapports d’origine + décisions M-02/M-03 (champs rendus vs retirés ; gating `detections` ; en-têtes) → 1) M-01+M-02+M-03+M-04+M-05 (CLI/rendus, avec leurs tests M-09 associés) → 2) M-06 (portabilité, avant CI) → 3) M-07 (enveloppe) → 4) M-08 (doc finale synchronisée) → parallèle et séparé : M-10 (qualification device).

**Arbitrages indispensables de Rom :** la table de correspondance M-01…M-10 réelle ; le sort des champs muets et des sources (`*_source`) en terminal/IA ; le statut de l’en-tête et de l’avis de rédaction sous `--redact` ; la sémantique cible de `render_time_us` ; le budget IA minimal (rejet vs marqueur court) ; le format de l’inventaire de sondes ; la stratégie JSON sans dépendance externe ; le calendrier de qualification Termux/UML/x86-64.

## Les trois verdicts

1. **Maturité documentaire : insuffisante pour décider des dix éléments en l’état.** Les intitulés M n’existent pas dans le dépôt et leurs rapports sources ne sont pas versés ; ce dossier est décisionnel sur les *thèmes* reconstruits et sur les questions à arbitrer, mais le mapping M↔source doit être confirmé avant tout GO d’implémentation par élément.
2. **Maturité technique : preuves statiques établies, preuves expérimentales manquantes.** Manquent : rejeu des suites (interdit ici), exécutions Termux natif / UML / x86-64 i7-860, fixture cgroup v1 réelle, captures `cpuinfo` Android, vérification runtime anti-sous-processus (strace absent des pièces), mesures reproductibles hors l’environnement PRoot rapporté.
3. **Autorisation : aucune.** Conformément aux contraintes, aucune implémentation, aucun correctif, aucune CI, fusion, tag, release ni publication n’est autorisé par ce dossier ; L-01/L-02 et `soft_fields` restent intacts et hors périmètre. Toute suite exige un GO explicite et distinct de Rom, élément par élément.
## 2026-12-24 03:45 — Réconciliation documentaire M-01…M-10 — table de traçabilité

# Réconciliation documentaire M-01…M-10 — table de traçabilité

**Référence inchangée :** `feat/lot1-core` @ `6ffc5e42689f10ff25b5e8f47c3149083a230d42`, `main` `2492e0a`. Réconciliation exclusivement documentaire, à partir des échanges et rapports reproduits dans cet historique : aucun accès au dépôt dans cette étape, aucun checkout/fetch/build/test/écriture/commit/push/publication, `soft_fields` non rouvert, L-01/L-02 hors périmètre, aucune implémentation ni GO technique proposé.

## Sources réellement disponibles dans l’historique

1. **Mandats F** : le « GO lot 1-quater — les 4 hauts » définit F-01, F-02, F-05, F-08 et réserve « F-03, F-04, F-06, F-07, F-09 à F-35 » ; le « GO lot 1-quinquies — réserves F-03 à F-35 » énumère les intitulés F-03…F-35 (voir matrice). Ce sont les seules définitions d’identifiants versées.
2. **Mandat « GO lot 1-sexies »** (post-`753f5ee`, audit approfondi NO-GO cosigné Muse, *non reproduit*) : définit E-01…E-06 en détail et mentionne pour la première fois « les constats M-01 à M-10 et L-01/L-02 restent en réserve ». Aucun intitulé M, aucun critère M.
3. **Mentions ultérieures de M-01…M-10** (septies, septies-bis, micro-correctif, demande de ré-audit du HEAD, confirmation de clôture, ouverture de l’audit documentaire, rapports de livraison de l’assistant) : toutes reprennent le seul intervalle « M-01 à M-10 en réserve / tranche M », sans définition.
4. **Audit documentaire précédent (tour précédent, assistant)** : grep du HEAD rapporté à **zéro occurrence** de `M-01`…`M-10` dans le dépôt, puis reconstruction hypothétique de dix thèmes à partir des réserves F restantes. C’est la source unique des « thèmes reconstruits » ci-dessous — une création de cet audit, pas une pièce d’origine.

## Matrice de traçabilité M / F / thème reconstruit

| ID | Intitulé original exact | Source / emplacement | Problème et critères d’origine | Thème reconstruit (audit précédent) | Écart | Classe |
|---|---|---|---|---|---|---|
| M-01 | **Introuvable** | 1re mention : mandat 1-sexies, intervalle seul | Absents de l’historique | Modes `--json`/`--ai` incompatibles (ex-F-28) | Aucune source ne relie M-01 à F-28 | **Introuvable** |
| M-02 | **Introuvable** | idem | Absents | Champs allowlistés muets terminal/IA (ex-F-25/F-26) | Groupement de 2 F en 1 M, inventé par la reconstruction | **Introuvable** |
| M-03 | **Introuvable** | idem | Absents | Avertissement `--redact`, en-têtes, gating `detections` (ex-F-06/F-07) | Fusion de 2 F sans source ; le gating `detections` n’est même pas un F numéroté | **Introuvable** |
| M-04 | **Introuvable** | idem | Absents | Double rendu / `render_time_us` (ex-F-09/F-10) | Fusion de 2 F sans source | **Introuvable** |
| M-05 | **Introuvable** | idem | Absents | Troncature IA à budget minuscule (ex-F-27) | Aucune source ne relie M-05 à F-27 | **Introuvable** |
| M-06 | **Introuvable** | idem | Absents | Tests `/tmp/opencode` en dur (ex-F-30) | Aucune source ne relie M-06 à F-30 | **Introuvable** |
| M-07 | **Introuvable** | idem | Absents | Inventaire de sondes inconditionnel (ex-F-32) | Aucune source ne relie M-07 à F-32 | **Introuvable** |
| M-08 | **Introuvable** | idem | Absents | Documentation désynchronisée (ex-F-33) | Recouvrement avec les dettes `soft_fields` (registre distinct) non distingué dans une source M | **Introuvable** |
| M-09 | **Introuvable** | idem | Absents | Couverture + code mort + lectures (ex-F-31/F-34/F-35) | Fusion de 3 F sans source ; le plus éloigné d’une correspondance 1:1 | **Introuvable** |
| M-10 | **Introuvable** | idem | Absents | Android/Bionic, qualification (ex-F-23/F-24) | Fusion de 2 F sans source | **Introuvable** |

**Références F vérifiables dans l’historique (pour la colonne F) :** F-28 « `--json + --ai` = erreur » et F-30, F-32, F-33, F-27 : mandat 1-quinquies, bullets « Rendus et CLI » et « Tests, docs, dette » ; F-25/F-26, F-06, F-07, F-09/F-10 : mêmes bullets ; F-31/F-34/F-35 : bullet « Tests, docs, dette » ; F-23/F-24 : paragraphe « Android/Termux ». Aucune de ces sources ne mentionne un identifiant M.

## Écarts, omissions, changements de périmètre

- La reconstruction a **choisi** l’ordre M-01…M-10, **regroupé** des paires/triples F (25/26, 06/07, 09/10, 31/34/35, 23/24) et **omis** de son mapping les F déjà traités (F-03, F-04, F-11…F-22, F-29) — choix de convenance de l’audit précédent, non ratifiés.
- Les « critères d’acceptation » des dix fiches précédentes sont des propositions de l’auditeur, pas des critères d’origine : aucun critère M d’origine n’existe dans les pièces fournies.
- Ce qui reste vrai et réutilisable : les **constats techniques au HEAD** sur ces thèmes (absence de rejet `--json`+`--ai`, champs muets par rendu, double rendu, `/tmp` en dur, inventaire inconditionnel) ont été établis par inspection des sources lors de l’audit précédent. Ils décrivent des réserves F restantes ; ils ne prouvent aucune identité M.

## Identifiants non résolus

**M-01, M-02, M-03, M-04, M-05, M-06, M-07, M-08, M-09, M-10 : 10/10 non résolus.** Aucune correspondance exacte ou même partielle ne peut être établie sans les rapports d’audit approfondi d’origine (notamment celui sur `753f5ee` cosigné Muse, et l’audit ChatGPT sur `37ec5b8`/`89d2a12`/`4fdb00f`), qui ne sont pas reproduits dans cet historique ni dans le dépôt au HEAD. Conformément à la consigne, aucune correspondance n’est inventée à la place.

## Conclusion sur la maturité documentaire

**Insuffisante pour décider la tranche M par identifiant.** Le dossier est complet sur un point : il démontre l’absence de définition source des M-01…M-10 dans les pièces disponibles, et invalide donc tout GO porté sur ces étiquettes. Deux voies documentaires seulement peuvent débloquer la suite, sur décision distincte de Rom : (a) verser les rapports d’audit d’origine définissant E/M/L et refaire la matrice sur preuve ; ou (b) redéfinir de novo un périmètre numéroté nouveau (sans prétendre à une correspondance historique). Aucune autorisation d’implémentation, de CI, de fusion, de tag ou de release ne découle de cette réconciliation.
## 2026-12-24 03:46 — Récupération des audits d’origine définissant M-01…M-10

# Récupération des audits d’origine définissant M-01…M-10

Recherche exclusivement documentaire, dans les échanges reproduits de cette conversation. Aucun accès au dépôt dans cette étape, aucune modification, aucun checkout/fetch/build/test/exécution/commit/push/publication. `soft_fields` non rouvert, L-01/L-02 hors périmètre (citée seulement lorsqu’elle cooccurre dans les phrases sources). Aucun correctif, aucune implémentation, aucun GO technique.

## Pièce A — Audit approfondi associé à `753f5ee`

- **Intitulé / date / auteur / référence exacte : introuvables.** Aucun document n’est reproduit dans l’historique. Le mandat 1-sexies le désigne uniquement ainsi, verbatim : « audit approfondi indépendant reçu sur 753f5ee : NO-GO fusion, cosigné par Muse ». Aucun titre de rapport, aucune date calendaire, aucun identifiant de document, aucun nom d’auteur principal (seul « cosigné par Muse » est mentionné).
- **Contenu M-01…M-10 dans la pièce disponible : absent.** La seule occurrence définitionnelle dans le mandat est la clause, verbatim : « Les constats M-01 à M-10 et L-01/L-02 restent en réserve pour la tranche suivante ». Aucun intitulé M, aucun problème, aucune preuve, aucun critère d’acceptation M ne figure dans le texte transmis. À titre de contraste vérifiable, le même mandat détaille E-01…E-06 et le périmètre Termux/Bionic — mais ce sont les décisions du mandat, non authentifiables comme le verbatim de l’audit.
- **Statut : pièce absente.** Seul un résumé décisionnel (NO-GO fusion + GO 1-sexies sur E-01…E-06) est présent. Le rapport intégral, ses définitions E/M/L, ses dépendances et réserves d’origine sont **indisponibles** dans les matériaux fournis.

## Pièce B — Audits ChatGPT associés à `37ec5b8`, `89d2a12`, `4fdb00f`

Trois mentions successives, désignées verbatim (hors ponctuation) : « audit indépendant ChatGPT du lot 1-sexies sur 37ec5b8 : NO-GO tranche M, vérifié par Muse (mountinfo unwrap_or_default, read_to_string_trim perdant la troncature) » ; « ré-audit ChatGPT du lot 1-septies sur 89d2a12 : NO-GO, deux reliquats, vérifiés par Muse (66/66 tests reproduits, E-04 validé) » ; « ré-audit ChatGPT du lot 1-septies-bis sur 4fdb00f : E-01 clos, E-02 principal validé, un reliquat, vérifié par Muse (69/69 tests reproduits) ».

- **Intitulés / dates / références : introuvables** pour chacun. Aucun titre, aucune date, aucun numéro de rapport ; seul le nom « ChatGPT » et le commit audité sont donnés. L’historique ne permet pas même d’établir s’il s’agit d’un document unique chaîné ou de trois rapports distincts.
- **Contenu M-01…M-10 : absent dans les trois résumés.** Les seuls reliquats nommés concernent E-01/E-02/E-04 (`mountinfo`, `read_to_string_trim`, hiérarchie partielle) ; la tranche M n’apparaît que comme « NO-GO tranche M » puis « restent en réserve ». Aucune définition M, aucun critère M.
- **Statut : pièces absentes.** Seuls ces résumés décisionnels sont présents ; les rapports intégraux sont **indisponibles**.

Aucun autre document de l’historique ne supplée ces pièces : les audits antérieurs résumés dans les mandats 1-ter/1-quater/1-quinquies (points numérotés, puis F-01…F-35) sont des pièces distinctes, également connues seulement par résumés, et ils ne définissent pas M. Les rapports de l’assistant dans cette conversation (livraisons, audit documentaire de reconstruction, réconciliation, audit indépendant du HEAD `6ffc5e4`) sont postérieurs et ne sont pas les originaux recherchés.

## Liste des pièces manquantes

1. **A** — Rapport intégral de l’audit approfondi cosigné Muse sur `753f5ee` (titre, date, auteur, référence, définitions E/M/L intégrales) : **indisponible**.
2. **B1** — Rapport intégral de l’audit ChatGPT sur `37ec5b8` : **indisponible**.
3. **B2** — Rapport intégral du ré-audit ChatGPT sur `89d2a12` : **indisponible**.
4. **B3** — Rapport intégral du ré-audit ChatGPT sur `4fdb00f` : **indisponible**.

## Conclusion

**La réconciliation historique M-01…M-10 est impossible à partir des matériaux disponibles.** Les dix identifiants restent **non résolus (10/10)**, sans qu’aucune correspondance — exacte, partielle ou erronée — puisse être établie : faute de définitions originales, il n’y a rien à rapprocher des thèmes reconstruits, et aucune pièce manquante ne peut être remplacée par une synthèse sans violer la mission. La seule voie de réconciliation serait la fourniture par Rom/SubQ des rapports intégraux A et B1–B3 ; à défaut, toute reprise de la tranche M devrait procéder d’une définition nouvelle et explicite, non d’une récupération historique. Aucune autorisation technique ne découle de cette recherche.
## 2026-12-24 03:50 — Récupération documentaire — M-01…M-10 (aucune action dépôt / aucune reprise technique)

## Récupération documentaire — M-01…M-10 (aucune action dépôt / aucune reprise technique)

**Référence conservée (inchangée) :** `feat/lot1-core` @ `6ffc5e42689f10ff25b5e8f47c3149083a230d42`, `main` `2492e0a`. `soft_fields` clôturé (non rouvert). L-01/L-02 hors périmètre. Aucune modification, exécution, accès dépôt, checkout/fetch/build/test/écriture/commit/push/publication.

### Périmètre de recherche effectivement accessible
- **Consulté :** le contenu de cette conversation / le contexte historique reproduit ici (seules « archives/conversations sources » disponibles dans cet environnement).
- **Non accessible à moi :** archives Muse/SubQ, conversations ChatGPT d’origine, boîtes de messagerie, systèmes externes de tickets/rapports, ou tout autre dépôt documentaire hors de ce contexte. Aucun accès externe n’a été tenté ; aucun document n’a été reconstitué.

### Résultat par pièce (aucune reconstitution)

| Pièce | Cible | Résultat | Titre / date / auteur / référence / contenu original (E/M/L, preuves, critères, dépendances, réserves) |
|---|---|---|---|
| **A** | Audit approfondi cosigné Muse associé au commit `753f5ee` | **Introuvable / indisponible** dans les sources accessibles | Non retrouvés. Seul un résumé décisionnel est présent dans l’historique (« NO-GO fusion, cosigné par Muse » ; mention « M-01 à M-10 et L-01/L-02 restent en réserve ») — sans intitulés, définitions, preuves ni critères M. |
| **B1** | Audit ChatGPT associé à `37ec5b8` | **Introuvable / indisponible** dans les sources accessibles | Non retrouvés. Seul résumé décisionnel présent (« NO-GO tranche M », reliquats E cités, vérifié par Muse) — aucune définition M. |
| **B2** | Ré-audit ChatGPT associé à `89d2a12` | **Introuvable / indisponible** dans les sources accessibles | Non retrouvés. Seul résumé décisionnel présent (NO-GO, reliquats E, 66/66 tests reproduits rapportés) — aucune définition M. |
| **B3** | Ré-audit ChatGPT associé à `4fdb00f` | **Introuvable / indisponible** dans les sources accessibles | Non retrouvés. Seul résumé décisionnel présent (E-01 clos, reliquat, 69/69 tests reproduits rapportés) — aucune définition M. |

### Conclusion
- **A, B1, B2, B3 : rapports originaux intégraux non retrouvés** dans les sources accessibles ; aucun contenu original M-01…M-10 ne peut être restitué ni authentifié.
- **M-01 à M-10 : 10/10 non résolus.** Réconciliation historique **suspendue**, strictement en attente des pièces originales.
- Aucune correspondance M↔F n’est inférée, aucune synthèse substitutive n’est produite, aucun GO/correctif/implémentation n’est émis.

**Pour débloquer la réconciliation (documentaire uniquement, sur instruction distincte de Rom) :** fournir ici les rapports originaux A/B1/B2/B3 en texte intégral (ou un chemin/localisation accessible dans cet environnement que Rom désignera explicitement). À réception, je pourrai produire une table de traçabilité fondée sur les pièces sources, sans reformulation substitutive.
## 2026-12-24 03:53 — Recherche GitHub + stockage interne — rapports A/B1/B2/B3 introuvables dans les sources accessibles

## Recherche GitHub + stockage interne — rapports A/B1/B2/B3 introuvables dans les sources accessibles

Recherche en lecture seule uniquement : aucune modification du dépôt MegaFetch, aucun checkout/fetch/build/test/commit/push. Référence inchangée : `feat/lot1-core` @ `6ffc5e4`, `main` `2492e0a`.

**GitHub `Ruraam/Megafetch` (vérifié via `gh`, compte Ruraam) :**
- 2 branches seulement (`main`, `feat/lot1-core`) ; arbre complet de `feat/lot1-core` = 33 fichiers, aucun document d’audit (seuls `docs/porte-0.md`, `docs/schema-v1.md`, `docs/lot1-bis-qualification.md`).
- 0 issue, 0 PR, 0 release ; recherches code/commits/issues `M-01`, `753f5ee`, `soft_fields` (repo et `user:Ruraam`) : **0 résultat**.
- Corps complets des commits `753f5ee`, `37ec5b8`, `89d2a12`, `4fdb00f`, `6ffc5e4` relus : aucune mention M.
- Gists du compte : 3, tous hors sujet (fastfetch/debloat).

**Stockage interne accessible depuis Linux :**
- `/sdcard/Download` et `/sdcard/Documents` : aucun fichier `*mega*`/`*audit*`/`*M-01*` ; aucun `.md/.txt` du 23/12 au soir contenant `M-01`/`753f5ee`.
- `~/Downloads`, dossiers partagés `omalauncher` (`debai-backup-20261215`, `debai-signing`, `Ruraam-Xclipse`, `ulpm-patched`) : rien sur MegaFetch.
- 3 clones locaux (`/tmp/opencode/Megafetch`, `/tmp/opencode/megafetch`, `/root/work/megafetch`) : mêmes historiques, aucune branche/pièce supplémentaire.
- Base locale OpenCode (toutes sessions, lecture seule) : `M-01` n’apparaît que dans **cette** session, uniquement sous la forme d’intervalle « M-01 à M-10 en réserve » ; aucun texte d’audit complet collé. Sessions Codex : un seul hit `M-01`, faux positif datant du 17/12 (avant MegaFetch).

**Non accessible en l’état :** les chats muse.ai / ChatGPT d’origine. `muse-cli` est installé mais **non authentifié** (aucun cookie muse.ai), et le stockage privé des apps du téléphone n’est pas exposé à Linux hors dossiers partagés ci-dessus.

**Statut conservé :** A, B1, B2, B3 toujours indisponibles ; **M-01…M-10 : 10/10 non résolus** ; réconciliation historique suspendue ; `soft_fields` clôturé ; L-01/L-02 hors périmètre.

**Pour les récupérer, il me faut l’un des trois pointeurs exacts (à votre choix) :** 1) l’URL/chemin GitHub précis (repo, branche ou fichier que je n’ai pas vu) ; 2) le fichier sur le téléphone via `omalauncher pick` ou un dossier partagé supplémentaire ; 3) une authentification `muse-cli` (export des cookies après connexion muse.ai) pour interroger vos chats Muse. Sans l’un de ces accès, je ne peux ni restituer les rapports ni établir les définitions M — et aucune reprise technique n’est autorisée.
## 2026-12-24 03:57 — Documents MegaFetch — voici exactement où je les ai mis

## Documents MegaFetch — voici exactement où je les ai mis

**Dans le dépôt de travail `/tmp/opencode/Megafetch/` (branche `feat/lot1-core`, poussée sur GitHub) :**

- `/tmp/opencode/Megafetch/docs/porte-0.md` — 8 428 o, 23/12 20:30
- `/tmp/opencode/Megafetch/docs/schema-v1.md` — 3 770 o, 23/12 20:30
- `/tmp/opencode/Megafetch/docs/lot1-bis-qualification.md` — 12 617 o, 23/12 22:50
- `/tmp/opencode/Megafetch/README.md` — 3 101 o, 23/12 20:30

Même ensemble visible sur GitHub sous `Ruraam/Megafetch` → branche `feat/lot1-core` → `docs/`. Anciens clones annexes : `/root/work/megafetch/` (branche `main` seulement, `porte-0.md` + `README.md` d’origine) et `/tmp/opencode/megafetch/` (branche `lot1`, arrêtée à `a8d9fdf`).

**Le malentendu — et ma faute sur ce point :** les rapports de livraison et d’audit (1-bis…1-septies-bis, `soft_fields`, audit/reconstruction/réconciliation M-01…M-10) n’ont **jamais été écrits en fichiers**. Je les ai uniquement rédigés en messages dans cette session, stockés dans la base locale `~/.local/share/opencode/opencode.db` (session « Lot 1 stratigraphique de MegaFetch »). C’est pour ça qu’il n’y a aucun document MegaFetch dans `/sdcard/Download`, `/sdcard/Documents` ou `~/Downloads` — vérifié par recherche nom + contenu sur tout le téléphone et sur `/root` : rien, hormis les clones ci-dessus.

Si tu veux, je peux maintenant exporter ces rapports en fichiers lisibles dans `/sdcard/Download/MegaFetch/` (ainsi que les 4 documents du dépôt) — dis-moi « exporte » et je le fais, sans toucher au dépôt GitHub.
