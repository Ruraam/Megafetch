# Audit Muse — MegaFetch lot 1-bis, 5868472

Date : 2026-12-23. Branche `feat/lot1-core` poussée, head distant
586847282e6f89e29f5b75585993ea1a8c220900 exact, main inchangée 2492e0a.
Écart de provenance : le parent lot 1 poussé est 0376c70, pas le
1efc79a rapporté localement (historique recréé/rebasé avant push).

## Reproduit par Muse (x86-64, environnement Muse)
- fmt OK, clippy -D warnings OK, 25/25 tests debug et release, 0 ignoré.
- Binaire release x86-64 : 560 400 o, lié libc/libgcc seulement.
  Cargo.lock : 2 paquets du workspace, zéro crate externe. SPDX partout.
- strace -f : seul l'execve initial, aucun clone/fork/execve enfant.
  Zéro sous-processus prouvé au runtime ici.
- Sorties terminal/JSON/AI/redact conformes en surface ; conflits
  hostname et TERM rapportés sans arbitrage ; séquences de contrôle
  neutralisées en littéral \x1b ; erreurs CLI en code 2 ; budget AI
  respecté en octets.

## Constats
1. MAJEUR — panic sur environnement non-UTF-8. Env::from_system utilise
   std::env::vars() (probe/mod.rs:61), qui panique si une variable
   n'est pas Unicode. Reproduit : BAD=\xff\xfe -> abort, rc -6.
   Viole « sans panic » du mandat. Correctif : vars_os + perte explicite.
2. MAJEUR (conditionnel) — unsafe sans garde ABI. Les 4 blocs FFI
   (statvfs disk.rs:94/100, uname os.rs:291/292) sont propres sur
   Linux glibc aarch64/x86-64 : buffers zéro-initialisés, rc vérifié,
   saturating_mul, chaînes bornées au NUL. Mais aucune garde cfg :
   compilé pour un ABI au layout différent (32-bit, macOS utsname
   5x256), la libc écrirait hors du buffer. Le risque n'est pas une
   valeur fausse, c'est un débordement. Maintien recommandable
   uniquement avec gardes target_os/target_arch/target_pointer_width
   et repli INCONNU hors ABI prouvée, assertions de taille.
   Bionic/Termux : layouts probablement identiques, non prouvés.
3. MOYEN — lectures non bornées. read_to_string = fs::read_to_string
   sans plafond (probe/mod.rs) ; le test « volumineux » 256 KiB ne
   borne rien. Allocation incontrôlée possible sur fichier hostile.
4. MOYEN — autosobriété incomplète dans le produit : VmRSS seulement,
   pas de VmHWM (pic, même fichier /proc/self/status) ; temps de
   rendu non isolé ; exec_time_us nomme encore un temps de collecte.
5. MOYEN — schéma JSON 1 non documenté EN/FR ; seul le rapport de
   qualification FR existe. README non synchronisé avec le code.
6. MINEUR — cpu.cores_visible nomme l'affinité (cores_allowed serait
   exact) ; --redact ignore silencieusement les noms de champs
   inconnus (faute de frappe = sortie vide sans avertissement) ;
   utilisateur affiché « 0 » (euid) en niveau LU sans étiquette ;
   taille binaire aarch64 inchangée au octet près non expliquée.

## Verdict
Pas de clôture en l'état. Fondation saine et honnête, un lot 1-ter
correctif ciblé suffit : vars_os, gardes ABI + assertions, lectures
bornées, VmHWM, doc schéma EN/FR, noms/avertissements. Aucune
fusion avant correctif et ré-audit du nouveau head.
