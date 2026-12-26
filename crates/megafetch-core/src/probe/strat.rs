// SPDX-License-Identifier: GPL-3.0-only

use crate::graph::{Edge, EdgeKind, Graph, Node, NodeKind};
use crate::model::{Level, ProbeState, Provenance};
use crate::probe::{path_exists, read_to_string, Context, ProbeLog, PROBE_STRAT_DETECT};
use crate::report::{ContextInfo, KernelInfo};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detection {
    pub name: String,
    pub level: Level,
    pub indices: Vec<String>,
    pub false_positives: Vec<String>,
}

pub struct StratResult {
    pub graph: Graph,
    pub detections: Vec<Detection>,
    pub limitations: Vec<String>,
}

#[derive(Debug, Default)]
struct StratTrace {
    reads_ok: Vec<String>,
    reads_empty: Vec<String>,
    reads_err: Vec<String>,
}

impl StratTrace {
    fn read(&mut self, path: &std::path::Path) -> Option<String> {
        match read_to_string(path) {
            Ok(text) => {
                let path_str = path.to_string_lossy().into_owned();
                if text.trim().is_empty() {
                    self.reads_empty.push(path_str);
                } else {
                    self.reads_ok.push(path_str);
                }
                Some(text)
            }
            Err(e) => {
                self.reads_err
                    .push(format!("{}: {e}", path.to_string_lossy()));
                None
            }
        }
    }
}

pub fn collect(
    ctx: &Context,
    kernel: &KernelInfo,
    ctx_info: &ContextInfo,
    probes: &mut ProbeLog,
) -> StratResult {
    let mut detections: Vec<Detection> = Vec::new();
    let mut limitations: Vec<String> = Vec::new();
    let mut trace = StratTrace::default();

    // Détections indépendantes : aucune élection par priorité exclusive.
    let termux = detect_termux(ctx);
    let proot = detect_proot(ctx, &mut trace);
    let uml = detect_uml(ctx, &mut trace);
    let container = detect_container(ctx, &mut trace);
    let ssh = detect_ssh(ctx);
    let ci = detect_ci(ctx);
    for d in [&termux, &proot, &uml, &container, &ssh, &ci]
        .into_iter()
        .flatten()
    {
        detections.push(d.clone());
    }

    // Source réelle de l'observation du noyau (procfs ou syscall:uname).
    let kernel_source = if kernel.release.value.is_some() {
        kernel.release.provenance.source.clone()
    } else {
        "observation noyau indisponible".to_string()
    };
    let kernel_level = kernel.release.level;
    let kernel_label = match &kernel.release.value {
        Some(v) => format!("noyau Linux {v}"),
        None => "noyau Linux (release INCONNU)".to_string(),
    };

    let mut graph = Graph::new();

    // Hôte : identité matérielle non observable depuis ce processus.
    graph.push_node(Node {
        id: "host".into(),
        kind: NodeKind::Host,
        label: "hôte (machine)".into(),
        level: Level::Inconnu,
        details: vec![(
            "limite".into(),
            "identité matérielle non observable depuis ce processus".into(),
        )],
    });

    // Noyau hôte (observé, ou noyau sous UML).
    if let Some(d) = &uml {
        let uml_label = if d.level == Level::Lu {
            format!("{kernel_label} (UML)")
        } else {
            format!("noyau UML possible (hostfs seul, faux positif possible) {kernel_label}")
        };
        graph.push_node(Node {
            id: "kernel:uml".into(),
            kind: NodeKind::Kernel,
            label: uml_label,
            level: d.level,
            details: vec![("détection".into(), "UML".into())],
        });
        graph.push_node(Node {
            id: "kernel".into(),
            kind: NodeKind::Kernel,
            label: "noyau hôte (sous UML, non observable)".into(),
            level: Level::Inconnu,
            details: vec![(
                "limite".into(),
                "noyau hôte non observable depuis le noyau UML".into(),
            )],
        });
    } else {
        graph.push_node(Node {
            id: "kernel".into(),
            kind: NodeKind::Kernel,
            label: kernel_label,
            level: kernel_level,
            details: vec![("source".into(), kernel_source.clone())],
        });
    }
    let observed_kernel = if uml.is_some() {
        "kernel:uml"
    } else {
        "kernel"
    };

    // Environnements : chaque détection retenue devient un nœud typé, sans élection.
    let mut env_ids: Vec<(&str, String)> = Vec::new(); // (detection name, node id)
    if let Some(d) = &termux {
        push_env_node(&mut graph, "env:termux", "Termux", d);
        env_ids.push(("termux", "env:termux".into()));
    }
    if let Some(d) = &proot {
        push_env_node(&mut graph, "env:proot", "PRoot (interception ptrace)", d);
        env_ids.push(("proot", "env:proot".into()));
    }
    if let Some(d) = &container {
        push_env_node(&mut graph, "env:container", "conteneur", d);
        env_ids.push(("conteneur", "env:container".into()));
    }

    // Shell et terminal.
    let shell_level = ctx_info.shell.level;
    let shell_label = ctx_info
        .shell
        .value
        .clone()
        .unwrap_or_else(|| "shell inconnu".into());
    graph.push_node(Node {
        id: "shell".into(),
        kind: NodeKind::Shell,
        label: shell_label,
        level: shell_level,
        details: Vec::new(),
    });

    let term_level = ctx_info.terminal_type.level;
    let term_label = ctx_info
        .terminal_type
        .value
        .clone()
        .unwrap_or_else(|| "terminal inconnu".into());
    graph.push_node(Node {
        id: "terminal".into(),
        kind: NodeKind::Terminal,
        label: term_label,
        level: term_level,
        details: Vec::new(),
    });

    // Contexte SSH/CI : nœuds de service, jamais des couches d'exécution.
    if let Some(d) = &ssh {
        push_service_node(&mut graph, "ctx:ssh", "session SSH", d);
    }
    if let Some(d) = &ci {
        push_service_node(&mut graph, "ctx:ci", "CI", d);
    }

    // Frontière de visibilité : terminal du graphe.
    graph.push_node(Node {
        id: "beyond".into(),
        kind: NodeKind::VisibilityBoundary,
        label: "au-delà : non observable depuis ce processus".into(),
        level: Level::Inconnu,
        details: vec![
            (
                "raison".into(),
                "MegaFetch n'observe que ce qui est lisible depuis le périmètre courant".into(),
            ),
            (
                "garantie".into(),
                "aucune couche non observée n'est affirmée".into(),
            ),
        ],
    });

    // Arêtes : nivelées au minimum des nœuds reliés ; provenance issue de l'observation réelle.
    let terminal_level = graph_level(&graph, "terminal");
    add_edge(
        &mut graph,
        "terminal",
        "shell",
        EdgeKind::PresentsVia,
        terminal_level,
        Provenance::new(
            "env:TERM + proc/self/fd",
            "terminal présente le shell (relation déduite)",
        )
        .with_limit("relation d'affichage déduite, pas une topologie matérielle prouvée"),
    );

    // Shell -> chaque environnement retenu (le processus s'exécute dans chacun).
    // Si aucun environnement, shell -> noyau observé.
    if env_ids.is_empty() {
        add_edge(
            &mut graph,
            "shell",
            observed_kernel,
            EdgeKind::RunsOn,
            shell_level,
            Provenance::new(
                kernel_source.clone(),
                "processus courant dans le noyau observé",
            ),
        );
    } else {
        for (_, id) in &env_ids {
            add_edge(
                &mut graph,
                "shell",
                id,
                EdgeKind::RunsOn,
                shell_level,
                Provenance::new(
                    format!("{} + env/procfs", kernel_source),
                    "le processus shell s'exécute dans cet environnement détecté",
                )
                .with_limit("appartenance déduite des indices de détection, pas d'une frontière noyau prouvée"),
            );
        }
    }

    // Chaque environnement partage le noyau observé.
    let env_levels: Vec<(String, Level)> = env_ids
        .iter()
        .map(|(_, id)| (id.clone(), graph_level(&graph, id)))
        .collect();
    for (id, level) in &env_levels {
        add_edge(
            &mut graph,
            id,
            observed_kernel,
            EdgeKind::SharesKernel,
            *level,
            Provenance::new(
                kernel_source.clone(),
                "même noyau observé depuis le processus (une seule release lue)",
            ),
        );
    }

    // PRoot intercepte les appels système (indice PRoot requis).
    if proot.is_some() {
        let proot_level = graph_level(&graph, "env:proot");
        add_edge(
            &mut graph,
            "env:proot",
            observed_kernel,
            EdgeKind::InterceptsSyscalls,
            proot_level,
            Provenance::new(
                "indices PRoot (env/maps)",
                "interception des appels système par PRoot (ptrace)",
            )
            .with_limit(
                "interception attestée par les indices PRoot, pas par une trace syscall observée",
            ),
        );
    }

    // Imbrications uniquement prouvées.
    // PRoot sous Termux : prouvé seulement si un chemin PRoot_* est sous le préfixe Termux.
    if let (Some(p), Some(t), Some(prefix)) = (
        &proot,
        &termux,
        ctx.env.get("PREFIX").map(|s| s.to_string()),
    ) {
        let under_termux = ["PROOT_TMP_DIR", "PROOT_LOADER", "PROOT_LOADER_32"]
            .iter()
            .filter_map(|k| ctx.env.get(k))
            .any(|v| v.starts_with(&prefix));
        if under_termux {
            add_edge(
                &mut graph,
                "env:proot",
                "env:termux",
                EdgeKind::RunsOn,
                p.level.min(t.level),
                Provenance::new(
                    "env:PROOT_* sous env:PREFIX",
                    "imbrication PRoot sous Termux prouvée par les chemins de l'environnement",
                ),
            );
        }
    }

    // Noyau UML -> noyau hôte -> hôte -> frontière.
    if uml.is_some() {
        add_edge(
            &mut graph,
            "kernel:uml",
            "kernel",
            EdgeKind::RunsOn,
            kernel_level,
            Provenance::new(
                "signature UML (/proc/version, hostfs)",
                "le noyau UML s'exécute en espace utilisateur sur le noyau hôte",
            )
            .with_limit("noyau hôte non observable directement; relation structurelle UML"),
        );
        add_edge(
            &mut graph,
            "kernel",
            "host",
            EdgeKind::RunsOn,
            Level::Inconnu,
            Provenance::new("limite d'observation", "noyau hôte sur la machine")
                .with_limit("niveau INCONNU : l'hôte n'est pas observable, aucune affirmation"),
        );
    } else {
        add_edge(
            &mut graph,
            "kernel",
            "host",
            EdgeKind::RunsOn,
            Level::Inconnu,
            Provenance::new("limite d'observation", "noyau observé sur la machine").with_limit(
                "niveau INCONNU : identité de l'hôte non observable, aucune affirmation",
            ),
        );
    }
    add_edge(
        &mut graph,
        "host",
        "beyond",
        EdgeKind::RunsOn,
        Level::Inconnu,
        Provenance::new("limite d'observation", "frontière de visibilité")
            .with_limit("au-delà de l'hôte : non observable depuis ce processus"),
    );

    limitations.push("visibilité limitée au périmètre observable par ce processus".into());
    limitations.push("aucune escalade de privilège, aucun accès réseau".into());
    limitations.push(format!(
        "détections retenues: {}",
        detections
            .iter()
            .map(|d| format!("{}[{}]", d.name, d.level.as_str()))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    limitations.push(
        "imbrications entre environnements ajoutées uniquement si prouvées (sinon aucune arête)"
            .into(),
    );

    let detection_names: Vec<String> = detections
        .iter()
        .map(|d| format!("{}[{}]", d.name, d.level.as_str()))
        .collect();
    const STRAT_ENV_KEYS: &[&str] = &[
        "PREFIX",
        "TERMUX_VERSION",
        "PROOT_TMP_DIR",
        "PROOT_LOADER",
        "PROOT_LOADER_32",
        "PROOT_NO_SECCOMP",
        "container",
        "SSH_CONNECTION",
        "SSH_CLIENT",
        "SSH_TTY",
        "CI",
        "GITHUB_ACTIONS",
        "GITLAB_CI",
        "BUILDKITE",
        "JENKINS_URL",
        "CIRCLECI",
    ];
    let env_observed: Vec<&str> = STRAT_ENV_KEYS
        .iter()
        .copied()
        .filter(|k| ctx.env.get(k).is_some())
        .collect();
    let mut observed = Vec::new();
    if !trace.reads_ok.is_empty() {
        observed.push(format!("lectures réussies: {}", trace.reads_ok.join(", ")));
    }
    if !trace.reads_empty.is_empty() {
        observed.push(format!("lectures vides: {}", trace.reads_empty.join(", ")));
    }
    if !env_observed.is_empty() {
        observed.push(format!(
            "variables env pertinentes observées: {}",
            env_observed.join(",")
        ));
    }
    let (probe_state, strat_detail) = if !detection_names.is_empty() {
        let mut d = format!("détections retenues: {}", detection_names.join(", "));
        if !observed.is_empty() {
            d.push_str("; ");
            d.push_str(&observed.join("; "));
        }
        (ProbeState::Used, d)
    } else if !trace.reads_ok.is_empty() || !env_observed.is_empty() {
        let mut d = String::from("détection négative observée: aucune détection");
        if !observed.is_empty() {
            d.push_str("; ");
            d.push_str(&observed.join("; "));
        }
        (ProbeState::Used, d)
    } else {
        let mut d = String::from(
            "absence totale de données: aucune lecture non vide réussie ni variable env pertinente observée",
        );
        if !trace.reads_empty.is_empty() {
            d.push_str(&format!(
                "; lectures vides: {}",
                trace.reads_empty.join(", ")
            ));
        }
        if !trace.reads_err.is_empty() {
            d.push_str(&format!(
                "; lectures en échec: {}",
                trace.reads_err.join("; ")
            ));
        }
        (ProbeState::Unreadable, d)
    };
    probes.record(PROBE_STRAT_DETECT, probe_state, strat_detail);

    StratResult {
        graph,
        detections,
        limitations,
    }
}

fn push_env_node(graph: &mut Graph, id: &str, label: &str, d: &Detection) {
    let mut details = vec![("détection".into(), d.name.clone())];
    for i in &d.indices {
        details.push(("indice".into(), i.clone()));
    }
    for fp in &d.false_positives {
        details.push(("faux_positif_connu".into(), fp.clone()));
    }
    graph.push_node(Node {
        id: id.into(),
        kind: NodeKind::Environment,
        label: label.into(),
        level: d.level,
        details,
    });
}

fn push_service_node(graph: &mut Graph, id: &str, label: &str, d: &Detection) {
    let mut details = vec![("détection".into(), d.name.clone())];
    for i in &d.indices {
        details.push(("indice".into(), i.clone()));
    }
    for fp in &d.false_positives {
        details.push(("faux_positif_connu".into(), fp.clone()));
    }
    graph.push_node(Node {
        id: id.into(),
        kind: NodeKind::Service,
        label: label.into(),
        level: d.level,
        details,
    });
}

fn graph_level(graph: &Graph, id: &str) -> Level {
    graph
        .nodes
        .iter()
        .find(|n| n.id == id)
        .map(|n| n.level)
        .unwrap_or(Level::Inconnu)
}

/// Ajoute une arête dont le niveau est le minimum des niveaux des nœuds reliés.
fn add_edge(
    graph: &mut Graph,
    from: &str,
    to: &str,
    kind: EdgeKind,
    level_hint: Level,
    provenance: Provenance,
) {
    let from_level = graph_level(graph, from);
    let to_level = graph_level(graph, to);
    let level = from_level.min(to_level).min(level_hint);
    graph.push_edge(Edge {
        from: from.into(),
        to: to.into(),
        kind,
        level,
        provenance,
    });
}

/// Niveau d'un indice : variable d'environnement seule = DÉCLARÉ, jamais LU.
fn env_only_level(has_non_env_index: bool) -> Level {
    if has_non_env_index {
        Level::Lu
    } else {
        Level::Declare
    }
}

fn detect_termux(ctx: &Context) -> Option<Detection> {
    let mut indices = Vec::new();
    let mut non_env = false;
    if let Some(prefix) = ctx.env.get("PREFIX") {
        if prefix.contains("com.termux") {
            indices.push(format!("env:PREFIX={prefix}"));
        }
    }
    if let Some(v) = ctx.env.get("TERMUX_VERSION") {
        indices.push(format!("env:TERMUX_VERSION={v}"));
    }
    if path_exists(&ctx.roots.root.join("data/data/com.termux/files/usr")) {
        indices.push("chemin /data/data/com.termux/files/usr présent".into());
        non_env = true;
    }
    if indices.is_empty() {
        return None;
    }
    Some(Detection {
        name: "termux".into(),
        level: env_only_level(non_env),
        indices,
        false_positives: vec![
            "variables d'environnement copiées ou forgées".into(),
            "présence d'un chemin sans exécution réelle dans Termux".into(),
        ],
    })
}

fn detect_proot(ctx: &Context, trace: &mut StratTrace) -> Option<Detection> {
    let mut indices = Vec::new();
    for k in [
        "PROOT_TMP_DIR",
        "PROOT_LOADER",
        "PROOT_LOADER_32",
        "PROOT_NO_SECCOMP",
    ] {
        if let Some(v) = ctx.env.get(k) {
            indices.push(format!("env:{k}={v}"));
        }
    }
    // Détection ciblée dans maps : libproot, /.proot, loader proot (pas de sous-chaîne libre).
    let mut maps_evidence = false;
    if let Some(maps) = trace.read(&ctx.roots.proc.join("self/maps")) {
        for line in maps.lines() {
            let hit = line.contains("libproot")
                || line.contains("/.proot")
                || line.contains("/proot-loader")
                || line
                    .split_whitespace()
                    .last()
                    .map(|p| p.rsplit('/').next().unwrap_or("").starts_with("proot"))
                    .unwrap_or(false);
            if hit {
                maps_evidence = true;
                break;
            }
        }
        if maps_evidence {
            indices.push(
                "/proc/self/maps contient un composant PRoot ciblé (libproot|/.proot|loader)"
                    .into(),
            );
        }
    }
    // TracerPid seul = faible, jamais une preuve PRoot.
    let tracer = trace
        .read(&ctx.roots.proc.join("self/status"))
        .and_then(|s| {
            s.lines().find_map(|line| {
                line.strip_prefix("TracerPid:")
                    .and_then(|r| r.trim().parse::<u32>().ok())
            })
        })
        .unwrap_or(0);
    if tracer > 0 && maps_evidence {
        indices.push(format!("TracerPid={tracer} (cohérent avec interception)"));
    }
    if indices.is_empty() {
        return None;
    }
    Some(Detection {
        name: "proot".into(),
        level: env_only_level(maps_evidence),
        indices,
        false_positives: vec![
            "TracerPid non nul peut être un débogueur (strace/gdb), pas PRoot".into(),
            "variables PROOT_* copiées dans un environnement non-PRoot".into(),
        ],
    })
}

fn detect_uml(ctx: &Context, trace: &mut StratTrace) -> Option<Detection> {
    let mut indices = Vec::new();
    let mut strong = false;
    // Signatures précises : pas de contains("uml") libre.
    if let Some(ver) = trace.read(&ctx.roots.proc.join("version")) {
        if ver.contains("User Mode Linux") {
            indices.push("/proc/version contient 'User Mode Linux'".into());
            strong = true;
        }
    }
    if let Some(filesystems) = trace.read(&ctx.roots.proc.join("filesystems")) {
        if filesystems
            .lines()
            .any(|l| l.trim() == "nodev\thostfs" || l.trim() == "hostfs")
        {
            indices.push("/proc/filesystems expose hostfs".into());
        }
    }
    if indices.is_empty() {
        return None;
    }
    // hostfs seul = indice faible : DÉCLARÉ, jamais MESURÉ/LU, faux positif possible affiché.
    let level = if strong { Level::Lu } else { Level::Declare };
    let mut false_positives =
        vec!["chaîne 'User Mode Linux' présente dans un noyau non-UML (très improbable)".into()];
    if !strong {
        false_positives.push(
            "hostfs peut être monté hors UML (module noyau) : détection par hostfs seul = DÉCLARÉE, non prouvée"
                .into(),
        );
    }
    Some(Detection {
        name: "uml".into(),
        level,
        indices,
        false_positives,
    })
}

fn detect_container(ctx: &Context, trace: &mut StratTrace) -> Option<Detection> {
    let mut indices = Vec::new();
    if path_exists(&ctx.roots.root.join(".dockerenv")) {
        indices.push("/.dockerenv présent".into());
    }
    if path_exists(&ctx.roots.run.join(".containerenv")) {
        indices.push("/run/.containerenv présent".into());
    }
    if let Some(cg) = trace.read(&ctx.roots.proc.join("1/cgroup")) {
        let l = cg.to_lowercase();
        for marker in ["docker", "containerd", "kubepods", "lxc", "cri-o", "podman"] {
            if l.contains(marker) {
                indices.push(format!("/proc/1/cgroup contient '{marker}'"));
                break;
            }
        }
    }
    if let Some(cg) = trace.read(&ctx.roots.proc.join("self/cgroup")) {
        let l = cg.to_lowercase();
        for marker in ["docker", "containerd", "kubepods", "lxc", "cri-o"] {
            if l.contains(marker) {
                indices.push(format!("/proc/self/cgroup contient '{marker}'"));
                break;
            }
        }
    }
    if let Some(v) = ctx.env.get("container") {
        let vl = v.to_ascii_lowercase();
        if !matches!(vl.as_str(), "0" | "false" | "no" | "") {
            indices.push(format!("env:container={v}"));
        }
        // container=0 : rejeté, pas un indice.
    }
    if indices.is_empty() {
        return None;
    }
    let non_env = indices.iter().any(|i| !i.starts_with("env:container"));
    Some(Detection {
        name: "conteneur".into(),
        level: env_only_level(non_env),
        indices,
        false_positives: vec![
            "marqueurs de conteneur résiduels dans une image".into(),
            "variable d'environnement container= forgée".into(),
        ],
    })
}

fn detect_ssh(ctx: &Context) -> Option<Detection> {
    let mut indices = Vec::new();
    for k in ["SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY"] {
        if let Some(v) = ctx.env.get(k) {
            indices.push(format!("env:{k}={v}"));
        }
    }
    if indices.is_empty() {
        return None;
    }
    Some(Detection {
        name: "ssh".into(),
        level: Level::Declare, // variables d'environnement seules
        indices,
        false_positives: vec!["variables SSH exportées manuellement hors session SSH".into()],
    })
}

fn detect_ci(ctx: &Context) -> Option<Detection> {
    let mut indices = Vec::new();
    for k in [
        "CI",
        "GITHUB_ACTIONS",
        "GITLAB_CI",
        "BUILDKITE",
        "JENKINS_URL",
        "CIRCLECI",
    ] {
        if let Some(v) = ctx.env.get(k) {
            let vl = v.to_ascii_lowercase();
            if k == "CI" && matches!(vl.as_str(), "false" | "0" | "no" | "") {
                continue;
            }
            indices.push(format!("env:{k}={v}"));
        }
    }
    if indices.is_empty() {
        return None;
    }
    Some(Detection {
        name: "ci".into(),
        level: Level::Declare,
        indices,
        false_positives: vec!["variable CI positionnée manuellement".into()],
    })
}
