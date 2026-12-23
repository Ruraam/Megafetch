// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Field, Level, Provenance};
use crate::probe::{
    read_to_string, read_to_string_meta, read_to_string_trim, truncation_limit, Context,
};
use crate::report::MemoryInfo;
use std::path::{Path, PathBuf};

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
        Some(v) => {
            let mut p = Provenance::new(
                meminfo_path.to_string_lossy(),
                "lecture /proc/meminfo MemTotal",
            );
            if meminfo_truncated {
                p = p.with_limit(truncation_limit());
            }
            Field::known(v, Level::Lu, p)
        }
        None => {
            let mut p = Provenance::new(
                meminfo_path.to_string_lossy(),
                "lecture /proc/meminfo MemTotal",
            )
            .with_limit(
                meminfo
                    .as_ref()
                    .err()
                    .cloned()
                    .unwrap_or_else(|| "champ absent".into()),
            );
            if meminfo_truncated {
                p = p.with_limit(truncation_limit());
            }
            Field::unknown(p)
        }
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
                p = p.with_limit("MemAvailable absent, repli sur MemFree (moins précis)");
            }
            if meminfo_truncated {
                p = p.with_limit(truncation_limit());
            }
            Field::known(v, Level::Lu, p)
        }
        None => {
            let mut p = Provenance::new(
                meminfo_path.to_string_lossy(),
                "lecture /proc/meminfo MemAvailable/MemFree",
            )
            .with_limit(
                meminfo
                    .as_ref()
                    .err()
                    .cloned()
                    .unwrap_or_else(|| "champ absent".into()),
            );
            if meminfo_truncated {
                p = p.with_limit(truncation_limit());
            }
            Field::unknown(p)
        }
    };

    let cg = detect_scope_limit(ctx);

    MemoryInfo {
        total_kib: total_field,
        available_kib: available_field,
        scope_limit_kib: cg.hard,
        scope_limit_source: cg.hard_source,
        soft_limit_kib: cg.soft,
        soft_limit_source: cg.soft_source,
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

struct CgroupFields {
    hard: Field<u64>,
    hard_source: Field<String>,
    soft: Field<u64>,
    soft_source: Field<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MountEntry {
    root: PathBuf,
    mount_point: PathBuf,
    fstype: String,
    super_opts: String,
}

fn unescape_mount(s: &str) -> String {
    s.replace("\\040", " ")
        .replace("\\011", "\t")
        .replace("\\012", "\n")
        .replace("\\134", "\\")
}

/// Parse /proc/self/mountinfo : champs de gauche, séparateur " - ", champs de droite.
fn parse_mountinfo(content: &str) -> Vec<MountEntry> {
    let mut out = Vec::new();
    for line in content.lines() {
        let (left, right) = match line.split_once(" - ") {
            Some(x) => x,
            None => continue,
        };
        let lf: Vec<&str> = left.split_whitespace().collect();
        let rf: Vec<&str> = right.split_whitespace().collect();
        if lf.len() < 5 || rf.len() < 3 {
            continue;
        }
        out.push(MountEntry {
            root: PathBuf::from(unescape_mount(lf[3])),
            mount_point: PathBuf::from(unescape_mount(lf[4])),
            fstype: rf[0].to_string(),
            super_opts: rf[2].to_string(),
        });
    }
    out
}

/// Chemin effectif = point de montage + (chemin cgroup - racine montée).
/// None si le chemin cgroup sort de la hiérarchie visible.
fn effective_dir(m: &MountEntry, cgroup_path: &str) -> Option<PathBuf> {
    let cg = Path::new(cgroup_path.trim());
    let rel = cg.strip_prefix(&m.root).ok()?;
    Some(m.mount_point.join(rel))
}

/// Ancêtres visibles : de dir jusqu'au point de montage inclus, jamais au-delà.
fn ancestors(dir: &Path, mount_point: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    let mut cur = Some(dir);
    while let Some(d) = cur {
        v.push(d.to_path_buf());
        if d == mount_point {
            break;
        }
        cur = d.parent();
    }
    v.sort();
    v.dedup();
    v
}

#[derive(Debug, Default)]
struct Chain {
    finite_min: Option<u64>,
    max_seen: bool,
    read_any: bool,
    unreadable: Vec<String>,
    missing: Vec<String>,
}

/// Lit un fichier de limite sur chaque ancêtre. `v1`: convention "très grand = illimité".
fn read_chain(dirs: &[PathBuf], file: &str, v1: bool) -> Chain {
    let mut c = Chain::default();
    for d in dirs {
        let p = d.join(file);
        match read_to_string_trim(&p) {
            Ok(v) => {
                c.read_any = true;
                let v = v.trim().to_string();
                if v == "max" {
                    c.max_seen = true;
                } else if let Ok(bytes) = v.parse::<u64>() {
                    if v1 && bytes >= (1u64 << 60) {
                        c.max_seen = true;
                    } else {
                        let kib = bytes / 1024;
                        c.finite_min = Some(match c.finite_min {
                            Some(m) => m.min(kib),
                            None => kib,
                        });
                    }
                } else {
                    c.unreadable
                        .push(format!("{}: valeur inattendue {:?}", p.display(), v));
                }
            }
            Err(e) => {
                if e.contains("No such file") || e.contains("(os error 2)") {
                    c.missing.push(format!("{}: absent", p.display()));
                } else {
                    c.unreadable.push(format!("{}: {e}", p.display()));
                }
            }
        }
    }
    c
}

fn hard_fields(
    chain: &Chain,
    label: &str,
    dirs: &[PathBuf],
    mount_point: &Path,
) -> (Field<u64>, Field<String>) {
    let base = format!(
        "{label} (montage {}, {} ancêtre(s) visible(s) de {} à {})",
        mount_point.display(),
        dirs.len(),
        dirs.first()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
        dirs.last()
            .map(|p| p.display().to_string())
            .unwrap_or_default()
    );

    if !chain.unreadable.is_empty() {
        let p = Provenance::new(&base, "lecture de la hiérarchie cgroup")
            .with_limit(format!("state=unreadable: {}", chain.unreadable.join("; ")));
        return (
            Field::unknown(p.clone()),
            Field::known("state=unreadable".into(), Level::Lu, p),
        );
    }
    if let Some(kib) = chain.finite_min {
        let prov = Provenance::new(
            &base,
            "minimum des limites finies sur les ancêtres visibles",
        )
        .with_limit(format!("state=limited min={kib} KiB"));
        return (
            Field::known(kib, Level::Lu, prov.clone()),
            Field::known(format!("state=limited min={kib} KiB"), Level::Lu, prov),
        );
    }
    if chain.read_any {
        let p = Provenance::new(&base, "toutes les limites lues sont illimitées")
            .with_limit("state=unlimited (max/illimité partout)");
        return (
            Field::unknown(p.clone()),
            Field::known("state=unlimited".into(), Level::Lu, p),
        );
    }
    let p = Provenance::new(&base, "aucune limite lisible").with_limit(
        "state=not_mounted_or_absent (contrôleur mémoire non activé ou fichier absent)",
    );
    (
        Field::unknown(p.clone()),
        Field::known("state=absent".into(), Level::Lu, p),
    )
}

fn soft_fields(chain: &Chain, label: &str, dirs: &[PathBuf]) -> (Field<u64>, Field<String>) {
    let base = format!("{label} (limite souple, {} ancêtre(s))", dirs.len());
    if !chain.unreadable.is_empty() {
        let p = Provenance::new(&base, "lecture memory.high/soft_limit")
            .with_limit(format!("state=unreadable: {}", chain.unreadable.join("; ")));
        return (
            Field::unknown(p.clone()),
            Field::known("state=unreadable".into(), Level::Lu, p),
        );
    }
    if let Some(kib) = chain.finite_min {
        let p = Provenance::new(&base, "minimum des limites souples finies")
            .with_limit(format!("state=limited min={kib} KiB"));
        return (
            Field::known(kib, Level::Lu, p.clone()),
            Field::known(format!("state=limited min={kib} KiB"), Level::Lu, p),
        );
    }
    if chain.read_any {
        let p = Provenance::new(&base, "limite souple illimitée").with_limit("state=unlimited");
        return (
            Field::unknown(p.clone()),
            Field::known("state=unlimited".into(), Level::Lu, p),
        );
    }
    let p = Provenance::new(&base, "aucune limite souple lisible").with_limit("state=absent");
    (
        Field::unknown(p.clone()),
        Field::known("state=absent".into(), Level::Lu, p),
    )
}

fn detect_scope_limit(ctx: &Context) -> CgroupFields {
    let cgroup_path = ctx.roots.proc.join("self/cgroup");
    let cgroup = match read_to_string(&cgroup_path) {
        Ok(s) => s,
        Err(e) => {
            let p = Provenance::new(cgroup_path.to_string_lossy(), "lecture /proc/self/cgroup")
                .with_limit(format!("state=unreadable: {e}"));
            return CgroupFields {
                hard: Field::unknown(p.clone()),
                hard_source: Field::known("state=unreadable".into(), Level::Lu, p.clone()),
                soft: Field::unknown(p.clone()),
                soft_source: Field::known("state=unreadable".into(), Level::Lu, p),
            };
        }
    };

    let mountinfo_path = ctx.roots.proc.join("self/mountinfo");
    let mountinfo = read_to_string(&mountinfo_path).unwrap_or_default();
    let mounts = parse_mountinfo(&mountinfo);

    let cg_v2 = cgroup
        .lines()
        .find_map(|l| l.strip_prefix("0::").map(|r| r.trim().to_string()));

    // cgroup v2 (unifié) prioritaire si monté.
    if let Some(v2_mount) = mounts.iter().find(|m| m.fstype == "cgroup2") {
        if let Some(cg_path) = cg_v2 {
            return match effective_dir(v2_mount, &cg_path) {
                Some(dir) => {
                    let dirs = ancestors(&dir, &v2_mount.mount_point);
                    let hard_chain = read_chain(&dirs, "memory.max", false);
                    let soft_chain = read_chain(&dirs, "memory.high", false);
                    let (hard, hard_source) = hard_fields(
                        &hard_chain,
                        "cgroup v2 memory.max",
                        &dirs,
                        &v2_mount.mount_point,
                    );
                    let (soft, soft_source) =
                        soft_fields(&soft_chain, "cgroup v2 memory.high", &dirs);
                    CgroupFields {
                        hard,
                        hard_source,
                        soft,
                        soft_source,
                    }
                }
                None => {
                    let p = Provenance::new(
                        cgroup_path.to_string_lossy(),
                        "résolution cgroup v2 via mountinfo",
                    )
                    .with_limit(format!(
                        "state=outside_visible_hierarchy: chemin cgroup {cg_path:?} hors de la racine montée {:?} (montage {})",
                        v2_mount.root, v2_mount.mount_point.display()
                    ));
                    CgroupFields {
                        hard: Field::unknown(p.clone()),
                        hard_source: Field::known(
                            "state=outside_visible_hierarchy".into(),
                            Level::Lu,
                            p.clone(),
                        ),
                        soft: Field::unknown(p.clone()),
                        soft_source: Field::known(
                            "state=outside_visible_hierarchy".into(),
                            Level::Lu,
                            p,
                        ),
                    }
                }
            };
        }
    }

    // cgroup v1 : entrée mountinfo fstype=cgroup avec "memory" dans les options.
    if let Some(v1_mount) = mounts
        .iter()
        .find(|m| m.fstype == "cgroup" && m.super_opts.split(',').any(|o| o == "memory"))
    {
        let v1_line = cgroup.lines().find_map(|l| {
            let mut it = l.splitn(3, ':');
            let _id = it.next()?;
            let ctrls = it.next()?;
            let path = it.next()?;
            if ctrls.split(',').any(|c| c == "memory") {
                Some(path.trim().to_string())
            } else {
                None
            }
        });
        if let Some(cg_path) = v1_line {
            if let Some(dir) = effective_dir(v1_mount, &cg_path) {
                let dirs = ancestors(&dir, &v1_mount.mount_point);
                let hard_chain = read_chain(&dirs, "memory.limit_in_bytes", true);
                let soft_chain = read_chain(&dirs, "memory.soft_limit_in_bytes", true);
                let (hard, hard_source) = hard_fields(
                    &hard_chain,
                    "cgroup v1 memory.limit_in_bytes",
                    &dirs,
                    &v1_mount.mount_point,
                );
                let (soft, soft_source) =
                    soft_fields(&soft_chain, "cgroup v1 memory.soft_limit_in_bytes", &dirs);
                return CgroupFields {
                    hard,
                    hard_source,
                    soft,
                    soft_source,
                };
            }
            let p = Provenance::new(
                cgroup_path.to_string_lossy(),
                "résolution cgroup v1 via mountinfo",
            )
            .with_limit(format!(
                "state=outside_visible_hierarchy: chemin {cg_path:?} hors racine {:?}",
                v1_mount.root
            ));
            return CgroupFields {
                hard: Field::unknown(p.clone()),
                hard_source: Field::known(
                    "state=outside_visible_hierarchy".into(),
                    Level::Lu,
                    p.clone(),
                ),
                soft: Field::unknown(p.clone()),
                soft_source: Field::known("state=outside_visible_hierarchy".into(), Level::Lu, p),
            };
        }
    }

    let p = Provenance::new(
        mountinfo_path.to_string_lossy(),
        "recherche montage cgroup dans mountinfo",
    )
    .with_limit("state=not_mounted: aucun montage cgroup2 (ni cgroup v1 memory) visible");
    CgroupFields {
        hard: Field::unknown(p.clone()),
        hard_source: Field::known("state=not_mounted".into(), Level::Lu, p.clone()),
        soft: Field::unknown(p.clone()),
        soft_source: Field::known("state=not_mounted".into(), Level::Lu, p),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mountinfo_parse_escaped_paths() {
        let line =
            "36 35 98:0 /cgroot /sys/fs/cgroup\\040test rw,nosuid - cgroup2 cgroup rw,nsdelegate";
        let m = parse_mountinfo(line);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].mount_point, PathBuf::from("/sys/fs/cgroup test"));
        assert_eq!(m[0].root, PathBuf::from("/cgroot"));
        assert_eq!(m[0].fstype, "cgroup2");
    }

    #[test]
    fn effective_dir_respects_mount_root() {
        let m = MountEntry {
            root: PathBuf::from("/docker/abc"),
            mount_point: PathBuf::from("/sys/fs/cgroup"),
            fstype: "cgroup2".into(),
            super_opts: String::new(),
        };
        assert_eq!(
            effective_dir(&m, "/docker/abc/sub/dir"),
            Some(PathBuf::from("/sys/fs/cgroup/sub/dir"))
        );
        assert_eq!(effective_dir(&m, "/other"), None);
    }

    #[test]
    fn ancestors_stop_at_mount_point() {
        let dirs = ancestors(Path::new("/sys/fs/cgroup/a/b"), Path::new("/sys/fs/cgroup"));
        assert!(dirs.iter().all(|d| d.starts_with("/sys/fs/cgroup")));
        assert!(dirs.contains(&PathBuf::from("/sys/fs/cgroup")));
        assert!(dirs.contains(&PathBuf::from("/sys/fs/cgroup/a/b")));
    }
}
