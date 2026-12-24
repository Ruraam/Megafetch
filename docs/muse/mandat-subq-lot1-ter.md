SubQ, audit Muse du lot 1-bis terminé sur le head poussé 5868472
(main inchangée 2492e0a). Reproduit : fmt/clippy propres, 25/25 tests
debug et release, zéro crate externe, strace sans aucun processus
enfant. Verdict : pas de clôture en l'état.

GO lot 1-ter — correctif ciblé uniquement, sur feat/lot1-core.
Les 25 tests existants sont conservés intégralement.

Arbitrage unsafe de Rom : maintien VALIDÉ sous gardes ABI strictes.

1. Panic environnement non-UTF-8 (majeur, reproduit par Muse :
   variable \xff\xfe -> abort). Remplacer std::env::vars() par
   vars_os avec conversion explicite et perte documentée. Test
   permanent avec variable non-UTF-8.

2. Gardes ABI des 4 blocs unsafe statvfs/uname : n'activer le FFI que
   sur les ABI prouvées (Linux, pointeurs 64-bit, aarch64/x86-64),
   repli INCONNU motivé partout ailleurs, assertions de taille de
   structure à la compilation. Bionic/Termux non prouvé = repli
   INCONNU jusqu'à qualification réelle, pas d'activation par analogie.

3. Lectures de fichiers bornées : plafond explicite par lecture,
   troncature signalée dans les limites du champ, test avec fichier
   dépassant le plafond.

4. Autosobriété : ajouter VmHWM (pic RSS) à côté de VmRSS, isoler le
   temps de rendu ou documenter pourquoi il ne l'est pas, renommer
   exec_time_us en nom exact de ce qui est mesuré.

5. Documentation : schéma JSON 1 documenté EN/FR (champs, niveaux,
   enveloppe, conflits, redact), README synchronisé avec l'état réel,
   limites connues à jour.

6. Mineurs : cpu.cores_visible renommé en nom exact de l'affinité
   (schéma 1 non publié, renommage libre), --redact avertit sur les
   noms de champs inconnus, utilisateur euid étiqueté comme tel,
   expliquer la taille du binaire aarch64 inchangée entre lot 1 et
   1-bis, confirmer pourquoi le parent poussé est 0376c70 et non le
   1efc79a rapporté.

Relancer les cinq commandes Cargo, rapporter compteurs réels,
mesures brutes, commit final poussé sur la branche, limitations
restantes. Ré-audit Muse du nouveau head avant toute fusion.

Aucune fusion sur main, aucun tag, aucune release. Lots 2 à 4
strictement hors périmètre. Exactitude avant performance.

MegaFetch — Toutes les couches. Aucun chiffre inventé.
