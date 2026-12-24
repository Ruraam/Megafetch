SubQ, ré-audit Muse du lot 1-quater terminé sur 05c95e2 : les
4 hauts sont corrigés et vérifiés (32/32 tests, sondes budgets,
argv, fuites --redact à zéro). Rom décide : on corrige maintenant
les réserves de l'audit indépendant.

GO lot 1-quinquies — réserves F-03 à F-35, sur feat/lot1-core.
Les 32 tests existants sont conservés ; chaque correctif ajoute sa
non-régression permanente quand elle est testable.

Exactitude des sondes et du modèle :
- F-11 faux conflit TERM : considérer fd 0/1/2, pas de contradiction
  sur stdin seul.
- F-12 niveaux de preuve selon le type d'indice : variable
  d'environnement seule = DÉCLARÉ, jamais LU (PRoot, Termux).
- F-13 graphe multi-couches : toutes les couches co-détectées
  visibles dans le graphe, détections exposées dans le rapport,
  plus aucune couche extérieure perdue.
- F-14 cgroup : remonter les ancêtres pour memory.max, splitn(3, ':')
  pour les chemins contenant ':'.
- F-15 provenance os-release réelle en cas de repli /usr/lib.
- F-16 repli MemAvailable -> MemFree signalé en limite.
- F-17 CI=false/0 ignoré. F-18 clé processor exacte.
- F-19 détection PRoot ciblée (libproot, /.proot, loader), pas de
  sous-chaîne libre.
- F-20 conflit hostname et F-21 repli cwd : corriger ou documenter
  le choix dans le schéma, provenance honnête dans les deux cas.
- F-22 ordre de Level explicite, pas d'Ord dérivé trompeur.

Rendus et CLI :
- F-25/F-26 : tout champ allowlisté est rendu en terminal et en IA,
  ou retiré de l'allowlist documentée. Aucun champ autorisé muet.
- F-27 troncature IA toujours signalée. F-28 --json + --ai = erreur
  de modes incompatibles. F-29 neutralisation bidi U+202A..E,
  U+2066..9, U+2028/U+2029.
- F-03 EPIPE sans panique. F-04 arithmétique cpuset vérifiée.
- F-06 avertissement champ --redact inconnu véridique. F-07 en-têtes
  et avis de rédaction cohérents avec l'allowlist.
- F-09/F-10 double rendu et temps de collecte honnêtes : mesurer ce
  qui est affiché, afficher ce qui est mesuré.

Tests, docs, dette :
- F-30 tests portables via std::env::temp_dir(), plus aucun /tmp en
  dur. F-31 couverture des zones corrigées (main, args, budgets,
  fuites, cgroup v1, repli uname, vrai parseur JSON ou validation
  renforcée).
- F-32 inventaire de sondes conditionnel : ne jamais annoncer une
  sonde désactivée. F-33 documentation synchronisée : README,
  porte-0 §3 (conflit CPU = différence de périmètre), compteurs.
- F-34 code mort retiré ou justifié. F-35 invariants et lectures
  répétées nettoyés sans changement de comportement.

Android/Termux :
- F-23/F-24 : ne pas activer les FFI Bionic par analogie. Format
  cpuinfo aarch64 Android et propriétés système : corriger si borné
  et testable par fixtures, sinon limite précisément documentée
  pour la qualification Termux séparée.

Cinq commandes Cargo, compteurs réels, commit poussé sur la
branche, limitations restantes honnêtes. Ré-audit Muse du nouveau
head, puis clôture et fusion sur validation de Rom.

Aucune fusion sur main, aucun tag, aucune release. Lots 2 à 4
strictement hors périmètre. Exactitude avant performance.

MegaFetch — Toutes les couches. Aucun chiffre inventé.
