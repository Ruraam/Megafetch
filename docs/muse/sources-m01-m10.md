# MegaFetch — Sources des constats M-01 à M-10

Origine : audit approfondi indépendant sur le commit
753f5eeac89b4d0d50766010222bda1923228dad, branche feat/lot1-core,
dépôt Ruraam/Megafetch. Constats moyens, en réserve depuis le lot
1-sexies. Reproduits ici intégralement pour la tranche M.

---

## M-01 — Les fonctions publiques de rendu ne garantissent pas l'allowlist sans pré-nettoyage externe

Fichiers : megafetch-cli/src/lib.rs:3, src/render/json.rs:41-58,
src/render/ai.rs:137-147, megafetch-core/src/redact.rs:29-260.

Les rendus reçoivent à la fois un Report complet et
allowlist: Option<&[String]>. Pour conflicts (et pour certains
détails du graphe), ils supposent que l'appelant a déjà appelé
scrub_report.

Reproduction : appel direct à json::render(&report,
Some(&["conflicts"])) sans scrub_report sur une fixture où
hostname est en conflit : la sortie contient les secrets
ENV_SECRET_HOST et PROC_SECRET_HOST, alors que context.hostname
n'est pas autorisé. Idem avec ai::render.

Le binaire CLI n'est pas affecté, car main.rs:53 appelle bien
scrub_report avant de rendre. De plus megafetch-core/src/lib.rs
précise « aucune API publique promise ». Mais megafetch-cli expose
néanmoins pub mod render, et plusieurs tests appellent déjà les
rendus directement avec une allowlist. C'est un piège à
réutilisation interne.

Par ailleurs, scrub_report() commence par cloner tout le rapport
puis réécrit manuellement chaque champ (redact.rs:29-30). Un futur
champ ajouté au modèle ne provoquera aucune erreur de compilation
dans ce scrub manuel.

Correction recommandée : supprimer le couple (Report brut,
allowlist) des fonctions de rendu publiques. Faire produire par la
rédaction un type dédié RedactedReport, ou exécuter la rédaction à
l'intérieur de l'unique point d'entrée de rendu. Pour garantir
qu'un nouveau champ ne soit jamais oublié, utiliser une
déstructuration exhaustive de Report sans .. dans le scrub :
l'ajout d'un champ fera échouer la compilation tant qu'il n'aura
pas été traité explicitement.

---

## M-02 — Erreurs d'écriture stdout ignorées et analyse d'arguments ambiguë

a) Code retour 0 même quand la sortie n'est pas écrite —
megafetch-cli/src/main.rs:9-13,80-81.

Le correctif F-03 (Write au lieu de print!) évite bien le panic,
mais print_out() ignore write_all et flush, et main retourne
toujours ExitCode::SUCCESS.

- Sortie redirigée vers /dev/full (ENOSPC immédiat) : code retour
  0, stderr vide.
- Lecteur de pipe fermé immédiatement avec 100 Ko de sortie :
  30/30 exécutions retournent 0 malgré l'écriture incomplète.

Un appelant ou agent peut donc croire avoir reçu un rapport
complet alors qu'il est vide ou tronqué. Propager io::Result<()> ;
retourner un code non nul sur erreur disque/I/O et
choisir/documenter explicitement la politique BrokenPipe (sortie
conventionnelle 141 ou 0 assumé).

b) Parsing CLI — args.rs:26-69.

- megafetch --json --ai --budget 200 est accepté et sélectionne
  silencieusement le mode IA au lieu de rejeter deux modes
  exclusifs.
- megafetch --redact --json consomme --json comme nom de champ de
  l'allowlist, émet un avertissement sur stderr et termine avec
  code retour 0 dans le mauvais mode.

Rejeter les valeurs de --redact/--budget commençant par - sauf
syntaxe --option=valeur explicite, et refuser la combinaison
--json + --ai.

---

## M-03 — Incohérences entre champs autorisés, sorties terminal/IA et documentation du schéma

- Champ autorisé non affiché dans le terminal :
  terminal.rs:52-79 n'entre dans le bloc Système que si
  system.os_name ou system.os_version est autorisé. La condition
  interne autorise system.os_id (ligne 70), mais elle est
  inatteignable si os_id est seul autorisé. Vérifié :
  --redact system.os_id n'affiche aucun ID.
- Le terminal n'affiche jamais kernel.version,
  memory.scope_limit_source, disk.scope_path ou disk.source, même
  sans --redact (terminal.rs:80-174).
- Noms de clés IA différents de l'allowlist et du schéma :
  system.os au lieu de system.os_name, kernel.arch au lieu de
  kernel.architecture, mem.* au lieu de memory.* (ai.rs:24-100).
  Un agent lisant --ai ne peut pas réutiliser directement ces clés
  comme noms de champs --redact.
- En-tête falsifié lorsque envelope n'est pas autorisé :
  scrub_report met schema_version = 0 et megafetch_version =
  "[redacted]" (redact.rs:247-250), puis le terminal et l'IA
  affichent MegaFetch [redacted] (schéma 0) ou megafetch schema=0
  v=[redacted] (terminal.rs:17-23, ai.rs:9-12). Masquer des
  métadonnées non sensibles est un choix, mais émettre un numéro
  de schéma factice 0 casse la lisibilité pour l'agent. Omettre
  simplement la ligne ou n'afficher que les vraies métadonnées si
  envelope est autorisé.

---

## M-04 — Autosobriété : le rendu est effectué deux fois et la mesure est incomplète

Fichier : megafetch-cli/src/main.rs:58-80.

Le CLI :
1. rend une première fois avec render_time_us = None et mesure
   cette passe ;
2. écrit render_time_us dans le rapport ;
3. rend une seconde fois pour produire la sortie réellement
   écrite.

Conséquences :
- render_time_us ne mesure que la première passe alors que le coût
  CPU de rendu réellement payé par l'utilisateur correspond aux
  deux passes (la seconde n'est pas chronométrée) ;
- le temps publié ne correspond pas exactement au rendu publié —
  particulièrement en --ai --budget N, où l'ajout de quelques
  chiffres dans sobriety.render_time_us= peut modifier le point de
  coupure du budget.

Par ailleurs, collect.rs:51,60 publie subprocess_count: 0 comme
constante et inclut dans chaque rapport la note littérale :
« vérification runtime strace non disponible dans cet
environnement ». Cette phrase est compilée dans le binaire : elle
continuera d'affirmer que strace est indisponible « dans cet
environnement » même sur une machine où strace est installé. Or
subprocess_count n'est de toute façon pas mesuré à l'exécution.
Remplacer cette note par une limite honnête et statique
(« compteur structurel du chemin de collecte, non instrumenté par
tracing au runtime »), ou mesurer réellement.

---

## M-05 — Plusieurs parseurs acceptent des entrées invalides et renvoient une valeur précise

- uptime saturation flottante — uptime.rs:12-22 : f64 fini est
  accepté puis converti par as u64, qui sature en Rust. Avec
  /proc/uptime contenant "1e300 x\n", le champ retourne
  Some(18446744073709551615) (u64::MAX) avec niveau LU — confirmé
  par test. Parser directement la partie entière décimale ou
  vérifier strictement la borne sans arrondi flottant.
- Cpuset non canonique — cpu.rs:158-184 : les chevauchements ne
  sont pas détectés ("0-3,2-5" donne 8 au lieu de 6 CPU uniques)
  et une suite de séparateurs (" , ") donne Some(0).
  L'arithmétique checked du commit F-04 protège bien contre
  l'overflow, mais pas contre ces erreurs de cardinalité.
- Repli de champ mal nommé — cpu.rs:218-228 : quand l'affinité
  n'est pas lisible, affinity_allowed_count reçoit le nombre
  d'entrées de /proc/cpuinfo. La valeur ne mesure alors pas
  l'affinité autorisée, contrairement au nom du champ ; seule une
  limite textuelle l'explique. Retourner INCONNU ou exposer un
  champ séparé cpu.cpuinfo_processor_count.
- Unité meminfo ignorée — memory.rs:96-107 : le second token (kB)
  n'est jamais vérifié ; "MemTotal: 8 MB" retourne 8 kib.
- Quoting os-release non conforme — probe/mod.rs:205-225 : seules
  les guillemets extérieurs sont retirés, sans interpréter \", \\,
  \$ ou \`. Une valeur PRETTY_NAME="Foo \"Bar\" OS" restitue les
  backslashes (Foo \"Bar\" OS — vérifié). Le parseur accepte aussi
  des lignes comme =broken avec une clé vide.
- Table ELF approximative — os.rs:222-246 : class est ignoré ;
  l'identifiant ELF EM_PPC = 20 (PowerPC 32-bit) est mappé sur
  "powerpc64" et EM_PPC64 = 21 sur "powerpc64le" indépendamment de
  l'endianness. De plus kernel.architecture provient en priorité
  de l'ELF de l'exécutable MegaFetch (os.rs:169-190) : sa limite
  le signale, mais sous émulation/binfmt ou binaire 32-bit sur
  noyau 64-bit ce n'est pas l'architecture du noyau.

---

## M-06 — Neutralisation bidi incomplète et séquences de contrôle non filtrées sur stderr

Fichiers : src/render/mod.rs:8-24, src/main.rs:25,50,
src/args.rs:60-61.

- Le correctif F-29 neutralise U+202A..202E et U+2066..2069, mais
  omet les autres marques de direction Unicode U+061C (ALM),
  U+200E (LRM) et U+200F (RLM). Vérifié : ces trois caractères
  restent bruts dans la sortie terminal et --ai, alors qu'ESC est
  bien neutralisé. Ils peuvent servir à masquer ou réordonner
  visuellement des portions de texte non fiable.
- Les messages d'erreur et d'avertissement vers stderr n'appellent
  pas sanitize_text :
  - --redact=foo\x1b]0;INJECT\x07 émet un ESC brut et un BEL brut
    sur stderr (vérifié en bytes) ;
  - une option inconnue contenant \x1b[2J émet également ESC brut.

L'entrée vient certes de la ligne de commande locale, mais dans un
scénario « agent-ready » où un orchestrateur transmet un argument
non fiable à l'outil, la sortie terminal de diagnostic redevient
injectable. Passer sanitize_text aux erreurs d'args et aux
avertissements d'allowlist (la fonction est déjà publique dans
megafetch_cli::render), et compléter la liste des contrôles bidi.

---

## M-07 — Les racines injectées pour tests peuvent être mélangées avec l'état réel de l'hôte

Fichiers : probe/mod.rs:94-119, probe/os.rs:56-60,303-344,
probe/envinfo.rs:88-97, collect.rs:124-150.

Context permet d'injecter roots, env, cwd et pid pour travailler
sur fixtures. Mais dès que procfs de la fixture est incomplet :
- uname_syscall() lit le noyau réel de la machine exécutant les
  tests, indépendamment de ctx.roots ;
- uname_hostname_fallback() lit le vrai hostname de l'hôte si la
  fixture n'a ni fichier hostname ni $HOSTNAME ;
- binary_size() lit le binaire de test réel via current_exe().

Conséquences :
1. un test sur fixture incomplet n'est pas isolé et son JSON
   dépend de la machine qui exécute la suite ;
2. dans une configuration réelle de roots non standard (chroot,
   PRoot ou vue procfs d'un autre périmètre), les valeurs syscall
   peuvent provenir d'un périmètre différent de celui des fichiers
   procfs — précisément ce que la porte 0 demande de ne pas
   confondre.

Correction recommandée : injecter dans Context un fournisseur de
syscalls métadonnées (implémentation système vs implémentation
fixture), ou n'autoriser le repli syscall réel que lorsque roots
est explicitement la racine système.

---

## M-08 — Les contrôles qualité revendiqués ne passent pas sur le commit audité, et la CI est absente

Exécutions sur l'arbre propre, toolchain 1.85.0 correspondant à
rust-version = "1.85" :

- cargo test --workspace --all-targets : 32 tests réussis, 0 échec
- cargo test --workspace --release : 32 tests réussis, 0 échec
- cargo fmt --all -- --check : OK
- cargo build --release : OK — binaire 690 592 octets (x86-64)
- cargo clippy --workspace --all-targets -- -D warnings : ÉCHEC —
  4 erreurs
- cargo clippy --workspace --all-targets --target
  aarch64-linux-android -- -D warnings : ÉCHEC — 5 erreurs
- cargo check --workspace --target aarch64-linux-android : OK au
  check (3 warnings), sans lien ni exécution appareil
- cargo check --workspace --target aarch64-unknown-linux-musl :
  OK au check

Sur Linux hôte, les 4 erreurs sont des casts u64 -> u64 redondants
dans probe/disk.rs:147,149,151,152 (unnecessary_cast promu en
erreur par -D warnings). Sur Android, les imports
CString/OsStrExt et cstr_from_buf deviennent inutilisés à cause
des cfg, et deux return None; déclenchent needless_return.

Pourtant docs/lot1-bis-qualification.md affirme cargo clippy ...
-D warnings : OK et un total de 25 tests (contre 32 désormais).
Sans CI GitHub Actions, rien n'empêche ces régressions de qualité
sur chaque commit. L'absence de workflows sur une branche
explicitement « en cours d'audit » se comprend, mais bloque la
qualification annoncée.

---

## M-09 — Les gardes ABI unsafe sont moins strictes que les commentaires

Fichiers : probe/disk.rs:73-107,134-152, probe/os.rs:267-289,
320-338.

L'unsafe est limité à deux FFI (statvfs et uname), avec structs
#[repr(C)], buffers locaux initialisés par zéro et pointeurs
valides. Aucune corruption mémoire immédiate identifiée dans ces
blocs sur Linux 64-bit ciblé.

En revanche :
- la garde ne vérifie que size_of (112 et 390), pas les offsets de
  champs ; un layout de même taille mais décalé ne serait pas
  détecté à la compilation. Avec Rust 1.85, std::mem::offset_of!
  est disponible et devrait vérifier les champs utilisés ;
- la garde cfg n'inclut pas target_env = "gnu" : elle s'active
  aussi sur musl, alors que les commentaires de disk.rs disent que
  l'ABI musl n'est pas prouvée/désactivée ; cargo check pour
  aarch64-unknown-linux-musl confirme que cette branche FFI est
  bien compilée ;
- le message d'erreur disk.rs:51 affirme « bionic/Termux non
  prouvé » de manière codée en dur ; sur musl la branche est au
  contraire activée.

---

## M-10 — Schéma, documentation et tests donnent une assurance supérieure à la réalité

- Déterminisme du JSON surestimé : docs/schema-v1.md affirme
  « même entrée => même sortie ». Le test json_is_deterministic
  (tests/render.rs:70-81) ne teste que deux rendus du même Report
  déjà collecté. Entre deux exécutions CLI réelles,
  collect_time_us, render_time_us, rss_kib et rss_hwm_kib varient.
  Formuler « ordre et structure déterministes pour un Report donné,
  champs de mesure non déterministes ».
- Ce n'est pas un JSON Schema exécutable : malgré le titre
  « Schéma JSON 1 / JSON Schema 1 », docs/schema-v1.md est une
  description Markdown en puces. Il n'existe pas de fichier
  .schema.json permettant une validation automatique par les
  agents ou la CI. Le publier avant stabilisation serait
  particulièrement utile, puisque le schéma 1 est déjà versionné.
- Validation JSON des tests trop faible : tests/render.rs:208-238
  vérifie seulement l'équilibrage des accolades en ignorant les
  chaînes ; cela ne prouve pas la validité JSON (virgules, tokens,
  syntaxe). Utiliser un vrai parseur en test (uniquement
  dev-dependency si la règle « zéro dépendance » ne concerne que
  l'exécution, ou validation via python3 -m json.tool dans la CI).
- Répertoires temporaires de tests : chemins prévisibles sous
  /tmp/opencode/megafetch-...-{pid} (tests/lot1.rs:10-19,
  tests/render.rs:8-17), suppression avant création, jamais
  nettoyés en fin de test. Prévoir un petit helper RAII de
  nettoyage et un suffixe aléatoire/monotone non prédictible.
- Documents non synchronisés avec l'état du dépôt :
  docs/lot1-bis-qualification.md s'intitule toujours « travail
  local, non publié » alors que la branche est poussée ; certaines
  mesures de binaire SHA-256/taille correspondent à un ancien
  environnement/commit sans rattachement clair à chaque section ;
  le pied de README anglais dit encore « no code published yet ».
  La non-exécution sur Termux, UML et i7-860 est en revanche
  honnêtement documentée.

---

## Mineurs associés L-01 / L-02 (même audit)

- L-01 — Code couleur mort et incompatible avec le sanitizer
  (terminal.rs:10-15,301-317) : use_color() retourne toujours
  false après les vérifications NO_COLOR/TERM, rendant ces
  branches inutiles. S'il était activé, pushln() appellerait
  sanitize_text() sur la chaîne contenant déjà \x1b[1m et
  transformerait ses propres codes ANSI en texte littéral
  \x1b[1m. Soit supprimer le code mort, soit sanitizer les données
  avant d'ajouter les styles de confiance.
- L-02 — Variables et appels sans effet : outermost_id calculé
  puis jeté via let _ = outermost_id (strat.rs:191,222,328),
  let _ = &mut conflicts (cpu.rs:99), let _ = class (os.rs:245),
  et Level::rank() jamais appelé (model.rs:20-27). Les retirer
  clarifierait le vrai modèle de décision.
