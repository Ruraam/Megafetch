# Plan fusion lot 1 + v0.1.0 (prepare Muse 2026-12-29)
Base feat/lot1-core aece429 CI verte 116 tests, qualifie
i7-860 et S24+ PRoot. Main 2492e0a docs seul.
Etapes sur GO distincts Rom:
1. Preflight Iceman: ancestry main/feat, conflits prevus,
   etat arbre, aucun secret, README/version Cargo 0.1.0 verifies.
2. Fusion feat/lot1-core dans main, commit de fusion explicite,
   push main, CI verte sur main verifiee Muse+ChatGPT.
3. Tag annote v0.1.0 sur commit fusion, push tag.
4. Release GitHub distincte: notes honnetes limites, binaires
   x86_64/aarch64 gnu SHA256 si Rom valide.
Interdits: lot2, design/i18n, suppression branche sans GO.
