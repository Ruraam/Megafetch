// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Conflict, Field, Level, ProbeState, Provenance};
use crate::probe::{read_to_string_meta, truncation_limit, Context, ProbeLog, PROBE_PROCFS_CPU};
use crate::report::CpuInfo;

pub struct CpuResult {
    pub info: CpuInfo,
    pub conflicts: Vec<Conflict>,
}

pub fn collect(ctx: &Context, probes: &mut ProbeLog) -> CpuResult {
    let proc = &ctx.roots.proc;
    let cpuinfo_path = proc.join("cpuinfo");
    let status_path = proc.join("self/status");

    let cpuinfo = read_to_string_meta(&cpuinfo_path);
    let status = read_to_string_meta(&status_path);
    let cpuinfo_truncated = cpuinfo.as_ref().map(|r| r.truncated).unwrap_or(false);
    let status_truncated = status.as_ref().map(|r| r.truncated).unwrap_or(false);

    let model = cpuinfo
        .as_ref()
        .ok()
        .and_then(|s| parse_cpu_model(&s.text))
        .map(|m| {
            let mut p = Provenance::new(
                cpuinfo_path.to_string_lossy(),
                "lecture /proc/cpuinfo model name",
            );
            if cpuinfo_truncated {
                p = p.with_limit(truncation_limit());
            }
            Field::known(m, Level::Lu, p)
        })
        .unwrap_or_else(|| {
            let mut p = Provenance::new(
                cpuinfo_path.to_string_lossy(),
                "lecture /proc/cpuinfo model name",
            )
            .with_limit(
                cpuinfo
                    .as_ref()
                    .err()
                    .cloned()
                    .unwrap_or_else(|| "champ absent".into()),
            );
            // E-01: un INCONNU après troncature n'est jamais indistinguable d'un absent.
            if cpuinfo_truncated {
                p = p.with_limit(truncation_limit());
            }
            Field::unknown(p)
        });

    let cpuinfo_count = cpuinfo
        .as_ref()
        .ok()
        .and_then(|s| count_cpuinfo_processors(&s.text));
    let affinity_list = status
        .as_ref()
        .ok()
        .and_then(|s| parse_status_field(&s.text, "Cpus_allowed_list"));
    let affinity_count = affinity_list.as_ref().and_then(|s| count_cpuset(s));
    // Lecture réussie != source exploitable : une source ne compte que si elle
    // fournit effectivement une information CPU (modèle/compteur ou affinité).
    let cpuinfo_exploitable = cpuinfo.as_ref().ok().is_some_and(|rt| {
        parse_cpu_model(&rt.text).is_some() || count_cpuinfo_processors(&rt.text).is_some()
    });
    let status_exploitable = affinity_count.is_some();

    let (mut affinity_allowed_count, mut conflicts) = resolve_cores(
        cpuinfo_count,
        &cpuinfo_path.to_string_lossy(),
        affinity_count,
        affinity_list.as_deref(),
        &status_path.to_string_lossy(),
    );
    // E-01 : toute valeur issue d'une lecture tronquée porte la limite.
    if status_truncated {
        affinity_allowed_count.provenance = affinity_allowed_count
            .provenance
            .clone()
            .with_limit(truncation_limit());
    }
    if cpuinfo_truncated {
        affinity_allowed_count.provenance = affinity_allowed_count
            .provenance
            .clone()
            .with_limit(format!("cpuinfo tronqué: {}", truncation_limit()));
    }

    let affinity = match affinity_list {
        Some(v) => {
            let mut p = Provenance::new(
                status_path.to_string_lossy(),
                "lecture /proc/self/status Cpus_allowed_list",
            );
            if status_truncated {
                p = p.with_limit(truncation_limit());
            }
            Field::known(v, Level::Lu, p)
        }
        None => {
            let mut p = Provenance::new(
                status_path.to_string_lossy(),
                "lecture /proc/self/status Cpus_allowed_list",
            )
            .with_limit(
                status
                    .as_ref()
                    .err()
                    .cloned()
                    .unwrap_or_else(|| "champ absent".into()),
            );
            if status_truncated {
                p = p.with_limit(truncation_limit());
            }
            Field::unknown(p)
        }
    };

    // also report cpuinfo count as a limit/note when it differs? conflict handled.
    // no silent arbitration: if only one source exists, use it.
    let _ = affinity_count; // used above
    let _ = &mut conflicts;

    // Inventaire : la sonde procfs-cpu a réellement tenté /proc/cpuinfo et
    // /proc/self/status ; elle n'est « utilisée » que si au moins une source
    // a fourni une information exploitable, sinon elle est « illisible ».
    let mut cpu_detail_parts = Vec::new();
    match &cpuinfo {
        Ok(rt) => {
            let suffix = if rt.truncated { " (tronqué)" } else { "" };
            if cpuinfo_exploitable {
                cpu_detail_parts.push(format!(
                    "{} lu{suffix} (information exploitable)",
                    cpuinfo_path.display()
                ));
            } else {
                cpu_detail_parts.push(format!(
                    "{} lu{suffix} mais sans information exploitable",
                    cpuinfo_path.display()
                ));
            }
        }
        Err(e) => cpu_detail_parts.push(format!("{} illisible: {e}", cpuinfo_path.display())),
    }
    match &status {
        Ok(rt) => {
            let suffix = if rt.truncated { " (tronqué)" } else { "" };
            if status_exploitable {
                cpu_detail_parts.push(format!(
                    "{} lu{suffix} (information exploitable)",
                    status_path.display()
                ));
            } else {
                cpu_detail_parts.push(format!(
                    "{} lu{suffix} mais sans information exploitable",
                    status_path.display()
                ));
            }
        }
        Err(e) => cpu_detail_parts.push(format!("{} illisible: {e}", status_path.display())),
    }
    let cpu_probe_state = if cpuinfo_exploitable || status_exploitable {
        ProbeState::Used
    } else {
        ProbeState::Unreadable
    };
    probes.record(
        PROBE_PROCFS_CPU,
        cpu_probe_state,
        cpu_detail_parts.join("; "),
    );

    CpuResult {
        info: CpuInfo {
            model,
            affinity_allowed_count,
            affinity,
        },
        conflicts,
    }
}

fn parse_cpu_model(content: &str) -> Option<String> {
    // x86: "model name\t: ..."
    for key in ["model name", "Hardware", "Processor", "uarch"] {
        for line in content.lines() {
            if let Some(rest) = line.strip_prefix(key) {
                let rest = rest.trim_start_matches([':', ' ', '\t']);
                let rest = rest.trim();
                if !rest.is_empty() {
                    return Some(rest.to_string());
                }
            }
        }
    }
    // ARM: sometimes "Model" in cpuinfo? fallback first non-empty "model name" like
    // Also look for "CPU implementer" not useful. Try "model name" case-insensitively already done.
    None
}

fn count_cpuinfo_processors(content: &str) -> Option<u32> {
    let mut count: u32 = 0;
    let mut found = false;
    for line in content.lines() {
        if let Some((k, _)) = line.split_once(':') {
            if k.trim() == "processor" {
                count += 1;
                found = true;
            }
        }
    }
    if found {
        Some(count)
    } else {
        None
    }
}

fn parse_status_field(content: &str, key: &str) -> Option<String> {
    let prefix = format!("{}:", key);
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix(&prefix) {
            let v = rest.trim().to_string();
            if !v.is_empty() {
                return Some(v);
            }
        }
    }
    None
}

/// Indice CPU décimal non signé (refuse `+`, `-`, espaces internes et vide).
fn parse_cpu_index(raw: &str) -> Option<u32> {
    let s = raw.trim();
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<u32>().ok()
}

fn count_cpuset(list: &str) -> Option<u32> {
    // format like "0-7", "0,2,4", "0-3,8-11"
    let s = list.trim();
    if s.is_empty() {
        return None;
    }
    let mut ranges: Vec<(u32, u32)> = Vec::new();
    for part in s.split(',') {
        let part = part.trim();
        if part.is_empty() {
            // Séparateurs seuls / virgule vide : entrée invalide, jamais 0.
            return None;
        }
        if let Some((a, b)) = part.split_once('-') {
            let start = parse_cpu_index(a)?;
            let end = parse_cpu_index(b)?;
            if end < start {
                return None;
            }
            ranges.push((start, end));
        } else {
            let cpu = parse_cpu_index(part)?;
            ranges.push((cpu, cpu));
        }
    }
    if ranges.is_empty() {
        return None;
    }
    ranges.sort_unstable();
    let mut total: u64 = 0;
    let (mut cur_start, mut cur_end) = ranges[0];
    for &(start, end) in &ranges[1..] {
        if start <= cur_end.saturating_add(1) {
            if end > cur_end {
                cur_end = end;
            }
        } else {
            total += u64::from(cur_end - cur_start) + 1;
            cur_start = start;
            cur_end = end;
        }
    }
    total += u64::from(cur_end - cur_start) + 1;
    u32::try_from(total).ok()
}

fn resolve_cores(
    cpuinfo_count: Option<u32>,
    cpuinfo_source: &str,
    affinity_count: Option<u32>,
    affinity_list: Option<&str>,
    status_source: &str,
) -> (Field<u32>, Vec<Conflict>) {
    let conflicts = Vec::new();
    match (cpuinfo_count, affinity_count) {
        (Some(c), Some(a)) => {
            // Différence de périmètre, PAS un conflit: cpuinfo expose les CPU du système visibles,
            // l'affinité restreint ce que le processus courant peut utiliser.
            let mut p = Provenance::new(
                status_source,
                "comptage Cpus_allowed_list (affinité du processus courant)",
            );
            p = p.with_limit(format!(
                "périmètre processus: {} CPU autorisé(s) par affinité (Cpus_allowed_list={}); \
                 /proc/cpuinfo expose {} entrée(s) processeur (périmètre système visible) — différence de périmètre, pas un conflit",
                a,
                affinity_list.unwrap_or("?"),
                c
            ));
            (Field::known(a, Level::Lu, p), conflicts)
        }
        (None, Some(a)) => {
            let mut p = Provenance::new(status_source, "comptage Cpus_allowed_list");
            if let Some(list) = affinity_list {
                p = p.with_limit(format!("Cpus_allowed_list={list}"));
            }
            (Field::known(a, Level::Lu, p), conflicts)
        }
        (Some(c), None) => (
            Field::unknown(
                Provenance::new(
                    status_source,
                    "comptage Cpus_allowed_list (affinité du processus courant)",
                )
                .with_limit(format!(
                    "affinité non lisible ou invalide; compte cpuinfo={c} non publié sous affinity_allowed_count (périmètre système visible différent de l'affinité du processus)"
                )),
            ),
            conflicts,
        ),
        (None, None) => (
            Field::unknown(
                Provenance::new(cpuinfo_source, "cpuinfo/affinité")
                    .with_limit("aucune source lisible"),
            ),
            conflicts,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn count_cpuset_ranges() {
        assert_eq!(count_cpuset("0-7"), Some(8));
        assert_eq!(count_cpuset("0,2,4"), Some(3));
        assert_eq!(count_cpuset("0-3,8-11"), Some(8));
        assert_eq!(count_cpuset("2"), Some(1));
        // M-05 : chevauchements dédupliqués, séparateurs seuls rejetés.
        assert_eq!(count_cpuset("0-3,2-5"), Some(6));
        assert_eq!(count_cpuset("2,2,1-3"), Some(3));
        assert_eq!(count_cpuset("0-3,4-5"), Some(6));
        assert_eq!(count_cpuset(" , "), None);
        assert_eq!(count_cpuset(","), None);
        assert_eq!(count_cpuset("0-3,"), None);
        assert_eq!(count_cpuset("0-3,,5"), None);
        assert_eq!(count_cpuset(""), None);
        assert_eq!(count_cpuset("+1"), None);
        assert_eq!(count_cpuset("0-3,-1"), None);
    }
    #[test]
    fn parse_model() {
        let s = "processor\t: 0\nmodel name\t: Intel(R) Core(TM) i7-860\n";
        assert_eq!(
            parse_cpu_model(s).as_deref(),
            Some("Intel(R) Core(TM) i7-860")
        );
    }

    #[test]
    fn cpuinfo_vs_affinity_is_perimeter_difference_not_conflict() {
        // /proc/cpuinfo expose 10 CPU, affinité autorise seulement CPU 9 (1 cœur).
        // C'est une différence de périmètre, PAS un conflit.
        let (field, conflicts) = resolve_cores(
            Some(10),
            "/proc/cpuinfo",
            Some(1),
            Some("9"),
            "/proc/self/status",
        );
        assert!(
            conflicts.is_empty(),
            "ne doit pas produire de conflit: {:?}",
            conflicts
        );
        assert_eq!(field.value, Some(1));
        assert_eq!(field.level, Level::Lu);
        let limits = field.provenance.limits.join(" ");
        assert!(
            limits.contains("périmètre"),
            "la limite doit expliquer le périmètre: {limits}"
        );
        assert!(limits.contains("10"), "doit mentionner cpuinfo: {limits}");
        assert!(limits.contains("1"), "doit mentionner affinité: {limits}");
    }

    #[test]
    fn cpuinfo_count_is_not_published_as_affinity_when_affinity_missing() {
        let (field, conflicts) =
            resolve_cores(Some(4), "/proc/cpuinfo", None, None, "/proc/self/status");
        assert!(conflicts.is_empty());
        assert_eq!(field.value, None);
        assert_eq!(field.state, crate::model::FieldState::Unknown);
        assert_eq!(field.level, Level::Inconnu);
        let limits = field.provenance.limits.join(" ");
        assert!(limits.contains("cpuinfo=4"), "{limits}");
        assert!(limits.contains("non publié"), "{limits}");
    }
}
