# M-08 rapport corrections bloquantes (Iceman, relaye par Rom 2026-12-29)
Perimetre strict: ci.yml + validate_schema.py modifies, fixture inchangee,
aucun 4e fichier, aucun code produit, aucun commit/push.
Actions epinglees SHA: checkout 11d5960, setup-python a26af69,
rust-toolchain 2f23094 + toolchain 1.85.0 explicite.
cargo fmt --locked non supporte (preuve), --locked sur clippy/tests/build.
SHA nouveaux: ci.yml bc828d20 (107 lignes), validate 7a341239 (76),
fixture 9aa0d39b (4, inchangee).
Executions: fmt/clippy OK, 114/114 debug et release --locked,
schema complet/redact VALID, negatif INVALID 2 erreurs,
tri mixte sans TypeError, assertions redaction OK + rejet prouve,
pip --require-hashes venv propre OK (Python local 3.14, CI 3.12,
hashes rpds-py cp312+cp314 via PyPI).
FormatChecker active, checkers disponibles affiches, formats sans
checker silencieusement inactifs documentes honnetement.
Git: ?? .github/ ?? ci/, HEAD 6bffaf0, main 2492e0a.
Arret: transmission ChatGPT revue, puis GO distinct Rom commit/push.
