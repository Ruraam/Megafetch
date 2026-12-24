SubQ, arbitrage Rom sur la réserve M-10 du lot M-B : contrat B,
schéma compatible avec la rédaction partielle. Le JSON Schema doit
accepter les sorties réellement produites par MegaFetch, y compris
les allowlists partielles, sans relâcher les contraintes de types
et de structure.

Adapter docs/schema-v1.schema.json :
- Les feuilles d'une section peuvent être absentes lorsqu'elles
  sont masquées par --redact (ex. kernel avec seulement release).
- Conserver toutes les contraintes de types et de structure des
  feuilles présentes, et les required internes des champs
  (value, level, state, provenance).
- Si tu peux exprimer en draft 2020-12 des required stricts
  conditionnels (enveloppe présente et rédaction inactive) sans
  casser les sorties redactées ni les sorties sans enveloppe,
  fais-le et prouve-le ; sinon, required de feuilles retirés et
  limite documentée dans docs/schema-v1.md.
- Documenter le contrat choisi dans docs/schema-v1.md.

Revalider Ajv draft 2020-12 sur la matrice complète, en ajoutant :
- --json --redact=kernel.release,sobriety,envelope : VALID
- --json --redact=kernel.release : VALID
- sortie complète réelle : VALID
- cas négatifs de type et de champ interne incomplet : INVALID

Cinq commandes Cargo, compteurs réels (89 tests conservés),
limitations honnêtes. Aucun commit ni push sans validation de
Rom après ce rapport. Aucun M-C. Main intacte, aucun tag ni
release.

MegaFetch — Toutes les couches. Aucun chiffre inventé.
