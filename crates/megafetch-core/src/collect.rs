// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Envelope, ProbeInfo, RedactionState, Sobriety};
use crate::probe::{self, Context};
use crate::report::Report;
use std::time::Instant;

/// Collecte standard : zéro sous-processus. Cette fonction ne lance aucun Command.
/// La preuve structurelle est l'absence de std::process::Command dans le chemin de collecte.
pub fn collect(ctx: &Context) -> Report {
    let start = Instant::now();

    let system = probe::os::collect_system(ctx);
    let kernel = probe::os::collect_kernel(ctx);
    let cpu_res = probe::cpu::collect(ctx);
    let memory = probe::memory::collect(ctx);
    let disk = probe::disk::collect(ctx);
    let uptime = probe::uptime::collect(ctx);
    let ctx_res = probe::envinfo::collect(ctx);

    let strat = probe::strat::collect(ctx, kernel.release.value.as_deref(), &ctx_res.info);

    let mut conflicts = Vec::new();
    conflicts.extend(cpu_res.conflicts);
    conflicts.extend(ctx_res.conflicts);

    let mut limitations = strat.limitations.clone();
    limitations.push("collecte standard: aucun sous-processus lancé".into());
    limitations.push("aucun réseau, aucune télémétrie".into());

    let envelope = Envelope {
        megafetch_version: crate::VERSION.to_string(),
        schema_version: crate::SCHEMA_VERSION,
        probes: probe_inventory(),
        measurement_conditions: vec![
            "collecte locale, lecture directe /proc,/sys,env,statvfs".into(),
            "aucun sous-processus en collecte standard".into(),
            "root non requis".into(),
        ],
        limitations,
        redaction: RedactionState::inactive(),
    };

    let elapsed = start.elapsed();
    let rss_kib = read_self_rss_kib(ctx);
    let binary_bytes = binary_size();

    let sobriety = Sobriety {
        exec_time_us: elapsed.as_micros() as u64,
        subprocess_count: 0,
        rss_kib,
        binary_bytes,
        notes: vec![
            "temps mesuré autour de collect() (horloge monotone)".into(),
            "subprocess_count=0 prouvé par absence de std::process::Command dans le chemin de collecte".into(),
        ],
    };

    Report {
        envelope,
        system,
        kernel,
        cpu: cpu_res.info,
        memory,
        disk,
        uptime,
        context: ctx_res.info,
        graph: strat.graph,
        conflicts,
        visibility_boundary: crate::model::VisibilityBoundary {
            label: "au-delà : non observable depuis ce processus".into(),
            reason: "MegaFetch n'observe que ce qui est lisible depuis le périmètre courant; aucune couche non observée n'est affirmée".into(),
        },
        sobriety,
    }
}

fn probe_inventory() -> Vec<ProbeInfo> {
    vec![
        ProbeInfo {
            name: "os-release".into(),
            version: "1".into(),
        },
        ProbeInfo {
            name: "procfs-kernel".into(),
            version: "1".into(),
        },
        ProbeInfo {
            name: "procfs-cpu".into(),
            version: "1".into(),
        },
        ProbeInfo {
            name: "procfs-meminfo".into(),
            version: "1".into(),
        },
        ProbeInfo {
            name: "cgroup-memory-limit".into(),
            version: "1".into(),
        },
        ProbeInfo {
            name: "statvfs-disk".into(),
            version: "1".into(),
        },
        ProbeInfo {
            name: "procfs-uptime".into(),
            version: "1".into(),
        },
        ProbeInfo {
            name: "env-context".into(),
            version: "1".into(),
        },
        ProbeInfo {
            name: "strat-detect".into(),
            version: "1".into(),
        },
    ]
}

fn read_self_rss_kib(ctx: &Context) -> Option<u64> {
    let status = probe::read_to_string(&ctx.roots.proc.join("self/status")).ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if let Some(v) = parts.first() {
                return v.parse::<u64>().ok();
            }
        }
    }
    None
}

fn binary_size() -> Option<u64> {
    let exe = std::env::current_exe().ok()?;
    let meta = std::fs::metadata(exe).ok()?;
    Some(meta.len())
}
