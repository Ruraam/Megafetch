# MegaFetch — mandat lot 2 : capacités + `explain`

Date : 2026-12-30. GO Rom : « go » après v0.1.1 publiée (référence stable).
Base : `main @ fdd8a8a` (v0.1.1, CI verte, 130 tests). Branche de travail :
`feat/lot2-capabilities-explain`. Aucune fusion, aucun tag, aucune release
sans GO distinct de Rom. Rapport avant commit/push, revue ChatGPT, puis GO
distincts commit/push, fusion, v0.2.0.

## Périmètre (porte 0 v4, lot 2)

1. **Cartographie des capacités en quatre états** : `✓ testé`,
   `◐ déclaré/lu`, `✗ absent testé`, `? inconnu`. Chaque capacité porte
   provenance (source, méthode, fraîcheur, limites), comme les champs du
   lot 1. Aucun état d'observation inventé : une absence d'observation
   n'est jamais une preuve d'absence.
2. **Commande `explain`** : preuves inspectables. `megafetch explain
   <champ|capacité>` affiche comment la valeur a été obtenue : source,
   méthode, niveau (MESURÉ/LU/DÉCLARÉ/INCONNU), limites, contradictions
   éventuelles non arbitrées. Sans argument : liste des sujets explicables.
3. Rendu terminal fr/en (catalogue i18n existant, `--lang` respecté,
   NO_COLOR respecté), JSON et AI : clés anglaises stables, schéma
   versionné mis à jour de façon rétrocompatible ou versionnée
   explicitement, `--redact` fail-closed étendu aux nouveaux champs
   (allowlist, nouveaux champs exclus par défaut).
4. Zéro dépendance ajoutée, zéro sous-processus en collecte standard,
   aucun réseau, root jamais requis, sanitizer avant styles.

## Hors périmètre

Lots 3 (diff/compare/doctor) et 4 (explore/live/ADN visuel/SVG),
binaire aarch64, refonte opportuniste, changement de contrat JSON
existant sans versionnage explicite.

## Preuves exigées

- Tests permanents : quatre états, explain champ connu/inconnu/absent,
  redact des nouveaux champs, JSON valide schéma, fr/en, budget AI.
- fmt/clippy/tests debug+release `--locked`, compteurs réels.
- Exemples réels de sorties terminal fr/en et `explain`.
- Mesure autosobriété avant/après (collecte, rendu, RSS, binaire).
