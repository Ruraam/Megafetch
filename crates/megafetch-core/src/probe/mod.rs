// SPDX-License-Identifier: GPL-3.0-only

pub mod cpu;
pub mod disk;
pub mod envinfo;
pub mod memory;
pub mod os;
pub mod strat;
pub mod uptime;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Racines injectables pour les tests sur fixtures.
#[derive(Debug, Clone)]
pub struct Roots {
    pub proc: PathBuf,
    pub sys: PathBuf,
    pub etc: PathBuf,
    pub dev: PathBuf,
    pub run: PathBuf,
    pub var_run: PathBuf,
    pub root: PathBuf,
}

impl Roots {
    pub fn system() -> Self {
        Self {
            proc: PathBuf::from("/proc"),
            sys: PathBuf::from("/sys"),
            etc: PathBuf::from("/etc"),
            dev: PathBuf::from("/dev"),
            run: PathBuf::from("/run"),
            var_run: PathBuf::from("/var/run"),
            root: PathBuf::from("/"),
        }
    }

    pub fn from_root(root: &Path) -> Self {
        Self {
            proc: root.join("proc"),
            sys: root.join("sys"),
            etc: root.join("etc"),
            dev: root.join("dev"),
            run: root.join("run"),
            var_run: root.join("var/run"),
            root: root.to_path_buf(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Env {
    vars: BTreeMap<String, String>,
}

impl Env {
    pub fn from_system() -> Self {
        // vars_os() évite le panic de std::env::vars() sur variables non-UTF-8.
        // Conversion lossy explicite: les octets invalides sont remplacés par U+FFFD.
        let mut vars = BTreeMap::new();
        for (k, v) in std::env::vars_os() {
            vars.insert(
                k.to_string_lossy().into_owned(),
                v.to_string_lossy().into_owned(),
            );
        }
        Self { vars }
    }
    pub fn from_pairs(pairs: Vec<(&str, &str)>) -> Self {
        let mut vars = BTreeMap::new();
        for (k, v) in pairs {
            vars.insert(k.to_string(), v.to_string());
        }
        Self { vars }
    }
    /// Construction depuis OsString (perte UTF-8 documentée: remplacement U+FFFD).
    pub fn from_os_pairs(pairs: Vec<(std::ffi::OsString, std::ffi::OsString)>) -> Self {
        let mut vars = BTreeMap::new();
        for (k, v) in pairs {
            vars.insert(
                k.to_string_lossy().into_owned(),
                v.to_string_lossy().into_owned(),
            );
        }
        Self { vars }
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        self.vars.get(key).map(|s| s.as_str())
    }
}

#[derive(Debug, Clone)]
pub struct Context {
    pub roots: Roots,
    pub env: Env,
    pub cwd: PathBuf,
    pub pid: u32,
    pub ppid: Option<u32>,
    pub euid: Option<u32>,
    /// Erreur éventuelle de récupération du cwd ; si présente, cwd n'a aucune valeur de preuve.
    pub cwd_error: Option<String>,
}

impl Context {
    pub fn system() -> Self {
        let pid = std::process::id();
        let roots = Roots::system();
        let ppid = read_ppid(&roots, pid);
        let euid = read_euid(&roots, pid);
        let (cwd, cwd_error) = match std::env::current_dir() {
            Ok(c) => (c, None),
            Err(e) => (
                PathBuf::new(),
                Some(format!("getcwd a échoué: {e} (aucun chemin n'est affirmé)")),
            ),
        };
        Self {
            roots,
            env: Env::from_system(),
            cwd,
            pid,
            ppid,
            euid,
            cwd_error,
        }
    }
}

/// Plafond explicite par lecture (robustesse, lot 1-ter/1-quater).
pub const MAX_READ_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadText {
    pub text: String,
    pub truncated: bool,
}

pub fn read_to_string_meta(path: &Path) -> Result<ReadText, String> {
    use std::io::Read;
    let f = fs::File::open(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    let mut buf = Vec::new();
    // +1 pour détecter la troncature.
    f.take((MAX_READ_BYTES as u64) + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("{}: {}", path.display(), e))?;
    let truncated = buf.len() > MAX_READ_BYTES;
    if truncated {
        buf.truncate(MAX_READ_BYTES);
        // Ne jamais exposer une ligne inachevée : couper au dernier \n inclus.
        match buf.iter().rposition(|&b| b == b'\n') {
            Some(pos) => buf.truncate(pos + 1),
            None => buf.clear(),
        }
    }
    let text = String::from_utf8_lossy(&buf).into_owned();
    Ok(ReadText { text, truncated })
}

pub fn read_to_string(path: &Path) -> Result<String, String> {
    read_to_string_meta(path).map(|r| r.text)
}

pub fn truncation_limit() -> String {
    format!(
        "lecture plafonnée à {} KiB (truncated=true)",
        MAX_READ_BYTES / 1024
    )
}

pub fn read_to_string_trim(path: &Path) -> Result<String, String> {
    read_to_string(path).map(|s| s.trim_end_matches('\n').trim_end_matches('\r').to_string())
}

pub fn read_to_string_trim_meta(path: &Path) -> Result<ReadText, String> {
    read_to_string_meta(path).map(|mut r| {
        r.text = r
            .text
            .trim_end_matches('\n')
            .trim_end_matches('\r')
            .to_string();
        r
    })
}

pub fn read_link(path: &Path) -> Result<String, String> {
    fs::read_link(path)
        .map(|p| p.to_string_lossy().into_owned())
        .map_err(|e| format!("{}: {}", path.display(), e))
}

pub fn path_exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn read_ppid(roots: &Roots, pid: u32) -> Option<u32> {
    let status = read_to_string(&roots.proc.join(pid.to_string()).join("status")).ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("PPid:") {
            return rest.trim().parse().ok();
        }
    }
    None
}

fn read_euid(roots: &Roots, pid: u32) -> Option<u32> {
    let status = read_to_string(&roots.proc.join(pid.to_string()).join("status")).ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if parts.len() >= 2 {
                return parts[1].parse().ok();
            }
        }
    }
    None
}

pub fn parse_os_release(content: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let v = v.trim();
            let v = v
                .strip_prefix('"')
                .and_then(|x| x.strip_suffix('"'))
                .unwrap_or(v);
            let v = v
                .strip_prefix('\'')
                .and_then(|x| x.strip_suffix('\''))
                .unwrap_or(v);
            out.insert(k.trim().to_string(), v.to_string());
        }
    }
    out
}
