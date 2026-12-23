// SPDX-License-Identifier: GPL-3.0-only

use crate::graph::{Edge, EdgeKind, Graph, Node, NodeKind};
use crate::model::{Level, Provenance};
use crate::probe::{path_exists, read_to_string, Context};
use crate::report::ContextInfo;

#[derive(Debug, Clone)]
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

pub fn collect(ctx: &Context, kernel_release: Option<&str>, ctx_info: &ContextInfo) -> StratResult {
    let mut graph = Graph::new();
    let mut detections: Vec<Detection> = Vec::new();
    let mut limitations: Vec<String> = Vec::new();

    let klabel = kernel_release.unwrap_or("inconnu").to_string();
    graph.push_node(Node {
        id: "kernel".into(),
        kind: NodeKind::Kernel,
        label: format!("Linux {klabel}"),
        details: Vec::new(),
    });

    let termux = detect_termux(ctx);
    let proot = detect_proot(ctx);
    let uml = detect_uml(ctx);
    let container = detect_container(ctx);
    let ssh = detect_ssh(ctx);
    let ci = detect_ci(ctx);

    // Determine current (innermost) environment and optional outer layers.
    let (current_id, current_label, current_kind, current_level, current_indices, current_fp) =
        if let Some(d) = &uml {
            (
                "env:uml".to_string(),
                "noyau UML (User-Mode Linux)".to_string(),
                "uml".to_string(),
                d.level,
                d.indices.clone(),
                d.false_positives.clone(),
            )
        } else if let Some(d) = &proot {
            (
                "env:proot".to_string(),
                "PRoot (interception ptrace)".to_string(),
                "proot".to_string(),
                d.level,
                d.indices.clone(),
                d.false_positives.clone(),
            )
        } else if let Some(d) = &container {
            (
                "env:container".to_string(),
                "conteneur".to_string(),
                "conteneur".to_string(),
                d.level,
                d.indices.clone(),
                d.false_positives.clone(),
            )
        } else if let Some(d) = &termux {
            (
                "env:termux".to_string(),
                "Termux".to_string(),
                "termux".to_string(),
                d.level,
                d.indices.clone(),
                d.false_positives.clone(),
            )
        } else {
            (
                "env:natif".to_string(),
                "natif (aucun indice d'isolation détecté)".to_string(),
                "natif".to_string(),
                Level::Declare,
                vec!["aucun indicateur PRoot/UML/conteneur/Termux détecté".into()],
                vec![
                    "absence d'indice fort d'isolation n'est pas une preuve d'absence d'isolation"
                        .into(),
                ],
            )
        };

    // Record detections (all that fired)
    let mut seen_names: Vec<String> = Vec::new();
    fn maybe_push(d: Option<&Detection>, seen: &mut Vec<String>, out: &mut Vec<Detection>) {
        if let Some(d) = d {
            if !seen.iter().any(|n| n == &d.name) {
                seen.push(d.name.clone());
                out.push(d.clone());
            }
        }
    }
    maybe_push(uml.as_ref(), &mut seen_names, &mut detections);
    maybe_push(proot.as_ref(), &mut seen_names, &mut detections);
    maybe_push(container.as_ref(), &mut seen_names, &mut detections);
    maybe_push(termux.as_ref(), &mut seen_names, &mut detections);
    if !seen_names.iter().any(|n| n == "natif") && current_kind == "natif" {
        seen_names.push("natif".to_string());
        detections.push(Detection {
            name: "natif".into(),
            level: Level::Declare,
            indices: current_indices.clone(),
            false_positives: current_fp.clone(),
        });
    }
    maybe_push(ssh.as_ref(), &mut seen_names, &mut detections);
    maybe_push(ci.as_ref(), &mut seen_names, &mut detections);

    let mut details = vec![("détection".into(), current_kind.clone())];
    for idx in &current_indices {
        details.push(("indice".into(), idx.clone()));
    }
    for fp in &current_fp {
        details.push(("faux_positif_connu".into(), fp.clone()));
    }
    graph.push_node(Node {
        id: current_id.clone(),
        kind: NodeKind::Environment,
        label: current_label.clone(),
        details,
    });

    // Primary chain: shell -> current_env -> [outer_env ->] kernel -> beyond
    let kprov = Provenance::new(
        ctx.roots
            .proc
            .join("sys/kernel/osrelease")
            .to_string_lossy(),
        "noyau observé via procfs",
    )
    .with_limit(
        "partage de noyau observé depuis ce processus; l'hôte au-delà n'est pas observable",
    );

    // Shell node
    let shell_label = ctx_info
        .shell
        .value
        .clone()
        .unwrap_or_else(|| "shell inconnu".into());
    graph.push_node(Node {
        id: "shell".into(),
        kind: NodeKind::Shell,
        label: shell_label,
        details: Vec::new(),
    });
    graph.push_edge(Edge {
        from: "shell".into(),
        to: current_id.clone(),
        kind: EdgeKind::RunsOn,
        level: Level::Lu,
        provenance: Provenance::new(
            "/proc/self",
            "processus courant observé dans l'environnement courant",
        ),
    });

    // Terminal node
    let term_label = ctx_info
        .terminal
        .value
        .clone()
        .unwrap_or_else(|| "terminal inconnu".into());
    graph.push_node(Node {
        id: "terminal".into(),
        kind: NodeKind::Terminal,
        label: term_label,
        details: Vec::new(),
    });
    graph.push_edge(Edge {
        from: "terminal".into(),
        to: "shell".into(),
        kind: EdgeKind::PresentsVia,
        level: Level::Declare,
        provenance: Provenance::new("env/procfs", "association terminal/shell déduite")
            .with_limit("relation d'affichage déduite, pas une topologie matérielle prouvée"),
    });

    // Outer env layering (Termux outside proot/container)
    let mut outermost_id = current_id.clone();
    if let Some(d) = &termux {
        if current_kind == "proot" || current_kind == "conteneur" {
            let mut tdetails = vec![("détection".into(), "termux".into())];
            for i in &d.indices {
                tdetails.push(("indice".into(), i.clone()));
            }
            for fp in &d.false_positives {
                tdetails.push(("faux_positif_connu".into(), fp.clone()));
            }
            graph.push_node(Node {
                id: "env:termux".into(),
                kind: NodeKind::Environment,
                label: "Termux".into(),
                details: tdetails,
            });
            graph.push_edge(Edge {
                from: current_id.clone(),
                to: "env:termux".into(),
                kind: EdgeKind::RunsOn,
                level: d.level,
                provenance: Provenance::new("env/procfs", "indices Termux")
                    .with_limit("imbrication déduite des indices locaux"),
            });
            graph.push_edge(Edge {
                from: "env:termux".into(),
                to: "kernel".into(),
                kind: EdgeKind::SharesKernel,
                level: Level::Lu,
                provenance: kprov.clone(),
            });
            outermost_id = "env:termux".into();
        }
    }

    // current env -> kernel
    graph.push_edge(Edge {
        from: current_id.clone(),
        to: "kernel".into(),
        kind: EdgeKind::RunsOn,
        level: Level::Lu,
        provenance: kprov.clone(),
    });
    graph.push_edge(Edge {
        from: current_id.clone(),
        to: "kernel".into(),
        kind: EdgeKind::SharesKernel,
        level: Level::Lu,
        provenance: kprov.clone(),
    });

    if current_kind == "proot" {
        graph.push_edge(Edge { from: current_id.clone(), to: "kernel".into(), kind: EdgeKind::InterceptsSyscalls,
            level: proot.as_ref().map(|d| d.level).unwrap_or(Level::Declare),
            provenance: Provenance::new("procfs/env", "indices PRoot (ptrace/interception)")
                .with_limit("PRoot intercepte les appels système via ptrace; la couche hôte n'est pas observable directement") });
    }

    // Context nodes
    if let Some(d) = &ssh {
        let mut ddetails = vec![("détection".into(), "ssh".into())];
        for i in &d.indices {
            ddetails.push(("indice".into(), i.clone()));
        }
        for fp in &d.false_positives {
            ddetails.push(("faux_positif_connu".into(), fp.clone()));
        }
        graph.push_node(Node {
            id: "ctx:ssh".into(),
            kind: NodeKind::Service,
            label: "session SSH".into(),
            details: ddetails,
        });
        graph.push_edge(Edge {
            from: "ctx:ssh".into(),
            to: current_id.clone(),
            kind: EdgeKind::PresentsVia,
            level: d.level,
            provenance: Provenance::new("env:SSH_*/TTY", "variables d'environnement SSH")
                .with_limit(
                    "présence de variables SSH, pas une preuve cryptographique de la session",
                ),
        });
    }
    if let Some(d) = &ci {
        let mut ddetails = vec![("détection".into(), "ci".into())];
        for i in &d.indices {
            ddetails.push(("indice".into(), i.clone()));
        }
        for fp in &d.false_positives {
            ddetails.push(("faux_positif_connu".into(), fp.clone()));
        }
        graph.push_node(Node {
            id: "ctx:ci".into(),
            kind: NodeKind::Service,
            label: "CI".into(),
            details: ddetails,
        });
        graph.push_edge(Edge {
            from: "ctx:ci".into(),
            to: current_id.clone(),
            kind: EdgeKind::RunsOn,
            level: d.level,
            provenance: Provenance::new(
                "env:CI/GITHUB_ACTIONS/...",
                "variables d'environnement CI",
            )
            .with_limit("variables déclarées par l'environnement CI"),
        });
    }

    // Visibility boundary - mandatory
    graph.push_node(Node {
        id: "beyond".into(),
        kind: NodeKind::VisibilityBoundary,
        label: "au-delà : non observable depuis ce processus".into(),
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
    graph.push_edge(Edge { from: "kernel".into(), to: "beyond".into(), kind: EdgeKind::RunsOn, level: Level::Inconnu,
        provenance: Provenance::new("limite d'observation", "frontière de visibilité")
            .with_limit("l'hôte ou les couches supérieures peuvent exister mais ne sont pas observables depuis ce processus") });

    limitations.push("visibilité limitée au périmètre observable par ce processus".into());
    limitations.push("aucune escalade de privilège, aucun accès réseau".into());
    limitations.push(format!(
        "environnement courant détecté: {current_kind} (niveau {})",
        current_level.as_str()
    ));
    let _ = outermost_id; // used for layering decisions above

    StratResult {
        graph,
        detections,
        limitations,
    }
}

fn detect_termux(ctx: &Context) -> Option<Detection> {
    let mut indices = Vec::new();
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
    }
    if indices.is_empty() {
        return None;
    }
    let level = if indices.len() >= 2 {
        Level::Lu
    } else {
        Level::Declare
    };
    Some(Detection {
        name: "termux".into(),
        level,
        indices,
        false_positives: vec![
            "variables d'environnement copiées ou forgées".into(),
            "présence d'un chemin sans exécution réelle dans Termux".into(),
        ],
    })
}

fn detect_proot(ctx: &Context) -> Option<Detection> {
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
    let tracer = read_to_string(&ctx.roots.proc.join("self/status"))
        .ok()
        .and_then(|s| {
            for line in s.lines() {
                if let Some(rest) = line.strip_prefix("TracerPid:") {
                    return rest.trim().parse::<u32>().ok();
                }
            }
            None
        });
    let tracer_nonzero = tracer.unwrap_or(0) > 0;
    if tracer_nonzero {
        indices.push(format!(
            "TracerPid={} (ptrace actif, indice faible)",
            tracer.unwrap_or(0)
        ));
    }
    if let Ok(maps) = read_to_string(&ctx.roots.proc.join("self/maps")) {
        if maps.contains("proot") || maps.contains("/.proot") {
            indices.push("référence proot dans /proc/self/maps".into());
        }
    }
    if indices.is_empty() {
        return None;
    }
    let has_strong = indices
        .iter()
        .any(|i| i.starts_with("env:PROOT_") || i.contains("/proc/self/maps"));
    if !has_strong {
        // TracerPid seul = indice faible, pas une preuve PRoot (débogueur possible).
        return None;
    }
    Some(Detection {
        name: "proot".into(),
        level: Level::Lu,
        indices,
        false_positives: vec![
            "TracerPid non nul peut être un débogueur (strace/gdb), pas PRoot".into(),
            "variables PROOT_* copiées dans un environnement non-PRoot".into(),
        ],
    })
}

fn detect_uml(ctx: &Context) -> Option<Detection> {
    let mut indices = Vec::new();
    if let Ok(ver) = read_to_string(&ctx.roots.proc.join("version")) {
        if ver.contains("User Mode Linux") || ver.to_lowercase().contains("uml") {
            indices.push("/proc/version contient UML/User Mode Linux".into());
        }
    }
    if let Ok(cpu) = read_to_string(&ctx.roots.proc.join("cpuinfo")) {
        let l = cpu.to_lowercase();
        if l.contains("user-mode linux") || l.contains("uml") {
            indices.push("/proc/cpuinfo contient une signature UML".into());
        }
    }
    if let Ok(filesystems) = read_to_string(&ctx.roots.proc.join("filesystems")) {
        if filesystems.lines().any(|l| l.contains("hostfs")) {
            indices.push("/proc/filesystems expose hostfs".into());
        }
    }
    if indices.is_empty() {
        return None;
    }
    let level = if indices.len() >= 2 {
        Level::Lu
    } else {
        Level::Declare
    };
    Some(Detection {
        name: "uml".into(),
        level,
        indices,
        false_positives: vec!["chaîne 'uml' présente pour une autre raison (rare)".into()],
    })
}

fn detect_container(ctx: &Context) -> Option<Detection> {
    let mut indices = Vec::new();
    if path_exists(&ctx.roots.root.join(".dockerenv")) {
        indices.push("/.dockerenv présent".into());
    }
    if path_exists(&ctx.roots.run.join(".containerenv"))
        || path_exists(&ctx.roots.root.join("run/.containerenv"))
    {
        indices.push("/run/.containerenv présent".into());
    }
    if let Ok(cg) = read_to_string(&ctx.roots.proc.join("1/cgroup")) {
        let l = cg.to_lowercase();
        for marker in ["docker", "containerd", "kubepods", "lxc", "cri-o", "podman"] {
            if l.contains(marker) {
                indices.push(format!("/proc/1/cgroup contient '{marker}'"));
                break;
            }
        }
    }
    if let Ok(cg) = read_to_string(&ctx.roots.proc.join("self/cgroup")) {
        let l = cg.to_lowercase();
        for marker in ["docker", "containerd", "kubepods", "lxc", "cri-o"] {
            if l.contains(marker) {
                indices.push(format!("/proc/self/cgroup contient '{marker}'"));
                break;
            }
        }
    }
    if let Some(v) = ctx.env.get("container") {
        indices.push(format!("env:container={v}"));
    }
    if indices.is_empty() {
        return None;
    }
    let strong = indices.iter().any(|i| {
        i.starts_with("/.")
            || i.contains(".containerenv")
            || i.contains("/proc/1/cgroup")
            || i.contains("/proc/self/cgroup")
    });
    Some(Detection {
        name: "conteneur".into(),
        level: if strong { Level::Lu } else { Level::Declare },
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
        level: Level::Declare,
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
