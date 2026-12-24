SubQ, audit indépendant ChatGPT du lot 1-sexies sur 37ec5b8 :
NO-GO tranche M, vérifié par Muse (mountinfo unwrap_or_default,
read_to_string_trim perdant la troncature). E-03 et E-06 clos,
E-05 validé. Rom valide un lot 1-septies ciblé sur les reliquats.

GO lot 1-septies — reliquats E-01/E-02/E-04, sur feat/lot1-core.
Les 57 tests existants sont conservés ; chaque correctif ajoute sa
non-régression permanente. M-01 à M-10 et L-01/L-02 restent en
réserve, ne rien corriger d'autre au passage.

E-01 Propagation systématique de la troncature : chaque champ,
y compris INCONNU et replis, conserve les limites de la lecture
qui l'a produit. Cas nommés : cpu.model introuvable après lecture
tronquée, cpu.affinity, branche inconnue d'uptime, hostname et
shell via read_to_string_trim (remplacer par la lecture méta ou
propager). Un INCONNU après troncature ne doit jamais être
indistinguable d'un champ absent. Tests dédiés par cas.

E-02 États cgroup réellement discriminés : erreur de lecture de
mountinfo = unreadable, jamais not_mounted ; montage cgroup2 sans
entrée 0:: = état explicite, pas de repli v1 silencieux ;
missing exploité dans la décision finale, absent distinct de
not_mounted ; plusieurs montages cgroup2 : essayer les candidats
jusqu'à racine compatible, ou état motivé si aucun ne correspond.
Aucune absence d'observation transformée en preuve d'absence de
limite. Fixtures : mountinfo illisible, 0:: absent, montages
multiples, hiérarchies partielles.

E-04 Qualification graphe : nœuds de service SSH/CI présents dans
le parcours terminal ou exclusion explicitement documentée et
testée ; combinaisons de couches sans imbrication démontrée
testées (nœuds frères, aucune arête inventée) ; détection UML par
hostfs seul : niveau et libellé reflétant le faux positif possible.

Cinq commandes Cargo, compteurs réels, commit poussé sur la
branche, limitations restantes honnêtes. Ré-audit Muse puis
ChatGPT du nouveau head, tranche M + CI seulement après GO des
deux audits et validation de Rom.

Aucune fusion sur main, aucun tag, aucune release. Lots 2 à 4
strictement hors périmètre. Aucun état d'observation inventé.

MegaFetch — Toutes les couches. Aucun chiffre inventé.
