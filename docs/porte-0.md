# MegaFetch — fiche porte 0 v4 (gelée par Rom le 2026-12-23, licence GPL-3.0)

> MegaFetch — Toutes les couches. Aucun chiffre inventé.
> **M**esuré · **E**mpilé · **G**aranti · **A**gent-ready
> Catégorie : **explorateur stratigraphique de systèmes**, pas un fetch de plus.

Porte 0 gelée par Rom le 2026-12-23 avec licence GPL-3.0. Dépôt documentaire
Ruraam/Megafetch créé à sa demande le même jour ; aucun code, rien transmis à
SubQ : le gel ne vaut pas autorisation de développement du lot 1.

## 1. Quatre piliers cœur
1. **Stratigraphie** — les couches réelles du système, en graphe prouvé (voir §2).
2. **Provenance** — chaque champ porte son niveau : `MESURÉ` / `LU` / `DÉCLARÉ` / `INCONNU`,
   sa source, sa méthode, sa fraîcheur, ses limites. Inspectable par `megafetch explain <champ>`.
3. **Autosobriété** — MegaFetch se mesure lui-même et l'affiche : temps, fork/exec
   (collecte standard : zéro sous-processus), RSS, taille. Budgets 5 ms / 1 Mio RSS =
   cibles à mesurer sur S24+ et i7-860, non bloquantes avant la première mesure réelle.
   Benchmarks optionnels opt-in, étiquetés, coût annoncé.
4. **Agent-ready** — `--json` schéma versionné, `--ai --budget N`, `--redact` sans fuite.

Fonctions séquencées, pas piliers : capacités, ADN visuel, mémoire/diff, diagnostic,
temps réel, exploration interactive, confidentialité avancée.

## 2. Stratigraphie en graphe (pas un empilement linéaire)
- Nœuds : hôte, noyau, environnements (PRoot, UML, Termux, conteneur, VM, WSL, SSH, CI),
  services, shell, terminal.
- Arêtes typées, chacune avec provenance et niveau de preuve : `runs_on`, `shares_kernel`,
  `intercepts_syscalls` (ptrace/PRoot), `mounts`, `depends_on`, `presents_via` (Wayland…).
- Plusieurs environnements coexistent et partagent des ressources : le modèle est un graphe
  (listes d'adjacence, ordre déterministe, cycles gérés), pas une chaîne.
- Affichage par défaut : le chemin linéarisé jusqu'au processus courant (lisible en un coup
  d'œil) ; le graphe complet vit dans `--json` et, plus tard, `explore`.

## 3. Contradictions affichées, jamais arbitrées en silence
- Si deux sources se contredisent sur le même champ et le même périmètre, MegaFetch affiche
  la contradiction : valeurs candidates, sources, fraîcheur, limites. Aucun choix arbitraire.
- Objet `conflict` dans le JSON ; marqueur visible dans le terminal ; `explain` détaille.
- Distinction normative : une différence de périmètre n'est pas une contradiction
  (RAM hôte 12 Gio contre limite cgroup 4 Gio = deux couches, pas un conflit).
  Exemples de vrais conflits : hostname `/proc/sys/kernel/hostname` contre `$HOSTNAME`,
  nombre de CPU `sched_getaffinity` contre `/proc/cpuinfo`, `TERM` déclaré contre tty réel.
  `os-release` (distribution) et `uname` (noyau) décrivent deux choses différentes :
  ce n'est pas un conflit, et MegaFetch ne doit jamais le présenter comme tel.

## 4. Reproductibilité des observations
Chaque rapport embarque une enveloppe : version MegaFetch, version du schéma, sondes
évaluées avec leur version, état (`utilisée`/`partielle`/`désactivée`/`illisible`) et motif,
conditions de mesure, limitations rencontrées, état de rédaction. `compare` et `diff`
refusent ou signalent explicitement toute comparaison entre schémas/sondes
incompatibles. Aucun identifiant de machine dans l'enveloppe.

## 5. Moteur séparé du rendu
```text
Sondes natives (Linux · Android · autres)
        ↓
MegaFetch Core — graphe stratigraphique · provenance · contradictions · mesures
        ↓  modèle de données unifié (le rendu n'invente rien)
Terminal · JSON/IA · explorateur interactif · SVG/rapport
```
- Frontière interne dès le lot 1 (esprit core/CLI de ZYQ), mais **aucune API publique
  promise** avant deux consommateurs réels : doctrine Ruraam, pas de framework prématuré.
  La réutilisation dans DebAI/URAAM/BubbleOS reste une possibilité, pas un engagement.

## 6. Capacités en quatre états
`✓ testé` (exercé) · `◐ déclaré/lu` (présent, non exercé) · `✗ absent testé` · `? inconnu`.
Un test coûteux ou à effet de bord est opt-in et annoncé avant exécution.

## 7. Séquencement (chaque lot sur GO distinct de Rom)
- **Lot 1 — cœur** : graphe stratigraphique Debian/Android (natif, PRoot, UML, Termux),
  provenance, contradictions, autosobriété mesurée, enveloppe de reproductibilité,
  `--json`/`--ai`/`--redact`. Rust stable, zéro dépendance externe, aucun réseau ni compte.
- **Lot 2 — capacités + `explain`** : cartographie quatre états, preuves inspectables.
- **Lot 3 — mémoire + diagnostic** : `diff` (historique local borné, effaçable, jamais
  synchronisé), `compare`, `doctor`.
- **Lot 4 — expérience** : `explore` interactif, `live` opt-in à coût affiché, ADN visuel
  (traits non sensibles, recalculé ou masqué en `--redact`), carte SVG partageable.

## 8. Trois précisions normatives (v4)
- **Frontière de visibilité** : une couche inaccessible depuis l'environnement courant
  reste `INCONNU`. Le graphe se termine par une frontière explicite (« au-delà : non
  observable depuis ce processus ») ; MegaFetch ne prétend jamais à une visibilité
  complète sur l'hôte, et aucun privilège root n'est requis — dégradation honnête.
- **Contradictions** : voir §3, exemple `os-release`/`uname` corrigé.
- **`--redact` en liste d'autorisation (allowlist), fail-closed** : seuls les champs
  explicitement autorisés sortent ; tout champ nouveau ou inconnu est exclu par défaut.
  Pas de liste de données sensibles à masquer, qui fuirait au premier champ oublié.

## 9. Décisions au gel (recommandations, arbitrage Rom)
| Décision | Recommandation |
|---|---|
| Nom | MegaFetch, commande `megafetch` |
| Langage | Rust stable, zéro dépendance externe |
| Privilèges | root non requis, dégradation honnête |
| Premières plateformes | Linux ARM64 et x86-64, Android/Termux (S24+ et i7-860 références) |
| Cibles mesurées | 5 ms, 1 Mio RSS, zéro sous-processus en collecte standard |
| Réseau et télémétrie | aucun, jamais |
| Licence | **GPL-3.0, arbitrée par Rom le 2026-12-23** (Muse recommandait MIT pour l'embarquement ; Rom a choisi la protection contre les forks propriétaires). |

Porte 0 franchie par ce gel. Lot 1 uniquement sur GO distinct de Rom.

## 10. Amendement lot 1 (autorisé par Rom, 2026-12-23)

Ce qui précède reste le texte gelé de la porte 0 ; cet amendement le synchronise
avec l'implémentation du lot 1, sans le réécrire.

- **Conflits (§3)** : un vrai conflit est un état explicite `conflit` du champ
  (pas `INCONNU` : les valeurs connues restent connues et divergentes), avec objet
  `conflict` (candidats, sources, fraîcheur, limites) et aucun arbitrage. Le niveau
  du champ en conflit est le minimum des niveaux candidats. Une différence de
  périmètre n'est pas un conflit : `cpuinfo` (CPU exposés) contre affinité du
  processus (`Cpus_allowed_list`) = deux périmètres, pas un conflit.
- **Terminal** : `context.terminal_type` (DÉCLARÉ : TERM/TERM_PROGRAM/COLORTERM)
  et `context.tty_path` (LU : liens fd 0/1/2) sont deux champs distincts ; un TERM
  sans tty n'est pas un conflit. Un vrai conflit tty (fds pointant vers des ttys
  différents) est un état `conflit` explicite.
- **Graphe** : toutes les couches détectées sont des nœuds typés (aucune élection
  par priorité) ; les imbrications ne sont ajoutées que si prouvées ; `Host`,
  noyau hôte, noyau UML et frontière de visibilité sont distincts ; la
  linéarisation est un parcours explicite (BFS, arêtes triées), jamais l'ordre
  d'insertion.
- **Niveaux** : variable d'environnement seule = DÉCLARÉ, jamais LU ; le niveau
  d'une arête est le minimum des niveaux reliés ; la provenance reflète
  l'observation réelle (`syscall:uname` quand c'est le repli).
- **Plates-formes** : le lot 1 supporte Linux GNU, dont Debian sous PRoot dans
  Termux, et UML. **Termux natif (Bionic) est un sous-lot de qualification
  ultérieur** : `statvfs`/`uname` y sont désactivées par gardes ABI et les champs
  concernés restent `INCONNU` motivés, sans activation par analogie.
- **Troncature** : une lecture bornée tronquée ne livre jamais de ligne inachevée ;
  la troncature est portée par la provenance du champ (`truncated=true`,
  plafond 256 KiB) et agrégée dans `envelope.limitations`, jamais dans la valeur.
