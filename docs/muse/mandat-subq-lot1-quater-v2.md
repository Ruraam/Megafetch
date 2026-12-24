SubQ, audit indépendant reçu et vérifié par Muse sur a8d9fdf.
Les 4 constats hauts sont reproduits : F-01 panique --ai --budget 8
(rc 134), F-02 panique argument non-UTF-8, F-05 fuites --redact
(graphe, conflits et provenance exposent des valeurs de champs non
autorisés, chemin courant compris), F-08 lecture complète de
/proc/self/exe. Le GO clôture Muse est retiré : on corrige avant
clôture. Ce mandat remplace le lot 1-quater précédent.

GO lot 1-quater élargi — correctif d'audit, sur feat/lot1-core.
Les 27 tests existants sont conservés ; chaque correctif ajoute sa
non-régression. Deux tranches, rapport entre les deux.

Tranche A — plantages, confidentialité, sobriété :
1. F-01/F-27 : aucun découpage hors frontière de caractère dans le
   rendu IA, budgets minuscules compris ; troncature toujours
   signalée quand elle a lieu, ou budget trop petit rejeté
   proprement. Tests budgets 0 à 64.
2. F-02 : args_os + conversion lossy explicite ou rejet propre,
   jamais de panique sur argv non-UTF-8. Test permanent.
3. F-05/F-06/F-07 : --redact réellement fail-closed. Aucune valeur
   d'un champ non autorisé ne doit apparaître nulle part : labels du
   graphe, candidats des conflits, provenance (source, méthode,
   limites), en-têtes, avis de rédaction. Les agrégats graph et
   conflicts sont filtrés par les champs qu'ils embarquent, ou
   rendus sans valeurs. Tests de fuite : répertoire au nom secret,
   hostname/TERM divergents, allowlists partielles, les trois
   rendus. L'avertissement champ inconnu dit la vérité.
4. F-08 : lecture ELF bornée à 64 octets maximum.
5. F-03/F-04/F-09/F-10 : EPIPE sans panique, arithmétique cpuset
   vérifiée, double rendu et temps de collecte honnêtes (mesurer ce
   qui est affiché, afficher ce qui est mesuré).
6. Troncature structurée : le marqueur [TRONQUÉ: ...] quitte le
   contenu lu, l'information remonte en provenance du champ.

Tranche B — exactitude, rendus, portabilité :
7. F-11 faux conflit TERM (fd 0/1/2), F-12 niveaux de preuve selon
   le type d'indice (env seule = DÉCLARÉ), F-13 graphe multi-couches
   (toutes les couches co-détectées visibles, détections exposées),
   F-14 cgroup ancêtres + splitn(3, ':'), F-15 provenance os-release
   réelle, F-16 repli MemFree signalé, F-17 CI=false ignoré,
   F-18 clé processor exacte, F-19 détection PRoot ciblée,
   F-20/F-21 choix hostname et repli cwd documentés ou corrigés,
   F-22 ordre de Level explicite.
8. F-25/F-26 : tout champ allowlisté est rendu en terminal et en
   IA, ou retiré de l'allowlist documentée. F-28 --json + --ai =
   erreur de modes. F-29 neutralisation bidi et U+2028/U+2029.
9. F-30 tests portables via std::env::temp_dir(). F-31 couverture
   des zones corrigées. F-32 inventaire de sondes conditionnel
   (ne pas annoncer une sonde désactivée). F-33 documentation
   synchronisée (README, porte-0 §3 conflit CPU, compteurs).
   F-34/F-35 code mort retiré ou justifié.
10. F-23/F-24 Android/Termux : ne pas activer les FFI Bionic par
    analogie ; documenter précisément ce qui reste INCONNU et
    pourquoi. Format cpuinfo aarch64 Android et propriétés système :
    corriger si borné et testable par fixtures, sinon limite
    documentée pour la qualification Termux séparée.
11. Diagnostic collecte PRoot : mesure A/B même session entre
    5868472 et le nouveau head, runs alternés, chiffres bruts.
    Corriger seulement une régression démontrée.

Cinq commandes Cargo par tranche, compteurs réels, mesures brutes,
commit poussé sur la branche, limitations restantes. Ré-audit Muse
du head final, puis clôture et fusion sur validation de Rom.

Aucune fusion sur main, aucun tag, aucune release. Lots 2 à 4
strictement hors périmètre. Exactitude avant performance.

MegaFetch — Toutes les couches. Aucun chiffre inventé.
