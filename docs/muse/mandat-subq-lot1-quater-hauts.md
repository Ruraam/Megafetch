SubQ, audit indépendant reçu et vérifié par Muse sur a8d9fdf :
les 4 constats hauts sont reproduits. Rom décide : on corrige les
4 hauts d'abord, le reste en réserve documentée. Ce mandat remplace
le lot 1-quater précédent.

GO lot 1-quater — les 4 hauts uniquement, sur feat/lot1-core.
Les 27 tests existants sont conservés ; chaque correctif ajoute sa
non-régression permanente.

1. F-01 panique --ai --budget 8 (render/ai.rs:213, découpage du
   marqueur [TRONQUÉ: ...] hors frontière de caractère, rc 134) :
   aucun découpage hors frontière, budgets minuscules compris ;
   troncature toujours signalée quand elle a lieu, ou budget trop
   petit rejeté proprement. Le out.truncate(budget) latent ligne 222
   est traité aussi. Tests budgets 0 à 64.

2. F-02 panique argument non-UTF-8 (main.rs:9, std::env::args()) :
   args_os + conversion lossy explicite ou rejet propre, jamais de
   panique sur argv. Test permanent.

3. F-05 fuites --redact : l'allowlist ne contrôle pas les valeurs
   embarquées. Aucune valeur d'un champ non autorisé ne doit
   apparaître nulle part, dans les trois rendus : labels du graphe
   (noyau, shell, terminal, Termux, SSH/CI), candidats des conflits
   (hostname, TERM), provenance (source, méthode, limites — chemin
   courant et chemin cgroup compris). Les agrégats graph et
   conflicts sont filtrés par les champs qu'ils embarquent, ou
   rendus sans valeurs. Tests de fuite permanents : répertoire au
   nom secret, hostname/TERM divergents, allowlists partielles.

4. F-08 lecture non bornée de /proc/self/exe (probe/os.rs:171-172,
   std::fs::read du binaire entier pour 20 octets d'en-tête ELF) :
   ouverture + lecture bornée à 64 octets maximum.

Hors périmètre, en réserve pour un lot ultérieur sur décision de
Rom : F-03, F-04, F-06, F-07, F-09 à F-35, troncature structurée,
diagnostic collecte PRoot. Ne rien corriger d'autre au passage.

Cinq commandes Cargo, compteurs réels, commit poussé sur la
branche, limitations restantes. Ré-audit Muse du nouveau head
avant toute clôture ou fusion.

Aucune fusion sur main, aucun tag, aucune release. Lots 2 à 4
strictement hors périmètre. Exactitude avant performance.

MegaFetch — Toutes les couches. Aucun chiffre inventé.
