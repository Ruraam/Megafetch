// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Field, Level, ProbeState, Provenance};
use crate::probe::{
    read_to_string, read_to_string_meta, read_to_string_trim, truncation_limit, Context, ProbeLog,
    PROBE_CGROUP_MEMORY_LIMIT, PROBE_PROCFS_MEMINFO,
};
use crate::report::MemoryInfo;
use std::path::{Path, PathBuf};

pub fn collect(ctx: &Context, probes: &mut ProbeLog) -> MemoryInfo {
    let proc = &ctx.roots.proc;
    let meminfo_path = proc.join("meminfo");
    let meminfo_r = read_to_string_meta(&meminfo_path);
    let meminfo_truncated = meminfo_r.as_ref().map(|r| r.truncated).unwrap_or(false);
    let meminfo_read_err = meminfo_r.as_ref().err().cloned();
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
            let mut p =
                Provenance::new(
                    meminfo_path.to_string_lossy(),
                    "lecture /proc/meminfo MemTotal",
                )
                .with_limit(meminfo.as_ref().err().cloned().unwrap_or_else(|| {
                    "champ absent ou invalide (valeur + unité kB attendue)".into()
                }));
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
            let mut p =
                Provenance::new(
                    meminfo_path.to_string_lossy(),
                    "lecture /proc/meminfo MemAvailable/MemFree",
                )
                .with_limit(meminfo.as_ref().err().cloned().unwrap_or_else(|| {
                    "champ absent ou invalide (valeur + unité kB attendue)".into()
                }));
            if meminfo_truncated {
                p = p.with_limit(truncation_limit());
            }
            Field::unknown(p)
        }
    };

    let meminfo_exploitable = total.is_some() || available.is_some();
    let meminfo_state = match &meminfo {
        Ok(_) if meminfo_exploitable => ProbeState::Used,
        _ => ProbeState::Unreadable,
    };
    let meminfo_detail = match &meminfo {
        Ok(_) if meminfo_exploitable => {
            let mut detail = format!("{} lu", meminfo_path.display());
            if meminfo_truncated {
                detail.push_str(" (tronqué)");
            }
            if memfree_fallback && available.is_some() {
                detail.push_str("; MemAvailable absent ou invalide, repli sur MemFree");
            }
            detail
        }
        Ok(_) => {
            let suffix = if meminfo_truncated { " (tronqué)" } else { "" };
            format!(
                "{} lu{suffix} mais aucun champ valide (MemTotal/MemAvailable/MemFree attendus au format <entier> kB)",
                meminfo_path.display()
            )
        }
        Err(_) => format!(
            "{} illisible: {}",
            meminfo_path.display(),
            meminfo_read_err.as_deref().unwrap_or("erreur inconnue")
        ),
    };
    probes.record(PROBE_PROCFS_MEMINFO, meminfo_state, meminfo_detail);

    let cg = detect_scope_limit(ctx);
    let cgroup_state_value = cg.hard_source.value.clone().unwrap_or_default();
    let cgroup_probe_state = if cgroup_state_value == "state=unreadable" {
        ProbeState::Unreadable
    } else {
        ProbeState::Used
    };
    let cgroup_limits = cg.hard_source.provenance.limits.join("; ");
    let mut cgroup_detail = format!(
        "{}; {} ({})",
        cgroup_state_value, cg.hard_source.provenance.source, cg.hard_source.provenance.method
    );
    if !cgroup_limits.is_empty() {
        cgroup_detail.push_str("; ");
        cgroup_detail.push_str(&cgroup_limits);
    }
    probes.record(PROBE_CGROUP_MEMORY_LIMIT, cgroup_probe_state, cgroup_detail);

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
            let mut parts = rest.split_whitespace();
            let val = parts.next()?;
            let unit = parts.next()?;
            // /proc/meminfo exprime les valeurs en kB ; une autre unité
            // ("MB", absence d'unité, ...) ne doit jamais être lue comme des KiB.
            if unit != "kB" || parts.next().is_some() {
                return None;
            }
            return val.parse::<u64>().ok();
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
    let missing_note = if chain.missing.is_empty() {
        None
    } else {
        Some(format!(
            "{} ancêtre(s) sans fichier de limite: {}",
            chain.missing.len(),
            chain.missing.join("; ")
        ))
    };

    if !chain.unreadable.is_empty() {
        let mut p = Provenance::new(&base, "lecture de la hiérarchie cgroup")
            .with_limit(format!("state=unreadable: {}", chain.unreadable.join("; ")));
        if let Some(m) = &missing_note {
            p = p.with_limit(m.clone());
        }
        return (
            Field::unknown(p.clone()),
            Field::known("state=unreadable".into(), Level::Lu, p),
        );
    }
    // Hiérarchie partielle (au moins une observation + un ancêtre manquant) :
    // jamais unlimited, jamais le minimum visible comme limite effective certaine.
    // Les observations partielles restent en provenance.
    if chain.read_any {
        if let Some(m) = &missing_note {
            let observed = match chain.finite_min {
                Some(k) => format!(
                    "minimum observé sur ancêtres visibles = {k} KiB (NON garanti effectif)"
                ),
                None if chain.max_seen => {
                    "aucune limite finie observée, mais unlimited NON démontré".to_string()
                }
                None => "aucune limite observée".to_string(),
            };
            let p = Provenance::new(&base, "lecture partielle de la hiérarchie cgroup")
                .with_limit(format!("state=partial: {observed}; {m}"));
            return (
                Field::unknown(p.clone()),
                Field::known("state=partial".into(), Level::Lu, p),
            );
        }
    }
    if let Some(kib) = chain.finite_min {
        let mut p = Provenance::new(
            &base,
            "minimum des limites finies sur les ancêtres visibles",
        )
        .with_limit(format!("state=limited min={kib} KiB"));
        if let Some(m) = &missing_note {
            p = p.with_limit(m.clone());
        }
        return (
            Field::known(kib, Level::Lu, p.clone()),
            Field::known(format!("state=limited min={kib} KiB"), Level::Lu, p),
        );
    }
    if chain.read_any {
        let mut p = Provenance::new(&base, "toutes les limites lues sont illimitées")
            .with_limit("state=unlimited (max/illimité partout)");
        if let Some(m) = &missing_note {
            p = p.with_limit(m.clone());
        }
        return (
            Field::unknown(p.clone()),
            Field::known("state=unlimited".into(), Level::Lu, p),
        );
    }
    // Aucune lecture: absence n'est pas une preuve d'absence de limite, et
    // absent (fichiers non exposés) est distinct de not_mounted (pas de montage).
    let mut p = Provenance::new(&base, "aucune limite lisible")
        .with_limit("state=absent: fichiers de limite absents (contrôleur mémoire non activé/exposé); le montage cgroup2 existe, ce n'est pas not_mounted");
    if let Some(m) = &missing_note {
        p = p.with_limit(m.clone());
    }
    (
        Field::unknown(p.clone()),
        Field::known("state=absent".into(), Level::Lu, p),
    )
}

fn soft_fields(chain: &Chain, label: &str, dirs: &[PathBuf]) -> (Field<u64>, Field<String>) {
    let base = format!("{label} (limite souple, {} ancêtre(s))", dirs.len());
    if !chain.unreadable.is_empty() {
        // Priorité à unreadable, sans perdre les ancêtres sans fichier (comme hard_fields).
        let mut p = Provenance::new(&base, "lecture memory.high/soft_limit")
            .with_limit(format!("state=unreadable: {}", chain.unreadable.join("; ")));
        if !chain.missing.is_empty() {
            p = p.with_limit(format!(
                "{} ancêtre(s) sans fichier: {}",
                chain.missing.len(),
                chain.missing.join("; ")
            ));
        }
        return (
            Field::unknown(p.clone()),
            Field::known("state=unreadable".into(), Level::Lu, p),
        );
    }
    // Même règle que la limite dure : chain.missing n'est jamais ignoré,
    // mais une absence totale de lecture reste "absent", pas "partial".
    if chain.read_any && !chain.missing.is_empty() {
        let observed = match chain.finite_min {
            Some(k) => {
                format!("minimum observé sur ancêtres visibles = {k} KiB (NON garanti effectif)")
            }
            None if chain.max_seen => {
                "aucune limite souple finie observée, mais unlimited NON démontré".to_string()
            }
            None => "aucune limite souple observée".to_string(),
        };
        let p = Provenance::new(&base, "lecture partielle de la hiérarchie cgroup").with_limit(
            format!(
                "state=partial: {observed}; {} ancêtre(s) sans fichier: {}",
                chain.missing.len(),
                chain.missing.join("; ")
            ),
        );
        return (
            Field::unknown(p.clone()),
            Field::known("state=partial".into(), Level::Lu, p),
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
    let p = Provenance::new(&base, "aucune limite souple lisible")
        .with_limit("state=absent: memory.high non exposé (ce n'est pas not_mounted)");
    (
        Field::unknown(p.clone()),
        Field::known("state=absent".into(), Level::Lu, p),
    )
}

/// Champs uniformes pour un état non résolu (unreadable, not_mounted, outside…).
fn explicit_all(state: &str, detail: &str) -> CgroupFields {
    let p = Provenance::new("cgroup: état", "résolution de la limite mémoire")
        .with_limit(format!("state={state}: {detail}"));
    CgroupFields {
        hard: Field::unknown(p.clone()),
        hard_source: Field::known(format!("state={state}"), Level::Lu, p.clone()),
        soft: Field::unknown(p.clone()),
        soft_source: Field::known(format!("state={state}"), Level::Lu, p),
    }
}

fn detect_scope_limit(ctx: &Context) -> CgroupFields {
    let cgroup_path = ctx.roots.proc.join("self/cgroup");
    let cgroup = match read_to_string(&cgroup_path) {
        Ok(s) => s,
        Err(e) => return explicit_all("unreadable", &format!("/proc/self/cgroup illisible: {e}")),
    };

    let mountinfo_path = ctx.roots.proc.join("self/mountinfo");
    // Une erreur de lecture de mountinfo est unreadable, jamais not_mounted.
    let mountinfo = match read_to_string(&mountinfo_path) {
        Ok(s) => s,
        Err(e) => {
            return explicit_all(
                "unreadable",
                &format!("/proc/self/mountinfo illisible: {e}"),
            )
        }
    };
    let mounts = parse_mountinfo(&mountinfo);

    let cg_v2 = cgroup
        .lines()
        .find_map(|l| l.strip_prefix("0::").map(|r| r.trim().to_string()));

    let v2_mounts: Vec<&MountEntry> = mounts.iter().filter(|m| m.fstype == "cgroup2").collect();

    // cgroup v2 (unifié) prioritaire si monté.
    if !v2_mounts.is_empty() {
        let cg_path = match cg_v2 {
            Some(p) => p,
            None => {
                // Montage v2 sans entrée 0::: état explicite, aucun repli v1 silencieux.
                return explicit_all(
                    "unreadable",
                    "cgroup2 monté mais aucune entrée '0::' dans /proc/self/cgroup; pas de repli v1",
                );
            }
        };
        let mut tried: Vec<String> = Vec::new();
        for m in &v2_mounts {
            tried.push(format!(
                "root={} mount={}",
                m.root.display(),
                m.mount_point.display()
            ));
            if let Some(dir) = effective_dir(m, &cg_path) {
                let dirs = ancestors(&dir, &m.mount_point);
                let hard_chain = read_chain(&dirs, "memory.max", false);
                let soft_chain = read_chain(&dirs, "memory.high", false);
                let (hard, hard_source) =
                    hard_fields(&hard_chain, "cgroup v2 memory.max", &dirs, &m.mount_point);
                let (soft, soft_source) = soft_fields(&soft_chain, "cgroup v2 memory.high", &dirs);
                return CgroupFields {
                    hard,
                    hard_source,
                    soft,
                    soft_source,
                };
            }
        }
        return explicit_all(
            "outside_visible_hierarchy",
            &format!(
                "chemin cgroup {cg_path:?} hors de tous les montages cgroup2 visibles; essayés: {}",
                tried.join(" | ")
            ),
        );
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
            return explicit_all(
                "outside_visible_hierarchy",
                &format!(
                    "chemin cgroup v1 {cg_path:?} hors racine montée {:?}",
                    v1_mount.root
                ),
            );
        }
        return explicit_all(
            "unreadable",
            "montage cgroup v1 memory présent mais aucune entrée memory dans /proc/self/cgroup",
        );
    }

    explicit_all(
        "not_mounted",
        "aucun montage cgroup2 (ni cgroup v1 memory) visible dans /proc/self/mountinfo",
    )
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

    #[test]
    fn meminfo_requires_kb_unit() {
        assert_eq!(
            parse_meminfo_kib("MemTotal:       8000000 kB\n", "MemTotal"),
            Some(8000000)
        );
        assert_eq!(parse_meminfo_kib("MemTotal: 8 MB\n", "MemTotal"), None);
        assert_eq!(parse_meminfo_kib("MemTotal: 8\n", "MemTotal"), None);
        assert_eq!(
            parse_meminfo_kib("MemTotal: 8 kB extra\n", "MemTotal"),
            None
        );
        assert_eq!(parse_meminfo_kib("MemTotal: 8 kB\n", "MemAvailable"), None);
    }
}
