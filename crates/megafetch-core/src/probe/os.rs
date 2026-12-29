// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Field, ProbeState, Provenance};
use crate::probe::{
    parse_os_release, read_to_string_meta, read_to_string_trim_meta, CallOutcome, Context,
    ProbeLog, PROBE_OS_RELEASE, PROBE_PROCFS_KERNEL, PROBE_UNAME_KERNEL,
};
use crate::report::{KernelInfo, SystemInfo};

pub fn collect_system(ctx: &Context, probes: &mut ProbeLog) -> SystemInfo {
    // Source réelle : /etc/os-release, puis /usr/lib/os-release (provenance exacte du fichier lu).
    let etc_path = ctx.roots.etc.join("os-release");
    let usr_path = ctx.roots.root.join("usr/lib/os-release");
    let (content, os_release_path, read_detail) = match read_to_string_meta(&etc_path) {
        Ok(r) => (
            Ok(r),
            etc_path.clone(),
            format!("lecture {}", etc_path.display()),
        ),
        Err(e1) => match read_to_string_meta(&usr_path) {
            Ok(r) => (
                Ok(r),
                usr_path.clone(),
                format!(
                    "repli {} ({} illisible: {e1})",
                    usr_path.display(),
                    etc_path.display()
                ),
            ),
            Err(e2) => (
                Err(format!("{e1}; repli {e2}")),
                etc_path.clone(),
                format!(
                    "{} illisible: {e1}; repli {} illisible: {e2}",
                    etc_path.display(),
                    usr_path.display()
                ),
            ),
        },
    };
    match content {
        Ok(rt) => {
            let map = parse_os_release(&rt.text);
            let source = os_release_path.to_string_lossy().into_owned();
            let trunc = rt.truncated;
            let choose = |keys: &[&str]| {
                keys.iter()
                    .find_map(|k| map.get(*k).filter(|v| !v.trim().is_empty()).cloned())
            };
            let name = choose(&["PRETTY_NAME", "NAME"]);
            let version = choose(&["VERSION_ID", "VERSION"]);
            let id = choose(&["ID"]);
            let exploitable = name.is_some() || version.is_some() || id.is_some();
            let info = SystemInfo {
                os_name: field_from_option(
                    name,
                    &source,
                    "lecture os-release PRETTY_NAME/NAME",
                    trunc,
                ),
                os_version: field_from_option(
                    version,
                    &source,
                    "lecture os-release VERSION_ID/VERSION",
                    trunc,
                ),
                os_id: field_from_option(id, &source, "lecture os-release ID", trunc),
            };
            let mut detail = read_detail;
            if trunc {
                detail.push_str(" (tronqué)");
            }
            if exploitable {
                detail.push_str("; au moins un champ exploitable observé");
                probes.record(PROBE_OS_RELEASE, ProbeState::Used, detail);
            } else {
                detail.push_str(
                    "; contenu vide ou sans champ exploitable (PRETTY_NAME/NAME, VERSION_ID/VERSION, ID)",
                );
                probes.record(PROBE_OS_RELEASE, ProbeState::Unreadable, detail);
            }
            info
        }
        Err(e) => {
            probes.record(PROBE_OS_RELEASE, ProbeState::Unreadable, read_detail);
            let p = Provenance::new(
                os_release_path.to_string_lossy().into_owned(),
                "lecture os-release",
            )
            .with_limit(format!("illisible: {e}"));
            SystemInfo {
                os_name: Field::unknown(p.clone()),
                os_version: Field::unknown(p.clone()),
                os_id: Field::unknown(p),
            }
        }
    }
}

pub fn collect_kernel(ctx: &Context, probes: &mut ProbeLog) -> KernelInfo {
    let proc = &ctx.roots.proc;
    let ostype = read_to_string_trim_meta(&proc.join("sys/kernel/ostype"));
    let osrelease = read_to_string_trim_meta(&proc.join("sys/kernel/osrelease"));
    let version = read_to_string_trim_meta(&proc.join("sys/kernel/version"));
    let ostype_err = ostype.as_ref().err().cloned();
    let osrelease_err = osrelease.as_ref().err().cloned();
    let version_err = version.as_ref().err().cloned();

    // Repli syscall uname(2) si procfs refusé (dégradation honnête, cas PRoot observé).
    let uname_fb = if ostype.is_err() || osrelease.is_err() || version.is_err() {
        Some(uname_syscall(ctx.caps.ffi_uname))
    } else {
        None
    };
    let uname_data = match &uname_fb {
        Some(CallOutcome::Value(u)) => Some(u),
        _ => None,
    };
    let ostype_usable = matches!(&ostype, Ok(rt) if !rt.text.trim().is_empty());
    let osrelease_usable = matches!(&osrelease, Ok(rt) if !rt.text.trim().is_empty());
    let version_usable = matches!(&version, Ok(rt) if !rt.text.trim().is_empty());
    let ostype_empty = matches!(&ostype, Ok(rt) if rt.text.trim().is_empty());
    let osrelease_empty = matches!(&osrelease, Ok(rt) if rt.text.trim().is_empty());
    let version_empty = matches!(&version, Ok(rt) if rt.text.trim().is_empty());

    let name = text_field(
        &proc.join("sys/kernel/ostype"),
        ostype,
        uname_data.and_then(|u| u.sysname.clone()),
    );
    let release = text_field(
        &proc.join("sys/kernel/osrelease"),
        osrelease,
        uname_data.and_then(|u| u.release.clone()),
    );
    let kversion = text_field(
        &proc.join("sys/kernel/version"),
        version,
        uname_data.and_then(|u| u.version.clone()),
    );

    let arch = detect_arch(ctx, uname_data.and_then(|u| u.machine.clone()));

    let mut procfs_ok = Vec::new();
    let mut procfs_empty = Vec::new();
    let mut procfs_err = Vec::new();
    for (label, usable, is_empty, err) in [
        ("ostype", ostype_usable, ostype_empty, &ostype_err),
        (
            "osrelease",
            osrelease_usable,
            osrelease_empty,
            &osrelease_err,
        ),
        ("version", version_usable, version_empty, &version_err),
    ] {
        if usable {
            procfs_ok.push(label);
        } else if let Some(e) = err {
            procfs_err.push(format!("{label}: {e}"));
        } else if is_empty {
            procfs_empty.push(label);
        }
    }
    // État de la sonde procfs-kernel = état de la seule lecture procfs.
    // Le repli uname(2) est suivi séparément (uname-kernel) : une garde ABI
    // sur uname ne modifie jamais l'état d'une lecture procfs réussie.
    let procfs_state = if procfs_ok.is_empty() {
        ProbeState::Unreadable
    } else {
        ProbeState::Used
    };
    let mut detail_parts = Vec::new();
    if procfs_ok.is_empty() {
        let mut d = String::from("lecture /proc/sys/kernel sans valeur exploitable");
        if !procfs_empty.is_empty() {
            d.push_str(&format!(" (vide(s): {})", procfs_empty.join(",")));
        }
        if !procfs_err.is_empty() {
            d.push_str(&format!(" (échec(s): {})", procfs_err.join("; ")));
        }
        detail_parts.push(d);
    } else {
        let mut d = format!("lecture /proc/sys/kernel {}", procfs_ok.join(","));
        if !procfs_empty.is_empty() {
            d.push_str(&format!(
                "; vide(s)/non exploitable(s): {}",
                procfs_empty.join(",")
            ));
        }
        if !procfs_err.is_empty() {
            d.push_str(&format!("; échecs: {}", procfs_err.join("; ")));
        }
        detail_parts.push(d);
    }
    let procfs_detail = detail_parts.join("; ");
    probes.record(PROBE_PROCFS_KERNEL, procfs_state, procfs_detail);
    if let Some(outcome) = uname_fb {
        match outcome {
            CallOutcome::Value(_) => probes.record(
                PROBE_UNAME_KERNEL,
                ProbeState::Used,
                "repli syscall:uname(2) après fichier(s) /proc/sys/kernel illisible(s)",
            ),
            CallOutcome::Disabled => probes.record(
                PROBE_UNAME_KERNEL,
                ProbeState::Disabled,
                uname_abi_disabled_detail(),
            ),
            CallOutcome::Failed => probes.record(
                PROBE_UNAME_KERNEL,
                ProbeState::Unreadable,
                "repli syscall:uname(2) tenté mais en échec",
            ),
        }
    }

    KernelInfo {
        name,
        release,
        version: kversion,
        architecture: arch,
    }
}

/// Champ texte lu depuis procfs, avec repli uname(2) motivé et propagation de troncature.
fn text_field(
    proc_path: &std::path::Path,
    res: Result<crate::probe::ReadText, String>,
    uname_val: Option<String>,
) -> Field<String> {
    match res {
        Ok(rt) => {
            let text = rt
                .text
                .trim_end_matches('\n')
                .trim_end_matches('\r')
                .trim()
                .to_string();
            if !text.is_empty() {
                let mut p =
                    Provenance::new(proc_path.to_string_lossy().into_owned(), "lecture procfs");
                if rt.truncated {
                    p = p.with_limit(crate::probe::truncation_limit());
                }
                Field::known(text, crate::model::Level::Lu, p)
            } else {
                let reason = "fichier vide ou sans valeur exploitable";
                match uname_val {
                    Some(v) => {
                        let mut p = Provenance::new(
                            "syscall:uname",
                            "appel système uname(2) (repli procfs vide)",
                        )
                        .with_limit(format!("procfs vide: {} ({reason})", proc_path.display()));
                        if rt.truncated {
                            p = p.with_limit(crate::probe::truncation_limit());
                        }
                        Field::known(v, crate::model::Level::Lu, p)
                    }
                    None => {
                        let mut p = Provenance::new(
                            proc_path.to_string_lossy().into_owned(),
                            "lecture procfs",
                        )
                        .with_limit(reason);
                        if rt.truncated {
                            p = p.with_limit(crate::probe::truncation_limit());
                        }
                        Field::unknown(p)
                    }
                }
            }
        }
        Err(e) => match uname_val {
            Some(v) => Field::known(
                v,
                crate::model::Level::Lu,
                Provenance::new(
                    "syscall:uname",
                    "appel système uname(2) (repli procfs refusé)",
                )
                .with_limit(format!("procfs refusé: {e}")),
            ),
            None => Field::unknown(
                Provenance::new(proc_path.to_string_lossy().into_owned(), "lecture procfs")
                    .with_limit(format!("{e}; repli uname(2) indisponible")),
            ),
        },
    }
}

fn detect_arch(ctx: &Context, uname_machine: Option<String>) -> Field<String> {
    // Prefer reading ELF header of /proc/self/exe (no subprocess, no unsafe).
    // Lecture bornée: 64 octets suffisent (en-tête ELF), jamais le binaire entier.
    let exe = ctx.roots.proc.join("self/exe");
    if let Ok(mut f) = std::fs::File::open(&exe) {
        use std::io::Read;
        let mut bytes = vec![0u8; 64];
        if let Ok(n) = f.read(&mut bytes) {
            bytes.truncate(n);
            if let Some(arch) = arch_from_elf(&bytes) {
                return Field::known(
                    arch,
                    crate::model::Level::Lu,
                    Provenance::new(
                        exe.to_string_lossy().into_owned(),
                        "lecture bornée (64 octets) en-tête ELF e_machine",
                    )
                    .with_limit(
                        "architecture du binaire MegaFetch courant lue dans son en-tête ELF, pas forcément celle du noyau hôte (aucune déduction directe de l'architecture noyau)",
                    ),
                );
            }
        }
    }
    // Fallback uname(2) machine (syscall) si fourni.
    if let Some(machine) = uname_machine {
        return Field::known(
            machine,
            crate::model::Level::Lu,
            Provenance::new("syscall:uname", "appel système uname(2) champ machine")
                .with_limit("architecture rapportée par le noyau via uname(2)"),
        );
    }
    // Fallback compile-time.
    let arch = std::env::consts::ARCH.to_string();
    Field::known(
        arch,
        crate::model::Level::Declare,
        Provenance::new(
            "compile-time:std::env::consts::ARCH",
            "constante de compilation",
        )
        .with_limit("reflète la cible de compilation de megafetch, pas une mesure du noyau hôte"),
    )
}

fn arch_from_elf(bytes: &[u8]) -> Option<String> {
    if bytes.len() < 20 {
        return None;
    }
    if &bytes[0..4] != b"\x7fELF" {
        return None;
    }
    let class = bytes[4]; // EI_CLASS: 1=ELF32, 2=ELF64
    let data = bytes[5]; // EI_DATA: 1=LE, 2=BE
    if !matches!(class, 1 | 2) || !matches!(data, 1 | 2) {
        return None;
    }
    let e_machine_off = 18usize;
    let e_machine = match data {
        1 => u16::from_le_bytes([bytes[e_machine_off], bytes[e_machine_off + 1]]),
        2 => u16::from_be_bytes([bytes[e_machine_off], bytes[e_machine_off + 1]]),
        _ => return None,
    };
    let name = match (e_machine, class, data) {
        (3, 1, _) => "i386",
        (40, 1, _) => "arm",
        (62, 2, _) => "x86_64",
        (183, 2, _) => "aarch64",
        (243, 1, _) => "riscv32",
        (243, 2, _) => "riscv64",
        (20, 1, _) => "powerpc",
        (21, 2, 1) => "powerpc64le",
        (21, 2, 2) => "powerpc64",
        (22, 2, _) => "s390x",
        (8, 1, 1) => "mipsel",
        (8, 1, 2) => "mips",
        (8, 2, 1) => "mips64el",
        (8, 2, 2) => "mips64",
        _ => return None,
    };
    Some(name.to_string())
}

fn field_from_option(
    val: Option<String>,
    source: &str,
    method: &str,
    truncated: bool,
) -> Field<String> {
    match val {
        Some(v) if !v.trim().is_empty() => {
            let mut p = Provenance::new(source, method);
            if truncated {
                p = p.with_limit(crate::probe::truncation_limit());
            }
            Field::known(v, crate::model::Level::Lu, p)
        }
        _ => {
            let mut p = Provenance::new(source, method).with_limit("champ absent");
            if truncated {
                p = p.with_limit(crate::probe::truncation_limit());
            }
            Field::unknown(p)
        }
    }
}

#[derive(Clone, Debug)]
struct UnameData {
    sysname: Option<String>,
    nodename: Option<String>,
    release: Option<String>,
    version: Option<String>,
    machine: Option<String>,
}

#[cfg(all(
    target_os = "linux",
    target_env = "gnu",
    target_pointer_width = "64",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
#[repr(C)]
struct UtsName {
    // Linux: 6 champs x 65 octets (UTSNAME_LENGTH=65 sur Linux).
    // Limite ABI: vérifié cible Linux aarch64/x86_64 glibc; non revendiqué hors Linux ciblé.
    sysname: [u8; 65],
    nodename: [u8; 65],
    release: [u8; 65],
    version: [u8; 65],
    machine: [u8; 65],
    domainname: [u8; 65],
}

#[cfg(all(
    target_os = "linux",
    target_env = "gnu",
    target_pointer_width = "64",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
extern "C" {
    fn uname(buf: *mut UtsName) -> std::os::raw::c_int;
}

#[cfg(all(
    target_os = "linux",
    target_env = "gnu",
    target_pointer_width = "64",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
fn cstr_from_buf(buf: &[u8]) -> Option<String> {
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    let s = String::from_utf8_lossy(&buf[..end]).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn target_env_label() -> &'static str {
    if cfg!(target_env = "gnu") {
        "gnu"
    } else if cfg!(target_env = "musl") {
        "musl"
    } else {
        "autre"
    }
}

fn uname_abi_disabled_detail() -> String {
    format!(
        "repli syscall:uname(2) désactivé: garde ABI non satisfaite (requise: linux 64-bit gnu aarch64/x86_64; cible: {}-{}-{}bit-{})",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::mem::size_of::<usize>() * 8,
        target_env_label(),
    )
}

fn uname_syscall(ffi_enabled: bool) -> CallOutcome<UnameData> {
    // Garde ABI stricte (arbitrage Rom: maintien validé sous gardes).
    // Activé uniquement sur Linux 64-bit gnu aarch64/x86_64. musl/bionic/Termux non prouvés => repli INCONNU.
    #[cfg(not(all(
        target_os = "linux",
        target_env = "gnu",
        target_pointer_width = "64",
        any(target_arch = "aarch64", target_arch = "x86_64")
    )))]
    {
        let _ = ffi_enabled;
        CallOutcome::Disabled
    }
    #[cfg(all(
        target_os = "linux",
        target_env = "gnu",
        target_pointer_width = "64",
        any(target_arch = "aarch64", target_arch = "x86_64")
    ))]
    {
        if !ffi_enabled {
            return CallOutcome::Disabled;
        }
        // JUSTIFICATION UNSAFE (écrite, lot 1-bis point 1/7) — maintien validé sous gardes ABI strictes (Rom).
        // But: repli quand /proc/sys/kernel/* est illisible (cas observé en PRoot), sans sous-processus.
        // Alternative sûre: aucune API std; /proc tenté en premier.
        // Périmètre: 1 appel uname(2), buffer local valide, aucune écriture hors buffer.
        // ABI: struct utsname Linux 6x65 octets (UTSNAME_LENGTH=65), ABI noyau Linux.
        // Layout: 6 champs fixes de 65 octets (sysname,nodename,release,version,machine,domainname).
        // Garde target_env="gnu" : musl/bionic/Termux non qualifiés (pas de test compilé musl ici) => INCONNU.
        // Offsets assertés uniquement pour les champs utilisés par ce module.
        const _: () = assert!(std::mem::size_of::<UtsName>() == 390);
        const _: () = assert!(core::mem::offset_of!(UtsName, sysname) == 0);
        const _: () = assert!(core::mem::offset_of!(UtsName, nodename) == 65);
        const _: () = assert!(core::mem::offset_of!(UtsName, release) == 130);
        const _: () = assert!(core::mem::offset_of!(UtsName, version) == 195);
        const _: () = assert!(core::mem::offset_of!(UtsName, machine) == 260);
        let mut buf: UtsName = unsafe { std::mem::zeroed() };
        let rc = unsafe { uname(&mut buf as *mut UtsName) };
        if rc != 0 {
            return CallOutcome::Failed;
        }
        CallOutcome::Value(UnameData {
            sysname: cstr_from_buf(&buf.sysname),
            nodename: cstr_from_buf(&buf.nodename),
            release: cstr_from_buf(&buf.release),
            version: cstr_from_buf(&buf.version),
            machine: cstr_from_buf(&buf.machine),
        })
    }
}

pub fn uname_hostname_fallback(ffi_enabled: bool) -> CallOutcome<String> {
    match uname_syscall(ffi_enabled) {
        CallOutcome::Value(u) => match u.nodename {
            Some(name) if !name.is_empty() => CallOutcome::Value(name),
            _ => CallOutcome::Failed,
        },
        CallOutcome::Disabled => CallOutcome::Disabled,
        CallOutcome::Failed => CallOutcome::Failed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn elf_aarch64() {
        // minimal ELF64 LE header with e_machine=183
        let mut b = vec![0u8; 64];
        b[0..4].copy_from_slice(b"\x7fELF");
        b[4] = 2;
        b[5] = 1; // 64-bit LE
        b[18] = 183;
        b[19] = 0;
        assert_eq!(arch_from_elf(&b).as_deref(), Some("aarch64"));
    }
    #[test]
    fn elf_x86_64() {
        let mut b = vec![0u8; 64];
        b[0..4].copy_from_slice(b"\x7fELF");
        b[4] = 2;
        b[5] = 1;
        b[18] = 62;
        b[19] = 0;
        assert_eq!(arch_from_elf(&b).as_deref(), Some("x86_64"));
    }

    fn elf_header(class: u8, data: u8, machine: u16) -> Vec<u8> {
        let mut b = vec![0u8; 64];
        b[0..4].copy_from_slice(b"\x7fELF");
        b[4] = class;
        b[5] = data;
        let m = if data == 2 {
            machine.to_be_bytes()
        } else {
            machine.to_le_bytes()
        };
        b[18] = m[0];
        b[19] = m[1];
        b
    }

    #[test]
    fn elf_machine_uses_class_endianness_and_correct_ppc() {
        assert_eq!(
            arch_from_elf(&elf_header(2, 1, 21)).as_deref(),
            Some("powerpc64le")
        );
        assert_eq!(
            arch_from_elf(&elf_header(2, 2, 21)).as_deref(),
            Some("powerpc64")
        );
        assert_eq!(
            arch_from_elf(&elf_header(1, 2, 20)).as_deref(),
            Some("powerpc")
        );
        assert_eq!(
            arch_from_elf(&elf_header(1, 1, 8)).as_deref(),
            Some("mipsel")
        );
        assert_eq!(
            arch_from_elf(&elf_header(2, 2, 22)).as_deref(),
            Some("s390x")
        );
        assert_eq!(
            arch_from_elf(&elf_header(1, 1, 243)).as_deref(),
            Some("riscv32")
        );
        // Classe incohérente ou invalide, endianness invalide : refusées.
        assert_eq!(arch_from_elf(&elf_header(2, 1, 40)), None);
        assert_eq!(arch_from_elf(&elf_header(1, 1, 62)), None);
        assert_eq!(arch_from_elf(&elf_header(3, 1, 62)), None);
        assert_eq!(arch_from_elf(&elf_header(2, 3, 62)), None);
    }
}
