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

use crate::model::{ProbeInfo, ProbeState};

/// Version du format logique de chaque sonde dans l'inventaire.
pub const PROBE_VERSION: &str = "1";

pub const PROBE_OS_RELEASE: &str = "os-release";
pub const PROBE_PROCFS_KERNEL: &str = "procfs-kernel";
pub const PROBE_PROCFS_CPU: &str = "procfs-cpu";
pub const PROBE_PROCFS_MEMINFO: &str = "procfs-meminfo";
pub const PROBE_CGROUP_MEMORY_LIMIT: &str = "cgroup-memory-limit";
pub const PROBE_STATVFS_DISK: &str = "statvfs-disk";
pub const PROBE_PROCFS_UPTIME: &str = "procfs-uptime";
pub const PROBE_ENV_CONTEXT: &str = "env-context";
pub const PROBE_STRAT_DETECT: &str = "strat-detect";
/// Replis conditionnels : présents dans l'inventaire uniquement s'ils sont
/// réellement tentés (ou bloqués par la garde ABI au moment du repli).
pub const PROBE_UNAME_KERNEL: &str = "uname-kernel";
pub const PROBE_UNAME_HOSTNAME: &str = "uname-hostname";

/// Capacités de plateforme injectables (les tests peuvent simuler des gardes
/// ABI désactivées sans changer le comportement réel de la cible).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlatformCaps {
    pub ffi_statvfs: bool,
    pub ffi_uname: bool,
}

impl PlatformCaps {
    /// Gardes ABI réelles du binaire courant : FFI activées uniquement sur
    /// Linux 64-bit gnu aarch64/x86_64. musl/bionic/Termux non prouvés => désactivés.
    pub fn detected() -> Self {
        let abi = cfg!(all(
            target_os = "linux",
            target_env = "gnu",
            target_pointer_width = "64",
            any(target_arch = "aarch64", target_arch = "x86_64")
        ));
        Self {
            ffi_statvfs: abi,
            ffi_uname: abi,
        }
    }
}

/// Résultat d'un appel optionnel soumis à garde ABI : permet de distinguer
/// « désactivé par garde » de « tenté mais en échec ».
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallOutcome<T> {
    Value(T),
    Disabled,
    Failed,
}

/// Journal ordonné des sondes évaluées pendant une collecte (exécutées avec une
/// source exploitable, désactivées par garde ABI ou illisibles/inexploitables).
#[derive(Debug, Default)]
pub struct ProbeLog {
    entries: Vec<ProbeInfo>,
}

impl ProbeLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, name: &str, state: ProbeState, detail: impl Into<String>) {
        self.entries.push(ProbeInfo {
            name: name.into(),
            version: PROBE_VERSION.into(),
            state,
            detail: detail.into(),
        });
    }

    pub fn finish(self) -> Vec<ProbeInfo> {
        self.entries
    }
}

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
    /// Capacités FFI/ABI de la plateforme (détectées par défaut, injectables en test).
    pub caps: PlatformCaps,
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
            caps: PlatformCaps::detected(),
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
        let (key, raw_value) = match line.split_once('=') {
            Some((k, v)) => (k.trim(), v),
            None => continue,
        };
        if !is_valid_os_release_key(key) {
            continue;
        }
        if let Some(value) = parse_os_release_value(raw_value) {
            out.insert(key.to_string(), value);
        }
    }
    out
}

/// Clé d'affectation shell/os-release : identifiant non vide `[A-Za-z_][A-Za-z0-9_]*`.
fn is_valid_os_release_key(key: &str) -> bool {
    let mut chars = key.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Valeur os-release entre guillemets simples/doubles ou nue, avec les échappements
/// shell dans les guillemets doubles (`\"`, `\\`, `\$`, ``\` ``). Retourne `None`
/// pour une valeur mal formée (guillemet non fermé, espace nue, etc.).
fn parse_os_release_value(raw: &str) -> Option<String> {
    let s = raw.trim();
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        match c {
            '"' => {
                let mut closed = false;
                while i < chars.len() {
                    let c = chars[i];
                    i += 1;
                    match c {
                        '\\' => {
                            if i >= chars.len() {
                                return None;
                            }
                            let escaped = chars[i];
                            i += 1;
                            match escaped {
                                '"' => out.push('"'),
                                '\\' => out.push('\\'),
                                '$' => out.push('$'),
                                '`' => out.push('`'),
                                other => {
                                    out.push('\\');
                                    out.push(other);
                                }
                            }
                        }
                        '"' => {
                            closed = true;
                            break;
                        }
                        other => out.push(other),
                    }
                }
                if !closed {
                    return None;
                }
            }
            '\'' => {
                let mut closed = false;
                while i < chars.len() {
                    let c = chars[i];
                    i += 1;
                    if c == '\'' {
                        closed = true;
                        break;
                    }
                    out.push(c);
                }
                if !closed {
                    return None;
                }
            }
            '\\' => {
                if i >= chars.len() {
                    return None;
                }
                out.push(chars[i]);
                i += 1;
            }
            c if c.is_whitespace() => return None,
            other => out.push(other),
        }
    }
    Some(out)
}
