// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Candidate, Conflict, Field, FieldState, Level, ProbeState, Provenance};
use crate::probe::{
    read_link, read_to_string_trim_meta, truncation_limit, CallOutcome, Context, ProbeLog,
    PROBE_ENV_CONTEXT, PROBE_UNAME_HOSTNAME,
};
use crate::report::ContextInfo;

pub struct ContextResult {
    pub info: ContextInfo,
    pub conflicts: Vec<Conflict>,
}

pub fn collect(ctx: &Context, probes: &mut ProbeLog) -> ContextResult {
    let mut conflicts = Vec::new();

    let (hostname, uname_hostname) = collect_hostname(ctx, &mut conflicts);
    let user = collect_user(ctx);
    let shell = collect_shell(ctx);
    let (terminal_type, tty_path) = collect_terminal(ctx, &mut conflicts);

    let info = ContextInfo {
        user,
        hostname,
        shell,
        terminal_type,
        tty_path,
    };

    // Inventaire : env-context n'est « utilisée » que si au moins une source
    // env/proc a fourni une observation ; un repli uname(2) est enregistré
    // séparément sous uname-hostname (utilisée/désactivée/illisible).
    let fields = [
        ("user", &info.user),
        ("hostname", &info.hostname),
        ("shell", &info.shell),
        ("terminal_type", &info.terminal_type),
        ("tty_path", &info.tty_path),
    ];
    let mut observed_sources = Vec::new();
    for (name, field) in fields {
        if field.state != FieldState::Unknown
            && !field.provenance.source.starts_with("syscall:uname")
        {
            observed_sources.push(format!("{name}={}", field.provenance.source));
        }
    }
    let env_state = if observed_sources.is_empty() {
        ProbeState::Unreadable
    } else {
        ProbeState::Used
    };
    let env_detail = if observed_sources.is_empty() {
        "aucune source env/proc exploitable (user/hostname/shell/terminal_type/tty_path inconnus)"
            .to_string()
    } else {
        format!("sources observées: {}", observed_sources.join(", "))
    };
    probes.record(PROBE_ENV_CONTEXT, env_state, env_detail);

    if let Some(outcome) = uname_hostname {
        let (state, detail) = match outcome {
            CallOutcome::Value(_) => (
                ProbeState::Used,
                "repli syscall:uname(2) nodename utilisé après hostname procfs/env absent"
                    .to_string(),
            ),
            CallOutcome::Disabled => (
                ProbeState::Disabled,
                "repli syscall:uname(2) désactivé par garde ABI (Linux 64-bit aarch64/x86_64 requis; bionic/Termux non prouvé)"
                    .to_string(),
            ),
            CallOutcome::Failed => (
                ProbeState::Unreadable,
                "repli syscall:uname(2) tenté mais en échec".to_string(),
            ),
        };
        probes.record(PROBE_UNAME_HOSTNAME, state, detail);
    }

    ContextResult { info, conflicts }
}

fn collect_hostname(
    ctx: &Context,
    conflicts: &mut Vec<Conflict>,
) -> (Field<String>, Option<CallOutcome<String>>) {
    let proc_path = ctx.roots.proc.join("sys/kernel/hostname");
    let proc_read = read_to_string_trim_meta(&proc_path);
    let proc_truncated = proc_read.as_ref().map(|r| r.truncated).unwrap_or(false);
    let proc_val = proc_read.ok().map(|r| r.text).filter(|s| !s.is_empty());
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
                        limits: {
                            let mut l =
                                vec!["hostname noyau visible dans ce périmètre".to_string()];
                            if proc_truncated {
                                l.push(truncation_limit());
                            }
                            l
                        },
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
            // État conflit explicite : deux valeurs connues, aucune n'est choisie.
            // Niveau = minimum des candidats (la fiabilité du champ est bornée par la plus faible).
            let mut prov =
                Provenance::new(proc_path.to_string_lossy(), "hostname: conflit proc vs env")
                    .with_limit("conflit explicite: voir objet conflicts (aucun arbitrage)");
            if proc_truncated {
                prov = prov.with_limit(truncation_limit());
            }
            (Field::conflict(Level::Lu.min(Level::Declare), prov), None)
        }
        (Some(p), _) => {
            let mut prov = Provenance::new(
                proc_path.to_string_lossy(),
                "lecture /proc/sys/kernel/hostname",
            );
            if proc_truncated {
                prov = prov.with_limit(truncation_limit());
            }
            (Field::known(p, Level::Lu, prov), None)
        }
        (None, Some(e)) => {
            let mut prov = Provenance::new("env:HOSTNAME", "variable d'environnement HOSTNAME")
                .with_limit("hostname noyau illisible; valeur déclarée uniquement");
            if proc_truncated {
                prov = prov.with_limit(format!(
                    "lecture procfs tronquée ({}): le hostname noyau peut être masqué",
                    truncation_limit()
                ));
            }
            (Field::known(e, Level::Declare, prov), None)
        }
        (None, None) => {
            // Repli syscall uname(2) nodename / gethostname sans sous-processus.
            let fallback = crate::probe::os::uname_hostname_fallback(ctx.caps.ffi_uname);
            if let CallOutcome::Value(ref name) = fallback {
                let mut prov = Provenance::new(
                    "syscall:uname",
                    "appel système uname(2) nodename (repli procfs/env absent)",
                )
                .with_limit("hostname noyau lu via uname(2) car /proc/sys/kernel/hostname et $HOSTNAME indisponibles");
                if proc_truncated {
                    prov = prov.with_limit(format!(
                        "lecture procfs tronquée sans valeur ({}): le hostname noyau peut être masqué",
                        truncation_limit()
                    ));
                }
                return (Field::known(name.clone(), Level::Lu, prov), Some(fallback));
            }
            (
                Field::unknown(
                    Provenance::new(proc_path.to_string_lossy(), "lecture hostname").with_limit(
                        "ni /proc/sys/kernel/hostname ni $HOSTNAME disponibles; repli uname(2) indisponible",
                    ),
                ),
                Some(fallback),
            )
        }
    }
}

fn collect_user(ctx: &Context) -> Field<String> {
    // Nom déclaré par l'env (DÉCLARÉ) ; euid lu séparément comme limite.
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
    // $SHELL est le shell de connexion configuré (déclaré) ; comm du parent = processus réel.
    if let Some(shell) = ctx.env.get("SHELL").filter(|s| !s.is_empty()) {
        let mut p = Provenance::new("env:SHELL", "variable d'environnement SHELL");
        if let Some(ppid) = ctx.ppid {
            let comm_path = ctx.roots.proc.join(ppid.to_string()).join("comm");
            if let Ok(rt) = read_to_string_trim_meta(&comm_path) {
                if !rt.text.is_empty() {
                    p = p.with_limit(format!("processus parent (ppid={ppid}) comm={}", rt.text));
                }
                if rt.truncated {
                    p = p.with_limit(truncation_limit());
                }
            }
        }
        p = p.with_limit("shell déclaré, pas forcément le processus shell courant");
        return Field::known(shell.to_string(), Level::Declare, p);
    }
    // Repli : comm du processus parent.
    if let Some(ppid) = ctx.ppid {
        let comm_path = ctx.roots.proc.join(ppid.to_string()).join("comm");
        if let Ok(rt) = read_to_string_trim_meta(&comm_path) {
            if !rt.text.is_empty() {
                let mut prov =
                    Provenance::new(comm_path.to_string_lossy(), "lecture /proc/<ppid>/comm")
                        .with_limit("nom du processus parent, pas une déclaration $SHELL");
                if rt.truncated {
                    prov = prov.with_limit(truncation_limit());
                }
                return Field::known(rt.text, Level::Lu, prov);
            }
        }
    }
    Field::unknown(
        Provenance::new("env:SHELL,/proc/<ppid>/comm", "détection shell")
            .with_limit("aucune source disponible"),
    )
}

/// Terminal : `terminal_type` (DÉCLARÉ: TERM/TERM_PROGRAM/COLORTERM) et
/// `tty_path` (LU: liens fd 0/1/2) sont deux champs distincts, jamais un pseudo-conflit.
fn collect_terminal(
    ctx: &Context,
    conflicts: &mut Vec<Conflict>,
) -> (Field<String>, Field<String>) {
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

    // TTY réel via /proc/self/fd/0,1,2 : on collecte toutes les valeurs distinctes.
    let mut tty_obs: Vec<(String, String)> = Vec::new(); // (fd path, tty)
    for fd in ["0", "1", "2"] {
        let p = ctx.roots.proc.join(format!("self/fd/{fd}"));
        if let Ok(link) = read_link(&p) {
            if (link.starts_with("/dev/pts/") || link.starts_with("/dev/tty"))
                && !tty_obs.iter().any(|(_, t)| t == &link)
            {
                tty_obs.push((p.to_string_lossy().into_owned(), link));
            }
        }
    }

    // terminal_type : DÉCLARÉ, jamais LU.
    let mut declared_parts: Vec<String> = Vec::new();
    if let Some(ref t) = term_program {
        declared_parts.push(format!("TERM_PROGRAM={t}"));
    }
    if let Some(ref t) = term_env {
        declared_parts.push(format!("TERM={t}"));
    }
    if let Some(ref c) = colorterm {
        declared_parts.push(format!("COLORTERM={c}"));
    }
    let terminal_type = if declared_parts.is_empty() {
        Field::unknown(
            Provenance::new(
                "env:TERM/TERM_PROGRAM/COLORTERM",
                "variables d'environnement terminal",
            )
            .with_limit("aucune variable terminal déclarée"),
        )
    } else {
        Field::known(
            declared_parts.join(" "),
            Level::Declare,
            Provenance::new(
                "env:TERM/TERM_PROGRAM/COLORTERM",
                "variables d'environnement terminal (déclarées, non vérifiées)",
            ),
        )
    };

    // tty_path : LU depuis procfs. Conflit explicite si fd 0/1/2 pointent vers des ttys différents.
    let tty_path = if tty_obs.len() > 1 {
        conflicts.push(Conflict {
            field: "context.tty_path".into(),
            candidates: tty_obs
                .iter()
                .map(|(src, tty)| Candidate {
                    value: tty.clone(),
                    level: Level::Lu,
                    source: src.clone(),
                    method: "lecture du lien /proc/self/fd/N".into(),
                    freshness: "collecte".into(),
                    limits: vec!["descripteur N pointe vers ce tty".into()],
                })
                .collect(),
            note: "descripteurs 0/1/2 pointent vers des ttys différents ; valeurs rapportées sans arbitrage".into(),
        });
        Field::conflict(
            Level::Lu,
            Provenance::new(
                tty_obs
                    .iter()
                    .map(|(s, _)| s.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
                "lecture /proc/self/fd/{0,1,2}: ttys divergents",
            )
            .with_limit("conflit explicite: voir objet conflicts (aucun arbitrage)"),
        )
    } else if let Some((src, tty)) = tty_obs.first() {
        Field::known(
            tty.clone(),
            Level::Lu,
            Provenance::new(src.clone(), "lecture du lien /proc/self/fd/N (tty réel)"),
        )
    } else {
        Field::unknown(
            Provenance::new("proc/self/fd/{0,1,2}", "lecture des liens de descripteurs")
                .with_limit("aucun tty réel détecté sur fd 0/1/2"),
        )
    };

    (terminal_type, tty_path)
}
