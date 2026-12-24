# MegaFetch — concept porte 0

**Demandé par Rom le 2026-12-23. Rien lancé, rien transmis à SubQ.**

> MegaFetch — Toutes les couches. Aucun chiffre inventé.
> **M**esuré · **E**mpilé · **G**aranti · **A**gent-ready

## Le constat franc

Le fetch classique est saturé : Fastfetch couvre déjà 75+ modules, Linux/macOS/Windows/BSD/Android, logos image et config JSONC ; même le logo distro en 3D rotatif existe déjà (areofyl/fetch). Un MegaFetch qui serait « un logo plus gros avec plus de lignes » ne serait ni méga, ni jamais vu.

La nouveauté doit venir du terrain de Rom, que personne ne sert : **les machines en couches** — Android → PRoot ou UML → Debian → shell — et de la doctrine Ruraam : sobriété mesurée, provenance, aucun chiffre inventé.

## Les 5 idées qui n'existent pas ensemble ailleurs

### 1. Stratigraphie (l'empilement réel)
Détecter et montrer chaque couche avec sa preuve, pas une devinette :
hôte Android 16 (S24+) → PRoot (ptrace) ou noyau UML 7.2 → Debian 13 ARM64 → shell/terminal.
Même moteur pour : bare metal, VM, conteneur, WSL, Termux, SSH, CI.
Chaque couche affiche ce qu'elle coûte quand c'est mesurable (ex. latence fork+exec).

### 2. Provenance par champ (doctrine SPYK appliquée au fetch)
Chaque donnée porte son niveau : `MESURÉ` (sondé à l'instant), `LU` (/proc, /sys, API OS),
`DÉCLARÉ` (config, variable d'environnement), `INCONNU` (affiché comme tel, fail-closed).
Fini le GPU deviné, la résolution inventée, le « 8 cœurs » qui en cache 4+4.

### 3. Le fetch qui se mesure lui-même
Pied d'affichage obligatoire : temps d'exécution, nombre de fork/exec (objectif : **zéro** —
lecture directe /proc et /sys, aucun sous-processus), RSS, taille du binaire.
« Ce fetch : 1,8 ms · 0 fork · 312 Kio » — chiffres d'exemple ici, mesurés en vrai dans le produit.
Budget porte 0 à fixer par Rom (proposition : < 5 ms et < 1 Mio RSS sur S24+ et i7-860).

### 4. Diff et santé, pas seulement de l'info
- `megafetch diff` : ce qui a changé depuis le dernier passage (noyau, paquets, RAM libre, disque) — mémoire locale, hors ligne.
- Anomalies expliquées avec seuils : disque > 90 %, swap qui thrash, batterie chaude, service en échec, processus dominant. Inconnu = dit inconnu.
- `megafetch compare A B` : i7-860 contre S24+, avant/après debloat URAAM — le fetch devient instrument, cousin de Ruraam Bench/Proof sans les remplacer.

### 5. Agent-ready et partageable sans fuiter
- `--json` schéma versionné ; `--ai --budget N` contexte ciblé pour agent IA (esprit SSE de SPYK).
- `--redact` : masque hostname, IP, numéros de série avant screenshot ; carte SVG générée localement.
- Rendu moderne en repli gracieux : Kitty graphics / Sixel si dispo, sinon demi-blocs truecolor, sinon ASCII ; responsive à la largeur, `NO_COLOR` respecté, animation courte et désactivable, mode live uniquement sur demande.

## Technique proposée (à valider)
- Rust stable, zéro dépendance externe (comme ZYQ), aucun `unsafe` sauf justification mesurée.
- Cibles d'abord : Debian ARM64 (PRoot + UML) et Android/Termux sur S24+, Debian x86-64 sur i7-860. macOS/Windows/BSD ensuite seulement.
- Aucun compte, aucun réseau, aucune télémétrie. Jamais.

## Porte 0 (proposition, avant tout code produit)
1. Figer la maquette des 3 vues : Stratigraphie / Sobriété / JSON agent.
2. Lister les sondes couche par couche avec leur preuve de détection (PRoot, UML, conteneur, VM) et leurs faux positifs connus.
3. Fixer les budgets chiffrés (temps, RSS, taille binaire, zéro fork) et le protocole de mesure sur S24+ et i7-860.
4. Lot 1 seulement après GO de Rom : squelette Rust + sondes Debian/Android + les 3 vues, tests dès le premier code, audits croisés avant fusion.

## Hors périmètre tant que Rom n'a pas tranché
Dépôt distant, nom définitif, publication, transmission à SubQ, intégration DebAI/URAAM.

---

## Consolidation v2 — suggestions reçues le 2026-12-23, évaluées par Muse

Source : texte collé par Rom (voix d'un autre assistant, propositions antérieures non présentes
dans ce fil). Traité comme un apport à évaluer, pas comme une validation de Rom.

### Repris tels quels
- **Cartographie des capacités** : ce que la machine peut effectivement faire (Wayland, Vulkan,
  mémoire partagée, KVM…), crucial pour Debian sous Android.
- **Exploration des preuves** : chaque champ inspectable (source, méthode, limites, fraîcheur).
  MegaFetch devient auditable lui-même.
- **Commandes par intention** : aperçu, `explore`, `live`, `diff`, `compare`, `doctor`.
- **Vigilance performances** : 5 ms / 1 Mio RSS = cibles à mesurer sur S24+ et i7-860,
  pas des exigences bloquantes avant la première mesure réelle. Collecte standard sans
  sous-processus distinguée des benchmarks optionnels, explicitement étiquetés et chiffrés.

### Repris avec garde-fous (réserves Muse)
- **Dix « piliers » = trop pour des piliers.** Quatre piliers cœur : Stratigraphie, Provenance,
  Autosobriété, Agent-ready. Les six autres (cartographie, ADN visuel, mémoire, diagnostic,
  temps réel, confidentialité) sont des fonctions, séquencées en lots. Sinon MegaFetch naît
  comme une usine et meurt comme les fetchs qu'il remplace.
- **Capacités en quatre états, jamais deux** : `✓ testé` (exercé réellement), `◐ déclaré/lu`
  (présent mais non exercé), `✗ absent testé`, `? inconnu`. Un pilote Vulkan présent ne prouve
  pas un device fonctionnel ; un test coûteux ou à effet de bord est opt-in et annoncé.
- **`proof` renommé `explain`** : `megafetch explain <champ>`. Évite la collision avec
  Ruraam Proof (`rproof`), qui reste l'outil de preuves d'affirmations ; MegaFetch explique
  ses propres champs, il ne certifie rien.
- **ADN visuel défini ou supprimé** : empreinte graphique déterministe calculée localement
  depuis des traits non sensibles (couches, architecture, capacités) — jamais un identifiant
  de machine. En mode `--redact`, l'ADN est recalculé sur les traits publics ou masqué,
  sinon il devient un fingerprint traçable, l'inverse de la confidentialité promise.
- **Temps réel et exploration = opt-in strict** : jamais dans l'aperçu par défaut, coût affiché
  en continu dans `live` (l'autosobriété s'applique aussi à la surveillance).
- **Mémoire locale bornée** : historique `diff` plafonné en taille, effaçable (`megafetch forget`),
  jamais synchronisé, aucun réseau.

### Séquencement proposé (chaque lot sur GO de Rom)
- **Lot 1 — le cœur** : stratigraphie Debian/Android (PRoot, UML, Termux, natif), provenance
  par champ, autosobriété mesurée, `--json`/`--ai`, `--redact`. Budgets mesurés, pas promis.
- **Lot 2 — capacités + `explain`** : cartographie des capacités en quatre états, preuves inspectables.
- **Lot 3 — mémoire + diagnostic** : `diff`, `compare`, `doctor`.
- **Lot 4 — expérience** : `explore` interactif, `live`, ADN visuel, carte SVG partageable.
