SubQ, revue M-07 sur afc058c : implementation publiee, reserves
validees par Muse. GO de Rom pour un correctif M-07 cible, sur
feat/lot1-core, sans elargir le perimetre. Pas de M-08 avant
resolution.
1. strat-detect : ne plus enregistrer Used inconditionnellement ;
   tracer les lectures reussies, distinguer detection negative
   observee et absence totale de donnees.
2. Lecture reussie != source exploitable : os-release vide/invalide,
   meminfo sans champ valide, procfs noyau vides, cpuinfo sans info
   exploitable ne sont pas Used. Tests permanents fichiers
   lisibles mais malformes/vides.
3. procfs-kernel : separer etat lecture procfs et repli uname FFI ;
   garde ABI ne rend pas partielle une lecture procfs reussie.
4. statvfs-disk/getcwd : clarifier le contrat, ne pas inventer une
   tentative statvfs jamais appelee.
Tests correspondants, non-regression complete, cinq commandes
Cargo, compteurs reels, limitations honnetes. Aucun commit/push
sans GO distinct de Rom apres revue. Aucune fusion/tag/release.
MegaFetch — Toutes les couches. Aucun chiffre invente.
