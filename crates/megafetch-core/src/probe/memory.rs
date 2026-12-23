// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Field, Level, Provenance};
use crate::probe::{
    read_to_string, read_to_string_meta, read_to_string_trim, truncation_limit, Context,
};
use crate::report::MemoryInfo;

pub fn collect(ctx: &Context) -> MemoryInfo {
    let proc = &ctx.roots.proc;
    let meminfo_path = proc.join("meminfo");
    let meminfo_r = read_to_string_meta(&meminfo_path);
    let meminfo_truncated = meminfo_r.as_ref().map(|r| r.truncated).unwrap_or(false);
    let meminfo = meminfo_r.map(|r| r.text);

    let (total, available, memfree_fallback) = match &meminfo {
        Ok(s) => {
            let t = parse_meminfo_kib(s, "MemTotal");
            if let Some(v) = parse_meminfo_kib(s, "MemAvailable") {
                (t, Some(v), false)
            } else {
                (t, parse_meminfo_kib(s, "MemFree"), true)
            }
        }
        Err(_) => (None, None, false),
    };

    let total_field = match total {
        Some(v) => Field::known(
            v,
            Level::Lu,
            Provenance::new(
                meminfo_path.to_string_lossy(),
                "lecture /proc/meminfo MemTotal",
            ),
        ),
        None => Field::unknown(
            Provenance::new(
                meminfo_path.to_string_lossy(),
                "lecture /proc/meminfo MemTotal",
            )
            .with_limit(
                meminfo
                    .as_ref()
                    .err()
                    .cloned()
                    .unwrap_or_else(|| "champ absent".into()),
            ),
        ),
    };
    let available_field = match available {
        Some(v) => {
            let mut p = Provenance::new(
                meminfo_path.to_string_lossy(),
                if memfree_fallback {
                    "lecture /proc/meminfo MemFree (repli: MemAvailable absent)"
                } else {
                    "lecture /proc/meminfo MemAvailable"
                },
            );
            if memfree_fallback {
                p = p.with_limit(
                    "MemAvailable absent, repli sur MemFree (moins précis)".to_string(),
                );
            }
            if meminfo_truncated {
                p = p.with_limit(truncation_limit());
            }
            Field::known(v, Level::Lu, p)
        }
        None => Field::unknown(
            Provenance::new(
                meminfo_path.to_string_lossy(),
                "lecture /proc/meminfo MemAvailable/MemFree",
            )
            .with_limit(
                meminfo
                    .as_ref()
                    .err()
                    .cloned()
                    .unwrap_or_else(|| "champ absent".into()),
            ),
        ),
    };

    let (limit, limit_source) = detect_scope_limit(ctx);

    MemoryInfo {
        total_kib: total_field,
        available_kib: available_field,
        scope_limit_kib: limit,
        scope_limit_source: limit_source,
    }
}

fn parse_meminfo_kib(content: &str, key: &str) -> Option<u64> {
    let prefix = format!("{}:", key);
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix(&prefix) {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if parts.is_empty() {
                return None;
            }
            let val: u64 = parts[0].parse().ok()?;
            // usually kB
            return Some(val);
        }
    }
    None
}

fn detect_scope_limit(ctx: &Context) -> (Field<u64>, Field<String>) {
    // Try cgroup v2 then v1. Only report when a real limit is present.
    let cgroup_path = ctx.roots.proc.join("self/cgroup");
    let cgroup = match read_to_string(&cgroup_path) {
        Ok(s) => s,
        Err(e) => {
            let p = Provenance::new(cgroup_path.to_string_lossy(), "lecture /proc/self/cgroup")
                .with_limit(format!("illisible: {e}"));
            return (Field::unknown(p.clone()), Field::unknown(p));
        }
    };

    // cgroup v2: "0::/..."
    for line in cgroup.lines() {
        if let Some(rest) = line.strip_prefix("0::") {
            let rel = rest.trim().trim_start_matches('/');
            let p = ctx.roots.sys.join("fs/cgroup").join(rel).join("memory.max");
            if let Ok(v) = read_to_string_trim(&p) {
                if v != "max" {
                    if let Ok(bytes) = v.parse::<u64>() {
                        let kib = bytes / 1024;
                        let src = p.to_string_lossy().into_owned();
                        return (
                            Field::known(
                                kib,
                                Level::Lu,
                                Provenance::new(&src, "lecture cgroup v2 memory.max"),
                            ),
                            Field::known(
                                "cgroup_v2:memory.max".into(),
                                Level::Lu,
                                Provenance::new(&src, "lecture cgroup v2 memory.max"),
                            ),
                        );
                    }
                }
            }
            // also try memory.high as informational? no, not a hard limit; skip.
        }
    }

    // cgroup v1: lines like "N:memory:/path"
    for line in cgroup.lines() {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() >= 3 {
            let controllers = parts[1];
            if controllers.split(',').any(|c| c == "memory") {
                let rel = parts[2].trim().trim_start_matches('/');
                let p = ctx
                    .roots
                    .sys
                    .join("fs/cgroup/memory")
                    .join(rel)
                    .join("memory.limit_in_bytes");
                if let Ok(v) = read_to_string_trim(&p) {
                    if let Ok(bytes) = v.parse::<u64>() {
                        // heuristic: very large values (near max u64 / page aligned huge) mean no limit
                        if bytes < (1u64 << 60) {
                            let kib = bytes / 1024;
                            let src = p.to_string_lossy().into_owned();
                            return (
                                Field::known(
                                    kib,
                                    Level::Lu,
                                    Provenance::new(
                                        &src,
                                        "lecture cgroup v1 memory.limit_in_bytes",
                                    ),
                                ),
                                Field::known(
                                    "cgroup_v1:memory.limit_in_bytes".into(),
                                    Level::Lu,
                                    Provenance::new(
                                        &src,
                                        "lecture cgroup v1 memory.limit_in_bytes",
                                    ),
                                ),
                            );
                        }
                    }
                }
            }
        }
    }

    let p = Provenance::new(
        cgroup_path.to_string_lossy(),
        "recherche limite mémoire cgroup",
    )
    .with_limit("aucune limite de périmètre détectée (cgroup v1/v2)");
    (Field::unknown(p.clone()), Field::unknown(p))
}
