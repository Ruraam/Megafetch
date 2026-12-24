GO LOT 1 — MEGAFETCH, CŒUR STRATIGRAPHIQUE
Validé officiellement par Rom le 2026-12-23, conformément à la porte 0 v4
gelée le même jour et au mandat préparé, compléments de Rom intégrés.
Dépôt : https://github.com/Ruraam/Megafetch
Exécution des sous-lots 1A à 1E autorisée, dans l'ordre établi.

MegaFetch — Toutes les couches. Aucun chiffre inventé.
Mesuré · Empilé · Garanti · Agent-ready
Catégorie : explorateur stratigraphique de systèmes, pas un fetch de plus.

ÉTAT DE DÉPART
- Projet nouveau : aucun code. Dépôt documentaire Ruraam/Megafetch existant
  (main, porte 0 gelée) : le lire comme référence normative, ne rien y pousser.
- Travailler localement, branche de travail feat/lot1-core depuis ce main.
- Aucun push, aucune fusion, aucun tag, aucune release,
  aucune publication sans validation explicite de Rom.
- Lots 2 à 4 hors périmètre : capacités, explain, diff, compare, doctor,
  explore, live, ADN visuel, carte SVG. Ne rien en implémenter, même « au cas où ».

DÉCISIONS GELÉES (porte 0 v4)
- Nom MegaFetch, commande megafetch. Rust stable, zéro crate externe.
- Dépendances distinguées dans le rapport : zéro dépendance Cargo externe,
  bibliothèques liées au binaire (ldd ou équivalent), programmes externes
  (aucun en collecte standard). Ne revendiquer aucune indépendance vis-à-vis
  de libc sans preuve sur le binaire produit.
- Licence GPL-3.0 (fichier LICENSE complet, en-têtes SPDX dans les sources).
- Root jamais requis, dégradation honnête. Aucun réseau, aucune télémétrie, jamais.
- Plateformes lot 1 : Linux ARM64 et x86-64, Android/Termux.
  Références matérielles : Galaxy S24+ (Debian PRoot, Debian UML, Termux) et i7-860.
- Cibles mesurées, non promises : 5 ms, 1 Mio RSS, zéro sous-processus en
  collecte standard. Les mesurer et les rapporter ; ne pas les maquiller.
- Aucun unsafe sans justification préalable, écrite et mesurée.
- Les objectifs de performance ne prennent jamais le dessus sur l'exactitude
  des observations.

ARCHITECTURE
- Deux crates : megafetch-core (modèle, graphe, provenance, contradictions,
  mesures, enveloppe) et megafetch-cli (arguments, rendus). Sondes en modules
  du core au lot 1. Frontière interne stricte : le rendu ne lit que le modèle,
  il n'invente et ne collecte rien.
- Aucune API publique promise : le core est interne tant qu'il n'a pas deux
  consommateurs réels. Pas de publication de crate.
- Sondes testables sur fixtures : racine procfs/sysfs injectable en test,
  aucun test ne dépend de la machine qui l'exécute.

MODÈLE (lot 1A)
- Graphe stratigraphique : nœuds (hôte, noyau, environnements, services, shell,
  terminal), arêtes typées (runs_on, shares_kernel, intercepts_syscalls,
  mounts, depends_on, presents_via), chaque arête avec provenance.
- Chaque champ : valeur ou null, niveau MESURÉ / LU / DÉCLARÉ / INCONNU,
  source, méthode, fraîcheur, limites.
- Contradictions : objet conflict (champ, valeurs candidates, sources,
  fraîcheur, limites), jamais d'arbitrage silencieux. Une différence de
  périmètre n'est pas une contradiction (RAM hôte contre limite cgroup).
  os-release (distribution) et uname (noyau) ne sont jamais un conflit.
- Frontière de visibilité : le graphe se termine par un nœud explicite
  « au-delà : non observable depuis ce processus ». Couche inaccessible =
  INCONNU. Ne jamais prétendre à une visibilité complète sur l'hôte.
- Enveloppe de reproductibilité dans chaque rapport : version MegaFetch,
  version du schéma (schéma 1 au lot 1), sondes et versions, conditions de
  mesure, limitations, état de rédaction. Aucun identifiant de machine.

SONDES (lot 1B)
- Lecture directe /proc, /sys, variables d'environnement et appels système :
  zéro sous-processus en collecte standard, prouvé (aucun Command dans le
  chemin de collecte, vérification rapportée).
- Champs minimaux : système et distribution, noyau, architecture, CPU
  (modèle, cœurs visibles et affinité), mémoire (totale, libre, limite de
  périmètre si présente), disque du périmètre courant, uptime, shell,
  terminal, utilisateur et hostname (rédigibles, voir plus bas).
- Tout champ illisible ou absent = INCONNU avec la raison, jamais deviné.
- Robustesse : entrées absentes, tronquées, malformées ou volumineuses
  gérées sans panic ni allocation incontrôlée (lectures bornées, limites
  explicites, dégradation en INCONNU motivé).

STRATIGRAPHIE (lot 1C)
- Détecter avec preuve, par ordre de certitude décroissante et niveau affiché :
  natif, conteneur, PRoot (interception ptrace), noyau UML, Termux, SSH, CI.
- Chaque détection nomme ses indices et ses faux positifs connus ; un indice
  faible donne DÉCLARÉ ou INCONNU, jamais MESURÉ.
- Affichage par défaut : chemin linéarisé jusqu'au processus courant ;
  graphe complet dans le JSON.

RENDUS (lot 1D)
- Terminal sobre et lisible, responsive à la largeur, NO_COLOR respecté,
  repli ASCII, aucune animation au lot 1. Séquences de contrôle indésirables
  neutralisées dans toute chaîne issue du système avant affichage terminal.
- --json : schéma 1, graphe complet, conflits, enveloppe. Déterminisme :
  un modèle identique produit un JSON identique au bit près ; les variations
  légitimes entre deux collectes (temps, mémoire, fraîcheur) sont conservées
  et ne sont pas gommées pour fabriquer du déterminisme.
- --ai --budget N : contexte ciblé borné en taille, mêmes niveaux de preuve.
- --redact : liste d'autorisation (allowlist) fail-closed. Seuls les champs
  explicitement autorisés sortent ; tout champ nouveau ou inconnu est exclu
  par défaut. Test obligatoire : un champ non listé ne sort jamais.
- Autosobriété affichée dans chaque rendu, en distinguant : RSS instantanée
  et RSS maximale, temps de collecte et temps de rendu, démarrage à froid et
  à chaud quand ils sont mesurés. Nombre de sous-processus vérifié
  indépendamment (pas seulement déclaré par le code). Toute mesure
  indisponible reste INCONNU, jamais estimée en silence.

QUALIFICATION (lot 1E)
- cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings,
  cargo test --workspace, cargo test --workspace --release, cargo build --release.
- Zéro crate externe prouvé (cargo tree) ; bibliothèques liées au binaire
  rapportées séparément ; aucun unsafe ou justification préalable rapportée.
- Tests permanents obligatoires : contradiction réelle affichée, os-release/
  uname sans conflit, différence de périmètre sans conflit, frontière de
  visibilité, allowlist --redact, détections sur fixtures (natif, PRoot, UML,
  Termux, conteneur), champ absent = INCONNU motivé, entrées tronquées /
  malformées / volumineuses sans panic, neutralisation des séquences de
  contrôle, JSON déterministe à modèle identique, validité JSON, Unicode et
  échappements.
- Mesures rapportées en chiffres bruts avec méthode : temps médian et pire cas,
  RSS, taille du binaire, sur chaque environnement réellement exécuté.
  Ne jamais prétendre une mesure S24+ ou i7-860 non exécutée.
- Documentation EN/FR synchronisée : README, schéma JSON 1, limites connues.

RAPPORT FINAL ATTENDU
- Branche et commit final, compteurs de tests réels (ignorés inclus), résultats
  des cinq commandes, taille et SHA-256 du binaire, mesures brutes et méthode,
  environnements réellement testés, limitations restantes honnêtes.
- Liste explicite des interfaces et choix non spécifiés que tu auras dû trancher,
  pour validation par Rom.
- Aucune fusion, aucun lot 2, sans validation distincte de Rom. Audits
  indépendants sur le commit final avant toute fusion.
- Vision long terme conservée intégralement, sans travail anticipé :
  cartographie interactive, capacités, ADN visuel, mémoire, diagnostic,
  temps réel, partage SVG (lots 2 à 4).
