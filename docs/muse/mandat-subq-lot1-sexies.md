SubQ, audit approfondi indépendant reçu sur 753f5ee : NO-GO fusion,
cosigné par Muse. Rom valide le lot 1-sexies sur les bloquants
E-01 à E-06. Termux natif Bionic : périmètre réduit documenté,
qualification séparée ultérieure, aucune activation par analogie.

GO lot 1-sexies — bloquants E-01 à E-06, sur feat/lot1-core.
Les 32 tests existants sont conservés ; chaque correctif ajoute sa
non-régression permanente. Les constats M-01 à M-10 et L-01/L-02
restent en réserve pour la tranche suivante, ne rien corriger
d'autre au passage.

E-01 Intégrité des valeurs tronquées : quand une lecture bornée est
tronquée, ne jamais parser une ligne inachevée (couper au dernier
\n inclus) ; propager truncated à tous les champs issus de la
lecture, total_kib et affinity_allowed_count compris ; agréger la
limitation dans envelope.limitations. Tests aux offsets exacts
autour de MAX_READ_BYTES : nombre coupé, liste CPU coupée,
os-release et /proc/sys/kernel/*.

E-02 Limite cgroup effective : résoudre montage et racine via
mountinfo + /proc/self/cgroup, remonter les ancêtres visibles,
minimum des memory.max finis. Distinguer explicitement unlimited,
unreadable, not_mounted, outside_visible_hierarchy. memory.high
séparé comme limite souple. Fixtures hiérarchiques parent/enfant.

E-03 Terminal : séparer terminal.type (DÉCLARÉ, TERM/TERM_PROGRAM)
de tty.path (LU, fd 0/1/2), retirer le pseudo-conflit TERM sans
tty. Vrais conflits : état conflict explicite dans le modèle et le
schéma, plus de réutilisation d'INCONNU pour deux valeurs connues.
Porte 0 et schéma synchronisés.

E-04 Graphe multi-couches : chaque environnement détecté et retenu
devient un nœud typé, plus d'environnement unique élu par priorité
exclusive ; détections présentes dans Report et les rendus ;
imbrications uniquement prouvées (runs_on, intercepts_syscalls,
shares_kernel) ; distinguer Host, Kernel hôte, Kernel UML,
VisibilityBoundary ; linéarisation par parcours explicite, jamais
par ordre d'insertion des arêtes. Cas UML+Termux, PRoot+conteneur+
Termux testés.

E-05 Provenance et niveaux réels : niveau d'arête = minimum des
niveaux reliés, provenance dérivée de l'observation réelle
(syscall:uname quand c'est le repli, jamais procfs codé en dur) ;
env seule = DÉCLARÉ, jamais LU (PRoot, Termux, conteneur,
container=0 rejeté) ; signatures UML précises, plus de
contains("uml") ; une détection DÉCLARÉE faible n'écrase jamais un
indice plus fort ; cwd en échec = INCONNU motivé, jamais / en LU ;
source réelle /usr/lib/os-release ; scope_path provenance exacte.

E-06 Périmètre Android documenté : README et porte 0 disent
clairement que le lot 1 supporte Linux GNU (dont Debian sous PRoot
Termux) et que Termux natif Bionic est un sous-lot de qualification
ultérieur, statvfs/uname désactivés et champs concernés INCONNU
motivés. Aucune activation FFI Bionic dans ce lot.

Cinq commandes Cargo, compteurs réels, commit poussé sur la
branche, limitations restantes honnêtes. Ré-audit Muse du nouveau
head, puis tranche M et CI sur décision de Rom.

Aucune fusion sur main, aucun tag, aucune release. Lots 2 à 4
strictement hors périmètre. Exactitude avant performance.

MegaFetch — Toutes les couches. Aucun chiffre inventé.
