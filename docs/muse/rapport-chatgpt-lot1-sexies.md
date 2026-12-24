ChatGPT, audit indépendant demandé par Rom sur MegaFetch, lot
1-sexies. Lecture seule, aucune modification, aucune fusion.

Dépôt : https://github.com/Ruraam/Megafetch
Branche : feat/lot1-core
Head exact à auditer : 37ec5b8ab9f760ecd2a197a14298efef27f5026f
Main : 2492e0a279c0fdce3c334a83f91424a9addd7ddd (documentation
seule, aucun code, aucune PR/tag/release)

Contexte : MegaFetch est un explorateur stratigraphique de
systèmes en Rust stable, zéro crate externe, GPL-3.0. Promesse :
« Toutes les couches. Aucun chiffre inventé. » Chaque champ porte
valeur, niveau de preuve (MESURÉ/LU/DÉCLARÉ/INCONNU), provenance
(source, méthode, fraîcheur, limites). Graphe des couches réelles
(Android -> PRoot/UML -> Debian), contradictions affichées sans
arbitrage, autosobriété mesurée (zéro sous-processus), rendus
terminal/JSON/IA, --redact en allowlist fail-closed.

Historique : lot 1, 1-bis, 1-ter, 1-quater (4 constats hauts d'un
premier audit indépendant), 1-quinquies partiel, puis audit
approfondi indépendant sur 753f5ee : NO-GO fusion, 6 bloquants
E-01 à E-06, constats moyens M-01 à M-10 et mineurs L-01/L-02 en
réserve. Le lot 1-sexies corrige uniquement E-01 à E-06.

Correctifs annoncés par l'agent de développement (à vérifier,
pas à croire) :
- E-01 : lecture bornée 256 KiB, coupe au dernier \n si tronquée,
  aucune ligne inachevée parsée, truncated propagé à tous les
  champs et agrégé dans envelope.limitations, tests aux offsets
  exacts autour de MAX_READ_BYTES.
- E-02 : limite cgroup effective via mountinfo + /proc/self/cgroup,
  ancêtres visibles, minimum des memory.max finis, états
  limited/unlimited/unreadable/not_mounted/
  outside_visible_hierarchy/absent, memory.high séparé.
- E-03 : context.terminal_type (DÉCLARÉ) séparé de context.tty_path
  (LU), pseudo-conflit TERM sans tty supprimé, état conflit
  explicite dans modèle et JSON.
- E-04 : toutes les couches détectées en nœuds typés, détections
  dans Report et les 3 rendus, Host/noyau hôte/noyau UML/
  VisibilityBoundary distincts, linéarisation BFS explicite.
- E-05 : niveau d'arête = minimum des nœuds, provenance réelle
  (syscall:uname en repli), env seule = DÉCLARÉ, container=0
  rejeté, signature UML précise, cwd en échec = INCONNU motivé.
- E-06 : périmètre documenté, lot 1 = Linux GNU (dont Debian sous
  PRoot Termux), Termux natif Bionic = qualification ultérieure,
  FFI désactivées par gardes ABI.

Résultats annoncés : fmt/clippy OK, 57 tests (11 CLI + 8 core unit
+ 38 core intégration), 32 antérieurs conservés, build release OK.
Mesures PRoot aarch64 : collecte médiane 29,2 ms (cible 5 ms non
atteinte dans cet environnement, honnêtement rapporté), RSS
~728 KiB, subprocess_count 0. M-01 à M-10 et L-01/L-02 non touchés.

Vérification Muse déjà faite : head distant exact 37ec5b8, main
intacte, 57/57 tests reproduits en release, TERM sans tty ne
produit plus de conflit, terminal_type DÉCLARÉ et tty_path
INCONNU séparés en JSON réel.

Mandat d'audit :
1. Vérifier E-01 à E-06 dans le code, pas seulement les tests :
   chercher les cas limites non couverts (offsets de troncature,
   hiérarchies cgroup, combinaisons de couches, niveaux de preuve).
2. Chercher des défauts nouveaux introduits par le lot 1-sexies,
   en particulier dans le graphe multi-couches et l'état conflit.
3. Dire si les réserves M-01 à M-10 restent correctement en
   réserve ou si l'une devient bloquante après ce lot.
4. Verdict net : GO ou NO-GO pour passer à la tranche M + CI,
   puis clôture/fusion du lot 1. Aucune fusion sans validation
   de Rom.

Exactitude avant performance. Distinguer déclaré, démontré,
testé et inconnu, avec provenance.
