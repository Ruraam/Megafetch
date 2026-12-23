// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Candidate, Conflict, Field, Level, Provenance};
use crate::probe::{read_link, read_to_string_trim, Context};
use crate::report::ContextInfo;

pub struct ContextResult {
    pub info: ContextInfo,
    pub conflicts: Vec<Conflict>,
}

pub fn collect(ctx: &Context) -> ContextResult {
    let mut conflicts = Vec::new();

    let hostname = collect_hostname(ctx, &mut conflicts);
    let user = collect_user(ctx);
    let shell = collect_shell(ctx);
    let terminal = collect_terminal(ctx, &mut conflicts);

    ContextResult {
        info: ContextInfo {
            user,
            hostname,
            shell,
            terminal,
        },
        conflicts,
    }
}

fn collect_hostname(ctx: &Context, conflicts: &mut Vec<Conflict>) -> Field<String> {
    let proc_path = ctx.roots.proc.join("sys/kernel/hostname");
    let proc_val = read_to_string_trim(&proc_path)
        .ok()
        .filter(|s| !s.is_empty());
    let env_val = ctx
        .env
        .get("HOSTNAME")
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty());

    match (proc_val, env_val) {
        (Some(p), Some(e)) if p != e => {
            conflicts.push(Conflict {
                field: "context.hostname".into(),
                candidates: vec![
                    Candidate {
                        value: p.clone(),
                        level: Level::Lu,
                        source: proc_path.to_string_lossy().into_owned(),
                        method: "lecture /proc/sys/kernel/hostname".into(),
                        freshness: "collecte".into(),
                        limits: vec!["hostname noyau visible dans ce périmètre".into()],
                    },
                    Candidate {
                        value: e.clone(),
                        level: Level::Declare,
                        source: "env:HOSTNAME".into(),
                        method: "variable d'environnement HOSTNAME".into(),
                        freshness: "collecte".into(),
                        limits: vec![
                            "déclaré par l'environnement, peut être obsolète ou forgé".into()
                        ],
                    },
                ],
                note: "hostname noyau et $HOSTNAME divergent ; valeurs rapportées sans arbitrage"
                    .into(),
            });
            Field::unknown(
                Provenance::new(proc_path.to_string_lossy(), "hostname: conflit proc vs env")
                    .with_limit("conflit: voir champs conflicts"),
            )
        }
        (Some(p), _) => Field::known(
            p,
            Level::Lu,
            Provenance::new(
                proc_path.to_string_lossy(),
                "lecture /proc/sys/kernel/hostname",
            ),
        ),
        (None, Some(e)) => Field::known(
            e,
            Level::Declare,
            Provenance::new("env:HOSTNAME", "variable d'environnement HOSTNAME")
                .with_limit("hostname noyau illisible; valeur déclarée uniquement"),
        ),
        (None, None) => {
            // Repli syscall uname(2) nodename / gethostname sans sous-processus.
            if let Some(name) = crate::probe::os::uname_hostname_fallback() {
                return Field::known(
                    name,
                    Level::Lu,
                    Provenance::new("syscall:uname", "appel système uname(2) nodename (repli procfs/env absent)")
                        .with_limit("hostname noyau lu via uname(2) car /proc/sys/kernel/hostname et $HOSTNAME indisponibles"),
                );
            }
            Field::unknown(
                Provenance::new(proc_path.to_string_lossy(), "lecture hostname")
                    .with_limit("ni /proc/sys/kernel/hostname ni $HOSTNAME disponibles; repli uname(2) indisponible"),
            )
        }
    }
}

fn collect_user(ctx: &Context) -> Field<String> {
    // Prefer env name (declare) but be explicit. Also include uid as limit when known.
    let uid = ctx.euid.map(|u| u.to_string());
    let name = ctx
        .env
        .get("USER")
        .or_else(|| ctx.env.get("LOGNAME"))
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty());
    match name {
        Some(n) => {
            let mut p = Provenance::new("env:USER/LOGNAME", "variable d'environnement");
            if let Some(uid) = uid {
                p = p.with_limit(format!("euid={uid} (lu depuis /proc/self/status)"));
            }
            p = p.with_limit(
                "nom déclaré par l'environnement, non vérifié contre la base de comptes",
            );
            Field::known(n, Level::Declare, p)
        }
        None => {
            if let Some(uid) = uid {
                Field::known(
                    format!("euid:{uid}"),
                    Level::Lu,
                    Provenance::new(
                        ctx.roots.proc.join("self/status").to_string_lossy(),
                        "lecture Uid euid depuis /proc/self/status",
                    )
                    .with_limit("seul l'UID effectif (euid) numérique est connu; nom d'utilisateur non résolu"),
                )
            } else {
                Field::unknown(
                    Provenance::new("env:USER/LOGNAME,/proc/self/status", "utilisateur")
                        .with_limit("ni variable d'environnement ni UID lisible"),
                )
            }
        }
    }
}

fn collect_shell(ctx: &Context) -> Field<String> {
    // $SHELL is the configured login shell (declared). Parent comm is the running process.
    if let Some(shell) = ctx.env.get("SHELL").filter(|s| !s.is_empty()) {
        let mut p = Provenance::new("env:SHELL", "variable d'environnement SHELL");
        // enrich with parent comm if available
        if let Some(ppid) = ctx.ppid {
            let comm_path = ctx.roots.proc.join(ppid.to_string()).join("comm");
            if let Ok(comm) = read_to_string_trim(&comm_path) {
                if !comm.is_empty() {
                    p = p.with_limit(format!("processus parent (ppid={ppid}) comm={comm}"));
                }
            }
        }
        p = p.with_limit("shell déclaré, pas forcément le processus shell courant");
        return Field::known(shell.to_string(), Level::Declare, p);
    }
    // fallback to parent comm
    if let Some(ppid) = ctx.ppid {
        let comm_path = ctx.roots.proc.join(ppid.to_string()).join("comm");
        if let Ok(comm) = read_to_string_trim(&comm_path) {
            if !comm.is_empty() {
                return Field::known(
                    comm,
                    Level::Lu,
                    Provenance::new(comm_path.to_string_lossy(), "lecture /proc/<ppid>/comm")
                        .with_limit("nom du processus parent, pas une déclaration $SHELL"),
                );
            }
        }
    }
    Field::unknown(
        Provenance::new("env:SHELL,/proc/<ppid>/comm", "détection shell")
            .with_limit("aucune source disponible"),
    )
}

fn collect_terminal(ctx: &Context, conflicts: &mut Vec<Conflict>) -> Field<String> {
    let term_env = ctx
        .env
        .get("TERM")
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty());
    let term_program = ctx
        .env
        .get("TERM_PROGRAM")
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty());
    let colorterm = ctx
        .env
        .get("COLORTERM")
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty());

    // tty réel via /proc/self/fd/0,1,2 (pas seulement stdin)
    let mut tty: Option<String> = None;
    let mut tty_source = ctx.roots.proc.join("self/fd/0");
    for fd in ["0", "1", "2"] {
        let p = ctx.roots.proc.join(format!("self/fd/{fd}"));
        if let Ok(link) = read_link(&p) {
            if link.starts_with("/dev/pts/") || link.starts_with("/dev/tty") {
                tty = Some(link);
                tty_source = p;
                break;
            }
        }
    }

    // Build a declared terminal description
    let mut declared_parts: Vec<String> = Vec::new();
    if let Some(ref t) = term_program {
        declared_parts.push(t.clone());
    }
    if let Some(ref t) = term_env {
        if !declared_parts.iter().any(|x| x == t) {
            declared_parts.push(format!("TERM={t}"));
        }
    }
    if let Some(ref c) = colorterm {
        declared_parts.push(format!("COLORTERM={c}"));
    }
    let declared = if declared_parts.is_empty() {
        None
    } else {
        Some(declared_parts.join(" "))
    };

    // Conflict case per spec: "TERM déclaré contre tty réel" - when TERM claims a terminal
    // but there is no real tty (e.g. pipe/non-tty), or TERM is dumb/missing while tty exists.
    let has_real_tty = tty.is_some();
    let term_claims_interactive = term_env
        .as_ref()
        .map(|t| t != "dumb" && !t.is_empty())
        .unwrap_or(false);

    if let (Some(t), false) = (&term_env, has_real_tty) {
        if term_claims_interactive {
            conflicts.push(Conflict {
                field: "context.terminal".into(),
                candidates: vec![
                    Candidate {
                        value: format!("TERM={t}"),
                        level: Level::Declare,
                        source: "env:TERM".into(),
                        method: "variable d'environnement TERM".into(),
                        freshness: "collecte".into(),
                        limits: vec!["déclaré par l'environnement".into()],
                    },
                    Candidate {
                        value: "pas de tty".into(),
                        level: Level::Lu,
                        source: tty_source.to_string_lossy().into_owned(),
                        method: "lecture du lien /proc/self/fd/0".into(),
                        freshness: "collecte".into(),
                        limits: vec!["stdin n'est pas un device tty".into()],
                    },
                ],
                note: "TERM déclare un terminal interactif mais stdin n'est pas un tty ; contradiction rapportée".into(),
            });
            return Field::unknown(
                Provenance::new(
                    "env:TERM,/proc/self/fd/0",
                    "terminal: conflit TERM vs tty réel",
                )
                .with_limit("conflit: voir champs conflicts"),
            );
        }
    }

    // Normal cases
    if let Some(ref tty_path) = tty {
        let mut p = Provenance::new(
            tty_source.to_string_lossy(),
            "lecture /proc/self/fd/{0,1,2} (tty réel)",
        );
        if let Some(ref d) = declared {
            p = p.with_limit(format!("déclaré: {d}"));
        }
        let value = match &declared {
            Some(d) => format!("{d} (tty {tty_path})"),
            None => format!("tty {tty_path}"),
        };
        // terminal name part may be declared; tty est LU. Mixte: rapporté LU avec limite.
        let mut p2 = p;
        if declared.is_some() {
            p2 = p2.with_limit(
                "le type terminal vient de l'env (DÉCLARÉ), le tty vient de procfs (LU)",
            );
        }
        return Field::known(value, Level::Lu, p2);
    }

    if let Some(d) = declared {
        let p = Provenance::new(
            "env:TERM/TERM_PROGRAM/COLORTERM",
            "variables d'environnement terminal",
        )
        .with_limit("aucun tty réel observé sur stdin");
        return Field::known(d, Level::Declare, p);
    }

    Field::unknown(
        Provenance::new("env:TERM,/proc/self/fd/0", "détection terminal")
            .with_limit("ni variable TERM ni tty réel détecté"),
    )
}
