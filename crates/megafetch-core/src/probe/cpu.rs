// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Conflict, Field, Level, Provenance};
use crate::probe::{read_to_string_meta, truncation_limit, Context};
use crate::report::CpuInfo;

pub struct CpuResult {
    pub info: CpuInfo,
    pub conflicts: Vec<Conflict>,
}

pub fn collect(ctx: &Context) -> CpuResult {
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

fn count_cpuset(list: &str) -> Option<u32> {
    // format like "0-7", "0,2,4", "0-3,8-11"
    let mut total: u32 = 0;
    let s = list.trim();
    if s.is_empty() {
        return None;
    }
    for part in s.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if let Some((a, b)) = part.split_once('-') {
            let start: u32 = a.trim().parse().ok()?;
            let end: u32 = b.trim().parse().ok()?;
            if end < start {
                return None;
            }
            let span = end.checked_sub(start)?.checked_add(1)?;
            total = total.checked_add(span)?;
        } else {
            let _: u32 = part.parse().ok()?;
            total = total.checked_add(1)?;
        }
    }
    Some(total)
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
            Field::known(
                c,
                Level::Lu,
                Provenance::new(
                    cpuinfo_source,
                    "comptage des entrées processor dans /proc/cpuinfo",
                )
                .with_limit("affinité non lisible; comptage cpuinfo uniquement"),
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
}
