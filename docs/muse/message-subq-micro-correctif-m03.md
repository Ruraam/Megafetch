# Message SubQ — micro-correctif M-03 (allowlist unitaire terminal)

SubQ, contre-audit ChatGPT du lot M-B sur 5ee7ae8 : NO-GO clôture,
vérifié et reproduit par Muse (--redact=system.os_id et
--redact=kernel.version donnent une sortie terminal vide). Rom valide
le micro-correctif ciblé.

GO micro-correctif M-03, sur feat/lot1-core, base 5ee7ae8. Les 89
tests existants sont conservés. Aucun autre changement, M-C non
démarré, aucune fusion/tag/release.

Dans crates/megafetch-cli/src/render/terminal.rs :
1. Ajouter F::SYSTEM_OS_ID à la condition d'ouverture du bloc system.
2. Ajouter F::KERNEL_VERSION à la condition d'ouverture du bloc kernel.
3. Deux tests permanents indépendants : allowlist contenant uniquement
   system.os_id (ID affiché, rien d'autre), allowlist contenant
   uniquement kernel.version (Version noyau affichée, rien d'autre).

Vérifier aussi les autres blocs du rendu terminal pour le même motif
(champ affiché dans un bloc dont la condition ne le nomme pas) et
rapporter le résultat du balayage, même négatif ; corriger dans ce
lot uniquement si le même défaut exact est trouvé, en le nommant.

Cinq commandes Cargo, compteurs réels (91 tests attendus). Commit +
push sur feat/lot1-core, nouveau HEAD exact communiqué. Ré-audit
Muse + ChatGPT sur le nouveau commit avant clôture M-B.
