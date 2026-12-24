# Grille d'audit Muse — MegaFetch lot 1-bis, commit 5868472

Figée le 2026-12-23 avant réception de l'archive. Décision `unsafe` de Rom
après audit.

## Identité et reproduction
- Archive : SHA-256 fourni par SubQ, contenu = commit 5868472 exact,
  historique 1efc79a inclus ou arbre seul explicite.
- Cinq commandes Cargo reproduites ; 25 tests, ignorés comptés.
- Cargo.lock : zéro crate externe. SPDX GPL-3.0 sur les sources.
- Binaire : taille 592 224 o inchangée depuis le lot 1 à expliquer,
  SHA-256 e2fab1f9… recalculé si binaire inclus, ldd vérifié.

## Unsafe et ABI (cœur de l'arbitrage)
- 4 blocs FFI lus ligne à ligne : statvfs (disk.rs), uname (os.rs).
  Initialisation, pointeurs, codes de retour, conversion des chaînes
  (NUL, UTF-8 invalide, troncature), débordements f_blocks*f_frsize.
- Layouts : struct statvfs et utsname comparés aux en-têtes glibc
  aarch64/x86-64 ; assertions de taille présentes ou absentes.
- Gardes cfg : que se passe-t-il compilé pour Bionic (Termux), musl,
  32-bit ? Repli INCONNU ou risque silencieux ?
- Alternatives sûres réellement épuisées ; périmètre minimal des blocs.

## Exactitude des observations
- Niveaux MESURÉ/LU/DÉCLARÉ/INCONNU champ par champ, provenance réelle.
- Conflits : périmètre CPU corrigé ; autres faux conflits possibles
  (TERM/tty, hostname env/noyau, cgroup/hôte).
- Stratigraphie : faux positifs PRoot/UML/Termux/conteneur/SSH/CI sur
  fixtures adverses ; natif jamais MESURÉ sur indices faibles.
- Frontière de visibilité et graphe : arêtes typées, aucun identifiant
  de machine dans l'enveloppe.
- disk f_bavail vs f_bfree, cwd supprimé/illisible, memory.scope
  seuils cgroup v1/v2, cpu.cores_visible nom trompeur.

## Robustesse et rendus
- Entrées malformées/tronquées/volumineuses : bornes d'allocation
  réelles, pas seulement absence de panic sur fixtures choisies.
- Neutralisation C0/DEL/ESC et séquences CSI/OSC dans terminal et IA ;
  JSON : échappements complets, Unicode, déterminisme à modèle égal.
- --redact allowlist fail-closed dans les trois rendus, champs
  envelope/sobriety/graph/conflicts/boundary inclus ; champ nouveau
  exclu par défaut démontré.
- --ai budget : troncature honnête, niveaux conservés, budget respecté
  en octets ou caractères, explicitement.

## Autosobriété
- Zéro sous-processus vérifié par strace dans l'environnement Muse.
- RSS instantanée vs VmHWM (pic) ; collecte vs rendu isolés ou limites
  dites ; froid/chaud méthode.
- Mesures reproduites en x86-64 Muse, étiquetées comme telles,
  non comparées aux chiffres PRoot aarch64.

## Documentation
- Schéma JSON 1 documenté EN/FR ou écart confirmé ; limites connues
  synchronisées avec le code réel.
