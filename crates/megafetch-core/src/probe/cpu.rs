// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Candidate, Conflict, Field, Level, Provenance};
use crate::probe::{read_to_string, Context};
use crate::report::CpuInfo;

pub struct CpuResult {
    pub info: CpuInfo,
    pub conflicts: Vec<Conflict>,
}

pub fn collect(ctx: &Context) -> CpuResult {
    let proc = &ctx.roots.proc;
    let cpuinfo_path = proc.join("cpuinfo");
    let status_path = proc.join("self/status");

    let cpuinfo = read_to_string(&cpuinfo_path);
    let status = read_to_string(&status_path);

    let model = cpuinfo
        .as_ref()
        .ok()
        .and_then(|s| parse_cpu_model(s))
        .map(|m| {
            Field::known(
                m,
                Level::Lu,
                Provenance::new(
                    cpuinfo_path.to_string_lossy(),
                    "lecture /proc/cpuinfo model name",
                ),
            )
        })
        .unwrap_or_else(|| {
            Field::unknown(
                Provenance::new(
                    cpuinfo_path.to_string_lossy(),
                    "lecture /proc/cpuinfo model name",
                )
                .with_limit(
                    cpuinfo
                        .as_ref()
                        .err()
                        .cloned()
                        .unwrap_or_else(|| "champ absent".into()),
                ),
            )
        });

    let cpuinfo_count = cpuinfo
        .as_ref()
        .ok()
        .and_then(|s| count_cpuinfo_processors(s));
    let affinity_list = status
        .as_ref()
        .ok()
        .and_then(|s| parse_status_field(s, "Cpus_allowed_list"));
    let affinity_count = affinity_list.as_ref().and_then(|s| count_cpuset(s));

    let (cores_visible, mut conflicts) = resolve_cores(
        cpuinfo_count,
        &cpuinfo_path.to_string_lossy(),
        affinity_count,
        affinity_list.as_deref(),
        &status_path.to_string_lossy(),
    );

    let affinity = match affinity_list {
        Some(v) => Field::known(
            v,
            Level::Lu,
            Provenance::new(
                status_path.to_string_lossy(),
                "lecture /proc/self/status Cpus_allowed_list",
            ),
        ),
        None => Field::unknown(
            Provenance::new(
                status_path.to_string_lossy(),
                "lecture /proc/self/status Cpus_allowed_list",
            )
            .with_limit(
                status
                    .as_ref()
                    .err()
                    .cloned()
                    .unwrap_or_else(|| "champ absent".into()),
            ),
        ),
    };

    // also report cpuinfo count as a limit/note when it differs? conflict handled.
    // no silent arbitration: if only one source exists, use it.
    let _ = affinity_count; // used above
    let _ = &mut conflicts;

    CpuResult {
        info: CpuInfo {
            model,
            cores_visible,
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
        if line.starts_with("processor") && line.contains(':') {
            count += 1;
            found = true;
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
            total += end - start + 1;
        } else {
            let _: u32 = part.parse().ok()?;
            total += 1;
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
    let mut conflicts = Vec::new();
    match (cpuinfo_count, affinity_count) {
        (Some(c), Some(a)) if c != a => {
            // Spec example: real conflict (sched_getaffinity vs /proc/cpuinfo).
            // We report both candidates; no silent arbitration. Field value = None + conflict.
            conflicts.push(Conflict {
                field: "cpu.cores_visible".into(),
                candidates: vec![
                    Candidate {
                        value: c.to_string(),
                        level: Level::Lu,
                        source: cpuinfo_source.to_string(),
                        method: "comptage des entrées processor dans /proc/cpuinfo".into(),
                        freshness: "collecte".into(),
                        limits: vec!["nombre de processeurs listés par cpuinfo".into()],
                    },
                    Candidate {
                        value: a.to_string(),
                        level: Level::Lu,
                        source: status_source.to_string(),
                        method: format!("comptage Cpus_allowed_list{} (affinité)", affinity_list.map(|s| format!("={s}")).unwrap_or_default()),
                        freshness: "collecte".into(),
                        limits: vec!["affinité du processus courant (peut être plus restreinte que le CPU physique)".into()],
                    },
                ],
                note: "comptage cpuinfo et affinité du processus divergent ; les deux valeurs sont rapportées sans arbitrage".into(),
            });
            let p = Provenance::new(status_source, "cpuinfo vs affinité")
                .with_limit("conflit: voir champs conflicts");
            (Field::unknown(p), conflicts)
        }
        (Some(c), Some(a)) => {
            // equal: pas de conflit, les deux sources concordent.
            let _ = a;
            (
                Field::known(
                    c,
                    Level::Lu,
                    Provenance::new(
                        status_source,
                        "Cpus_allowed_list (cohérent avec /proc/cpuinfo)",
                    ),
                ),
                conflicts,
            )
        }
        (None, Some(a)) => (
            Field::known(
                a,
                Level::Lu,
                Provenance::new(status_source, "comptage Cpus_allowed_list"),
            ),
            conflicts,
        ),
        (Some(c), None) => (
            Field::known(
                c,
                Level::Lu,
                Provenance::new(
                    cpuinfo_source,
                    "comptage des entrées processor dans /proc/cpuinfo",
                ),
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
}
