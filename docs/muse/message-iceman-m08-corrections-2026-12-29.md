# MegaFetch M-08 — message à Iceman : corrections exigées par ChatGPT

Préparé par Muse le 2026-12-29 après le verdict ChatGPT
(`verdict-chatgpt-m08-corrections-2026-12-29.md`) : corrections
bloquantes avant commit, pas de GO commit/push. Points d'attention
Muse intégrés au mandat : épingler dtolnay par SHA exige l'entrée
`toolchain: 1.85.0` explicite (le nom de branche portait la version),
`cargo fmt` peut ne pas accepter `--locked`, les hashes pip doivent
couvrir les artefacts réellement installés sur le runner, et le
contrôle de redaction doit vérifier propriétés présentes et absentes.

Message prêt à coller à Iceman :

```text
MegaFetch M-08 — corrections exigées avant commit. Aucun commit,
aucun push.

Verdict ChatGPT sur les 3 fichiers transmis : corrections bloquantes,
M-08 pas encore approuvé. Limite stricte : seuls
.github/workflows/ci.yml et ci/validate_schema.py peuvent changer
(fixture uniquement si réellement nécessaire). Aucun code produit,
aucun Cargo.lock, main intacte, HEAD 6bffaf0.

Corrections exigées, toutes :
1. Cargo : --locked sur clippy, tests debug, tests release et le
   build du binaire JSON. Pour cargo fmt, vérifie s'il accepte
   --locked : si oui ajoute-le, si non rapporte la preuve (sortie
   d'erreur ou --help) au lieu de forcer.
2. timeout-minutes: 20 au niveau du job.
3. concurrency : groupe workflow + référence
   (${{ github.workflow }}-${{ github.ref }}),
   cancel-in-progress: true.
4. Actions épinglées par SHA complet vérifié, version en
   commentaire : actions/checkout (v4), actions/setup-python (v5),
   dtolnay/rust-toolchain (1.85.0). Résous les SHA réels par
   git ls-remote ou l'API GitHub, n'invente rien, rapporte la
   commande et le résultat pour chaque action. Attention dtolnay :
   épinglé par SHA, le nom de branche ne porte plus la version,
   donc ajoute with: toolchain: 1.85.0 en plus des composants,
   sinon la CI installerait une autre toolchain.
5. pip : installation avec --require-hashes, hashes réels des
   artefacts des versions épinglées (attrs, jsonschema,
   jsonschema-specifications, referencing, rpds-py), récupérés
   depuis PyPI/pip, jamais inventés. Hashes en ligne dans le
   workflow ou fichier de contraintes : si un 4e fichier est
   nécessaire, signale-le explicitement dans le rapport au lieu
   de l'ajouter en silence. Prouve l'installation dans un venv
   propre local avec --require-hashes, Python 3.12 si disponible,
   sinon rapporte la version réellement utilisée.
6. Tri des erreurs : clé homogène ne comparant jamais str et int,
   par exemple tuple((type(part).__name__, str(part)) ...).
   Prouve avec un cas temporaire local (schéma + document jetables
   hors dépôt) produisant des erreurs à chemins mêlant clés et
   indices : aucun TypeError, erreurs affichées, exit 1.
7. FormatChecker activé :
   Draft202012Validator(schema,
     format_checker=Draft202012Validator.FORMAT_CHECKER).
   Rapport honnête : quels checkers de format sont réellement
   disponibles avec les dépendances installées, lesquels seraient
   silencieusement inactifs faute de dépendance optionnelle.
8. Redaction : le contrôle CI de la sortie expurgée doit vérifier
   les propriétés réellement présentes et absentes, pas seulement
   la conformité au schéma : clés racine exactement
   envelope/system/kernel, system réduit à os_name, kernel réduit
   à name, redaction.active=true et allowed_fields exacts.
   Prouve le rejet par un document temporaire local avec une
   section en trop : le contrôle doit échouer.

Après correction, exécute localement : fmt --check, clippy
--locked -D warnings, tests debug et release --locked (compteurs
réels, 114 attendus), les 3 validations schéma, le cas tri mixte,
le cas redaction rejetée, l'installation pip --require-hashes en
venv propre.

Rapport attendu : diff intégral des fichiers modifiés par rapport
aux versions transmises (SHA de départ ci.yml 45bd6d15…,
validate_schema.py f997ebde…), nouveaux SHA-256 et lignes,
compteurs réels, SHA des actions avec leur preuve de résolution,
git status --short, confirmation aucun fichier suivi modifié,
rien de stagé, HEAD 6bffaf0, main 2492e0a.

Arrêt après rapport : Rom transmet à ChatGPT pour nouvelle revue,
décision commit/push ensuite seulement.
```
