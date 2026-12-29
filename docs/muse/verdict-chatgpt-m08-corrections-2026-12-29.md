# MegaFetch M-08 — verdict ChatGPT relayé par Rom le 2026-12-29

Provenance : revue finale ChatGPT (deuxième message, règle de Rom)
sur le contenu intégral des 3 fichiers M-08, relayée par Rom,
transcrite sans modification ci-dessous. Effet : corrections
exigées avant commit, pas de GO commit/push, M-08 non approuvé
en l'état. Muse avait jugé les mêmes réserves non bloquantes ;
ChatGPT les rend bloquantes, son verdict fait porte.

---

# **Verdict M-08 : corrections exigées avant commit**

Je confirme les deux points de fond de Muse sur la reproductibilité et la robustesse du script. Je distingue les défauts bloquants des améliorations souhaitables.

**Précision sur la revue :** je dispose bien du contenu intégral des trois fichiers transmis dans le message précédent. Je peux donc relire ce contenu, mais pas vérifier indépendamment les fichiers présents sur le disque ni leurs SHA-256.

## **Décision, point par point**

| Point                       | Verdict                   | Motif                                                                                                                                                                                 |
| --------------------------- | ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `--locked` absent           | À corriger                | `Cargo.lock` suivi : la CI doit refuser toute résolution qui le modifierait ou divergerait de celui-ci.                                                                               |
| `timeout-minutes` absent    | À corriger                | Un job bloqué ne doit pas immobiliser indéfiniment la CI.                                                                                                                             |
| `concurrency` absent        | À corriger                | Éviter les exécutions redondantes pour une même branche/PR, sans annuler une exécution utile sur une autre branche.                                                                   |
| Actions épinglées par tags  | À corriger                | Les tags `v4`, `v5` et `1.85.0` ne sont pas des références immuables. Épingler les actions tierces par SHA complet, avec commentaire indiquant leur version.                          |
| Dépendances pip sans hashes | À corriger                | Les versions sont épinglées, mais pas les artefacts téléchargés. Pour une reproductibilité stricte, utiliser un fichier de contraintes avec hashes et `pip install --require-hashes`. |
| Tri `absolute_path`         | À corriger                | Des chemins mêlant clés de propriétés (`str`) et indices de tableaux (`int`) peuvent provoquer un `TypeError` lors de la comparaison lexicographique.                                 |
| `FormatChecker` absent      | Non bloquant actuellement | Le schéma actuel n'utilise aucun mot-clé `format`. Il faut toutefois activer `FormatChecker()` pour que les contraintes `format` futures soient réellement appliquées.                |

## **Corrections exigées**

1. **Cargo** : ajouter `--locked` à toutes les commandes Cargo du workflow, y compris le build utilisé pour produire le JSON.
2. **Contrôle d'exécution** : définir un `timeout-minutes` raisonnable au niveau du job.
3. **Concurrence** : ajouter un groupe de concurrence fondé sur le workflow et la branche ou référence PR, avec annulation des exécutions obsolètes de cette même référence.
4. **Actions** : épingler `checkout`, `setup-python` et `dtolnay/rust-toolchain` par SHA complet vérifié. Conserver les versions lisibles dans les commentaires.
5. **Python** : fournir les hashes des distributions correspondant aux versions réellement utilisées, puis installer avec `--require-hashes`. Ne pas inventer les hashes.
6. **Tri des erreurs** : remplacer le tri actuel par une clé homogène, par exemple `tuple(str(part) for part in e.absolute_path)`, ou une autre stratégie qui ne compare jamais directement `str` et `int`.
7. **Formats JSON Schema** : instancier le validateur avec `format_checker=Draft202012Validator.FORMAT_CHECKER` ou `FormatChecker()`.

## **Points déjà satisfaisants**

- Permissions minimales `contents: read`.
- Déclencheurs `push` et `pull_request`.
- Ordre général des étapes.
- Tests debug et release.
- Vérification du méta-schéma avec `check_schema`.
- Propagation des erreurs : le script retourne `1` si un document valide attendu est invalide, ou si un document attendu invalide est accepté.
- Fixture négative réellement incompatible avec le schéma.
- Aucun changement du code produit.

La validation de la redaction reste à contrôler dans la version corrigée : elle doit vérifier les propriétés réellement présentes et absentes, pas uniquement la conformité au schéma.

## **Instructions pour la reprise**

Limiter les modifications aux trois fichiers CI transmis :

- `.github/workflows/ci.yml`
- `ci/validate_schema.py`
- `ci/fixtures/invalid_document.json` (uniquement si une modification est réellement nécessaire).

Ne toucher ni au code produit, ni à `Cargo.lock`, ni à `main`, ni aux autres lots.

Après correction, exécuter les contrôles concernés et transmettre les nouveaux SHA-256, le diff intégral et les compteurs réels.

Pas de GO commit/push

**M-08 n'est pas encore approuvé pour commit.** Après cette nouvelle revue, Rom décidera séparément du commit et du push. La clôture restera conditionnée à un run GitHub Actions vert sur le commit poussé, vérifié indépendamment.
