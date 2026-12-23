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

**Lot 1 (cœur stratigraphique) en cours d'audit** sur la branche `feat/lot1-core`
(pas de fusion sur `main`, pas de release). Le code lot 1 implémente : sondes
`/proc`/`/sys`/env/`statvfs` (0 sous-processus en collecte standard), modèle à
provenance (`MESURÉ/LU/DÉCLARÉ/INCONNU`), graphe stratigraphique, conflits explicites,
frontière de visibilité, autosobriété, rendus terminal/JSON/`--ai --budget`, `--redact`
allowlist fail-closed.

Schéma JSON : [docs/schema-v1.md](docs/schema-v1.md). Qualification/limites :
[docs/lot1-bis-qualification.md](docs/lot1-bis-qualification.md).

Décisions gelées : Rust stable, zéro dépendance Cargo externe, root jamais requis,
aucun réseau ni télémétrie, Linux ARM64 et x86-64 + Android/Termux d'abord.
Cibles 5 ms / 1 Mio RSS / 0 sous-processus = cibles mesurées, non promises.

## Licence

GPL-3.0 — voir [LICENSE](LICENSE).

---

*EN — MegaFetch is a stratigraphic system explorer: it maps the real layers of a
machine (host, kernel, nested environments such as PRoot, UML, Termux, containers,
VMs, shell, terminal) as a proven graph, with per-field provenance
(measured / read / declared / unknown), displayed contradictions, self-measured
sobriety, and agent-ready JSON. Design phase frozen on 2026-12-23
([docs/porte-0.md](docs/porte-0.md), in French); no code published yet.
GPL-3.0.*
