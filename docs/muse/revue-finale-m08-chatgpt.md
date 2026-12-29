# Revue finale M-08 ChatGPT (relaye par Rom 2026-12-29)
Corrections encore exigees, pas d'approbation commit.
Acceptes: --locked, fmt sans --locked justifie, timeout, SHA actions,
hashes pip, tri mixte, FormatChecker, negatif, assertions redaction.
Restant A: /tmp encore dans workflow, remplacer par $RUNNER_TEMP (3 endroits).
Restant B: assertions ordre cles JSON, passer en comparaisons d'ensembles
system/kernel/racine; allowed_fields ordonne conserve si contrat CLI.
Non bloquants: concurrency push/PR, formats sans checker (schema sans
format), preuve pip 3.14 vs wheel 3.12 a confirmer run distant.
GO deux corrections uniquement. Rapport: diff final, SHA, assertions
reelles, negatif, compteurs debug/release, fmt/clippy.
Aucun commit/push. Cloture = CI verte sur commit pousse verifiee.
