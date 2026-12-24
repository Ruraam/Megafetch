SubQ, ré-audit ChatGPT du lot 1-septies sur 89d2a12 : NO-GO,
deux reliquats, vérifiés par Muse (66/66 tests reproduits,
E-04 validé). Rom valide un lot 1-septies-bis ciblé.

GO lot 1-septies-bis — reliquats E-01/E-02, sur feat/lot1-core.
Les 66 tests existants sont conservés sauf l'attente du test
e02_partial_hierarchy_missing_ancestor_reported, à revoir comme
ci-dessous. M-01 à M-10 et L-01/L-02 restent en réserve.

E-01 branches hostname : le conflit procfs/$HOSTNAME conserve
truncated=true dans le candidat procfs et dans la provenance du
champ en conflit ; le repli uname après lecture procfs tronquée
sans valeur conserve la limite de cette lecture. Tests permanents
sur les deux branches.

E-02 hiérarchie partielle : distinguer limite observée sur les
ancêtres visibles et limite effective démontrée. En présence d'un
ancêtre manquant : ne jamais annoncer unlimited, ne jamais
présenter le minimum visible comme limite effective certaine
(valeur INCONNU ou état partiel explicite, observations partielles
conservées en provenance). Même règle pour soft_fields, qui ne
doit plus ignorer chain.missing. Revoir l'attente du test de
hiérarchie partielle en conséquence, tests permanents hard et soft.

Cinq commandes Cargo, compteurs réels, commit poussé sur la
branche, limitations restantes honnêtes. Ré-audit Muse puis
ChatGPT du nouveau head, tranche M + CI seulement après GO des
deux audits et validation de Rom.

Aucune fusion sur main, aucun tag, aucune release. Lots 2 à 4
strictement hors périmètre. Aucun état d'observation inventé.

MegaFetch — Toutes les couches. Aucun chiffre inventé.
