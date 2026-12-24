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

    let strat = probe::strat::collect(ctx, &kernel, &ctx_res.info);

    let mut conflicts = Vec::new();
    conflicts.extend(cpu_res.conflicts);
    conflicts.extend(ctx_res.conflicts);

    let mut limitations = strat.limitations.clone();
    limitations.push("collecte standard: aucun sous-processus lancé".into());
    limitations.push("aucun réseau, aucune télémétrie".into());
    // Agrégation des troncatures de lecture dans l'enveloppe (E-01).
    let mut truncations: Vec<String> = Vec::new();
    for limit in all_field_limits(
        &system,
        &kernel,
        &cpu_res.info,
        &memory,
        &disk,
        &uptime,
        &ctx_res.info,
    ) {
        if limit.contains("truncated=true") && !truncations.contains(&limit) {
            truncations.push(limit);
        }
    }
    for t in truncations {
        limitations.push(format!("troncature de lecture: {t}"));
    }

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
    let (rss_kib, rss_hwm_kib) = read_self_rss(ctx);
    let binary_bytes = binary_size();

    let sobriety = Sobriety {
        collect_time_us: elapsed.as_micros() as u64,
        render_time_us: None, // renseigné par le CLI autour du rendu
        subprocess_count: 0,
        rss_kib,
        rss_hwm_kib,
        binary_bytes,
        notes: vec![
            "collect_time_us: horloge monotone autour de collect() uniquement (hors rendu)".into(),
            "render_time_us: durée (horloge monotone) de la passe de rendu unique émise, mesurée par le CLI ; la valeur est substituée dans la sortie après mesure (hors rendu). None/INCONNU si non mesuré ou si l'insertion dépasserait le budget --ai".into(),
            "rss_kib: VmRSS instantané lu depuis /proc/self/status au moment de la collecte (pas un pic)".into(),
            "rss_hwm_kib: VmHWM (pic RSS) lu depuis /proc/self/status si disponible".into(),
            "subprocess_count=0: compteur structurel (aucun std::process::Command dans le chemin de collecte), non instrumenté par tracing runtime".into(),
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
        detections: strat.detections,
        conflicts,
        visibility_boundary: crate::model::VisibilityBoundary {
            label: "au-delà : non observable depuis ce processus".into(),
            reason: "MegaFetch n'observe que ce qui est lisible depuis le périmètre courant; aucune couche non observée n'est affirmée".into(),
        },
        sobriety,
    }
}

fn field_limits<T>(f: &crate::model::Field<T>, out: &mut Vec<String>) {
    out.extend(f.provenance.limits.iter().cloned());
}

/// Toutes les limites de provenance des champs du rapport (pour l'agrégation
/// des troncatures dans envelope.limitations, E-01).
fn all_field_limits(
    system: &crate::report::SystemInfo,
    kernel: &crate::report::KernelInfo,
    cpu: &crate::report::CpuInfo,
    memory: &crate::report::MemoryInfo,
    disk: &crate::report::DiskInfo,
    uptime: &crate::report::UptimeInfo,
    context: &crate::report::ContextInfo,
) -> Vec<String> {
    let mut v = Vec::new();
    field_limits(&system.os_name, &mut v);
    field_limits(&system.os_version, &mut v);
    field_limits(&system.os_id, &mut v);
    field_limits(&kernel.name, &mut v);
    field_limits(&kernel.release, &mut v);
    field_limits(&kernel.version, &mut v);
    field_limits(&kernel.architecture, &mut v);
    field_limits(&cpu.model, &mut v);
    field_limits(&cpu.affinity_allowed_count, &mut v);
    field_limits(&cpu.affinity, &mut v);
    field_limits(&memory.total_kib, &mut v);
    field_limits(&memory.available_kib, &mut v);
    field_limits(&memory.scope_limit_kib, &mut v);
    field_limits(&memory.scope_limit_source, &mut v);
    field_limits(&memory.soft_limit_kib, &mut v);
    field_limits(&memory.soft_limit_source, &mut v);
    field_limits(&disk.scope_path, &mut v);
    field_limits(&disk.total_bytes, &mut v);
    field_limits(&disk.free_bytes, &mut v);
    field_limits(&disk.source, &mut v);
    field_limits(&uptime.seconds, &mut v);
    field_limits(&context.user, &mut v);
    field_limits(&context.hostname, &mut v);
    field_limits(&context.shell, &mut v);
    field_limits(&context.terminal_type, &mut v);
    field_limits(&context.tty_path, &mut v);
    v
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

fn read_self_rss(ctx: &Context) -> (Option<u64>, Option<u64>) {
    let status = match probe::read_to_string(&ctx.roots.proc.join("self/status")) {
        Ok(s) => s,
        Err(_) => return (None, None),
    };
    let mut rss = None;
    let mut hwm = None;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if let Some(v) = parts.first() {
                rss = v.parse::<u64>().ok();
            }
        } else if let Some(rest) = line.strip_prefix("VmHWM:") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if let Some(v) = parts.first() {
                hwm = v.parse::<u64>().ok();
            }
        }
    }
    (rss, hwm)
}

fn binary_size() -> Option<u64> {
    let exe = std::env::current_exe().ok()?;
    let meta = std::fs::metadata(exe).ok()?;
    Some(meta.len())
}
