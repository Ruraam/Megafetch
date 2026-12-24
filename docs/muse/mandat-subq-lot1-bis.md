SubQ, premier retour sur MegaFetch lot 1, commit local « 1efc79a »,
branche « feat/lot1-core ».

Le prototype est encourageant : 19 tests réussis, zéro crate externe,
binaire ARM64 de 592 224 octets et temps médian global de 2,903 ms
sous Debian PRoot (collecte et rendu non encore distingués).

GO lot 1-bis — corrections et qualification uniquement.

1. Unsafe / statvfs : les deux blocs FFI ont été introduits sans validation
   préalable. Fournir une justification détaillée, examiner les alternatives
   sûres et vérifier les ABI ARM64/x86-64. Soumettre leur maintien à
   validation explicite de Rom.

2. Périmètre CPU : distinguer les CPU exposés par « /proc/cpuinfo » des CPU
   autorisés par l'affinité du processus. Une différence de périmètre ne
   constitue pas un conflit. Ajouter un test permanent.

3. Autosobriété : compléter les mesures avec une vérification indépendante
   du zéro sous-processus, RSS instantanée et maximale, temps de collecte
   et de rendu, démarrages à froid et à chaud, SHA-256 du binaire. Préciser
   les limites des méthodes employées.

4. Qualification matérielle : compléter progressivement les tests sous
   Termux, Debian UML et Debian x86-64 sur i7-860, lorsque les
   environnements sont disponibles. Ne revendiquer aucune validation
   non exécutée.

5. Robustesse : confirmer par des tests les entrées malformées, tronquées
   et volumineuses, la neutralisation des séquences de contrôle terminal,
   la validité JSON et Unicode, ainsi que l'allowlist de confidentialité
   dans tous les rendus.

6. Documentation : synchroniser EN/FR, schéma JSON 1, limites connues et
   rapport de qualification. Conserver intégralement les 19 tests existants.

7. Replis système : noyau et hostname sont rapportés INCONNU quand procfs
   refuse la lecture. Examiner les replis par appels système (uname,
   gethostname) sans sous-processus ni dépendance externe ; les implémenter
   ou justifier leur absence, niveau de provenance à l'appui.

8. Rapport et audit : lister explicitement les interfaces et choix non
   spécifiés tranchés pendant le lot 1. Fournir à Rom une archive du commit
   final du lot 1-bis pour les audits indépendants, le travail restant
   exclusivement local et sans push.

Relancer les cinq commandes Cargo obligatoires et fournir les résultats
détaillés, les mesures brutes, le commit final et les limitations restantes.

Aucune optimisation prématurée pour atteindre artificiellement les
objectifs de performance. L'exactitude prime.

Travail exclusivement local. Aucun push, aucune fusion, aucun tag,
aucune release, aucune publication. Lots 2 à 4 strictement hors périmètre.

Audits indépendants Muse/ChatGPT puis validation de Rom avant toute
publication.

MegaFetch — Toutes les couches. Aucun chiffre inventé.
