# MegaFetch

**Toutes les couches. Aucun chiffre inventé.**
**M**esuré · **E**mpilé · **G**aranti · **A**gent-ready

MegaFetch est un **explorateur stratigraphique de systèmes** : il montre les couches
réelles d'une machine — hôte, noyau, environnements imbriqués (PRoot, UML, Termux,
conteneurs, VM), shell, terminal — sous forme de graphe prouvé, avec la provenance
de chaque information affichée.

Ce n'est pas un fetch de plus :

- **Stratigraphie** : les couches et leurs relations, prouvées, pas devinées ;
  ce qui est inaccessible depuis le processus courant reste explicitement inconnu.
- **Provenance** : chaque champ porte son niveau — `MESURÉ`, `LU`, `DÉCLARÉ`,
  `INCONNU` — sa source, sa méthode et ses limites.
- **Contradictions affichées**, jamais arbitrées en silence.
- **Autosobriété** : MegaFetch se mesure lui-même (temps, sous-processus, mémoire)
  et affiche son propre coût. Collecte standard sans aucun sous-processus.
- **Agent-ready** : JSON versionné, contexte borné pour agents IA, et `--redact`
  en liste d'autorisation pour partager sans fuiter.

## État

**Porte 0 gelée le 2026-12-23.** Concept, architecture et séquencement figés dans
[docs/porte-0.md](docs/porte-0.md).

**Lot 1 (cœur stratigraphique) livré pour v0.1.0.** Le code lot 1 implémente : sondes
`/proc`/`/sys`/env/`statvfs` (0 sous-processus en collecte standard), modèle à
provenance (`MESURÉ/LU/DÉCLARÉ/INCONNU`) avec état explicite `connu/inconnu/conflit`,
graphe stratigraphique multi-couches, conflits explicites, frontière de visibilité,
autosobriété, rendus terminal/JSON/`--ai --budget`, `--redact` allowlist fail-closed.

**Périmètre plateformes (lot 1, qualification ciblée)** : Linux GNU x86_64 et aarch64
(garde ABI gnu). Observé en qualification ciblée sur Debian x86_64 (i7-860) et Debian
sous PRoot/Termux (S24+). **Termux natif (Bionic) n'est pas supporté par le lot 1** :
sur cibles non qualifiées (musl/bionic/Termux natif), les FFI `statvfs`/`uname` sont
désactivées par garde ABI et les champs concernés restent `INCONNU` avec raison explicite,
sans activation par analogie. **UML/PRoot** : observés en qualification ciblée, non
qualifiés comme support garanti ; la frontière de visibilité reste explicite.

Schéma JSON : [docs/schema-v1.md](docs/schema-v1.md). Qualification/limites :
[docs/lot1-bis-qualification.md](docs/lot1-bis-qualification.md) et
[docs/audits-muse/](docs/audits-muse/).

Décisions gelées : Rust stable, zéro dépendance Cargo externe, root jamais requis,
aucun réseau ni télémétrie. Cibles 5 ms / 1 Mio RSS / 0 sous-processus = cibles
mesurées sur qualification ciblée, non promises.

## Licence

GPL-3.0 — voir [LICENSE](LICENSE).

---

*EN — MegaFetch is a stratigraphic system explorer: it maps the real layers of a
machine (host, kernel, nested environments such as PRoot, UML, Termux, containers,
VMs, shell, terminal) as a proven graph, with per-field provenance
(measured / read / declared / unknown), displayed contradictions, self-measured
sobriety, and agent-ready JSON. Lot 1 (stratigraphic core) is delivered for v0.1.0.
Targeted qualification: Linux GNU x86_64/aarch64 (gnu ABI guard); observed on Debian
x86_64 (i7-860) and Debian under PRoot/Termux (S24+). Native Termux (Bionic), musl,
and UML/PRoot are not qualified as guaranteed support; unqualified ABI targets are
kept unknown with explicit reason (no guessed values). GPL-3.0.*
