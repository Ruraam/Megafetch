# MegaFetch — fiche porte 0 v3 (candidate au gel, en attente du GO de Rom)

> MegaFetch — Toutes les couches. Aucun chiffre inventé.
> **M**esuré · **E**mpilé · **G**aranti · **A**gent-ready
> Catégorie : **explorateur stratigraphique de systèmes**, pas un fetch de plus.

Rien n'est lancé, aucun dépôt créé, rien transmis à SubQ. Cette fiche fige le concept
si Rom la valide ; elle ne vaut pas autorisation de développement.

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
  Exemples de vrais conflits : `os-release` contre `uname`, CPU `/proc` contre sysfs,
  `TERM` déclaré contre tty réel.

## 4. Reproductibilité des observations
Chaque rapport embarque une enveloppe : version MegaFetch, version du schéma, sondes
utilisées et leurs versions, conditions de mesure, limitations rencontrées, état de
rédaction. `compare` et `diff` refusent ou signalent explicitement toute comparaison
entre schémas/sondes incompatibles. Aucun identifiant de machine dans l'enveloppe.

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

## 8. Décisions qui appartiennent à Rom au gel
1. Nom définitif : MegaFetch (commande `megafetch`) ou autre.
2. Cibles lot 1 : S24+ (PRoot + UML + Termux) et i7-860, macOS/Windows/BSD ensuite.
3. Budgets comme cibles mesurées : 5 ms / 1 Mio RSS / zéro fork en collecte standard.
4. Gel de cette fiche = porte 0 franchie, sans que cela lance le lot 1.
