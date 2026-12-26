SubQ, GO de Rom : lot M-C, M-05 uniquement (robustesse des
parseurs), sur feat/lot1-core base 3cd2788. Audit complet Muse
GO, 91 tests conservés.

Six axes, sous-items atomiques, un parseur à la fois, fixture et
non-régression permanente par cas, formats valides préservés,
entrée invalide = valeur correcte justifiée ou INCONNU, jamais
de valeur précise absurde :
1. uptime : "1e300" ne doit plus saturer en u64::MAX LU ; parser
   la partie entière décimale ou borner strictement.
2. cpuset : chevauchements dédupliqués ("0-3,2-5" = 6),
   séparateurs seuls rejetés (" , " != 0).
3. fallback affinité CPU : ne plus publier le compte cpuinfo
   sous affinity_allowed_count ; INCONNU ou champ séparé.
4. meminfo : vérifier l'unité kB ("MemTotal: 8 MB" != 8 kib).
5. os-release : quoting conforme (\" \\ \$ \`), clé vide rejetée.
6. ELF : class et endianness pris en compte, EM_PPC/EM_PPC64
   corrects, architecture noyau non déduite du binaire MegaFetch
   sans limite explicite.

Hors périmètre : M-07, M-08, M-09, L-01/L-02, D-03/D-04.
Tests ciblés puis non-régression complète, cinq commandes Cargo,
compteurs réels, limitations honnêtes, rapport avant clôture.
Aucun commit ni push sans GO distinct de Rom après revue.
Aucune fusion, tag ni release.

MegaFetch — Toutes les couches. Aucun chiffre inventé.
