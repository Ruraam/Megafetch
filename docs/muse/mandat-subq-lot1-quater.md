SubQ, ré-audit Muse du lot 1-ter terminé sur a8d9fdf : GO clôture
du lot 1, 27/27 tests reproduits, correctifs vérifiés. Rom décide de
corriger les réserves mineures avant clôture et fusion.

GO lot 1-quater — réserves mineures uniquement, sur feat/lot1-core.
Les 27 tests existants sont conservés intégralement.

1. Troncature structurée : le marqueur [TRONQUÉ: ...] ne doit plus
   vivre dans le contenu lu. La lecture bornée remonte l'information
   de troncature jusqu'à la provenance du champ concerné (limite
   explicite, ex. truncated=true / lecture plafonnée à 256 KiB),
   dans les trois rendus. Aucune valeur observée ne doit contenir le
   marqueur. Test permanent sur fixture dépassant le plafond,
   vérifiant valeur propre et limite présente.

2. Collecte PRoot ~10,5 ms médiane (cible 5 ms) : diagnostiquer
   avant d'optimiser. Mesure A/B dans le même environnement et la
   même session entre le binaire 5868472 (collecte médiane rapportée
   1,78 ms) et a8d9fdf, runs alternés, médianes et pires temps bruts.
   Décomposition par sonde si nécessaire, en instrumentation de
   rapport uniquement, sans nouveau champ public. Identifier la
   cause : régression réelle d'un correctif 1-ter, variance
   d'environnement, ou chemins fallback. Corriger uniquement si une
   régression réelle est démontrée, sans optimisation prématurée ni
   perte d'exactitude ; sinon documenter la variance avec les
   mesures. Aucun chiffre maquillé.

3. Documentation synchronisée : schéma JSON 1 et rapport de
   qualification mis à jour avec les deux points ci-dessus, limites
   restantes honnêtes. Qualification Termux/UML/i7-860 toujours
   séparée, aucune validation non exécutée revendiquée.

Relancer les cinq commandes Cargo, rapporter compteurs réels,
mesures brutes A/B, commit final poussé sur la branche, limitations
restantes. Ré-audit Muse du nouveau head, puis clôture et fusion
sur validation de Rom.

Aucune fusion sur main, aucun tag, aucune release. Lots 2 à 4
strictement hors périmètre. Exactitude avant performance.

MegaFetch — Toutes les couches. Aucun chiffre inventé.
