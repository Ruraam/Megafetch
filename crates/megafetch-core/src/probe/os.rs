// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Field, Provenance};
use crate::probe::{parse_os_release, read_to_string, read_to_string_trim, Context};
use crate::report::{KernelInfo, SystemInfo};

pub fn collect_system(ctx: &Context) -> SystemInfo {
    let os_release_path = ctx.roots.etc.join("os-release");
    let content = read_to_string(&os_release_path)
        .or_else(|_| read_to_string(&ctx.roots.root.join("usr/lib/os-release")));
    match content {
        Ok(text) => {
            let map = parse_os_release(&text);
            let source = os_release_path.to_string_lossy().into_owned();
            let name = map
                .get("PRETTY_NAME")
                .cloned()
                .or_else(|| map.get("NAME").cloned());
            let version = map
                .get("VERSION_ID")
                .cloned()
                .or_else(|| map.get("VERSION").cloned());
            let id = map.get("ID").cloned();
            SystemInfo {
                os_name: field_from_option(name, &source, "lecture os-release PRETTY_NAME/NAME"),
                os_version: field_from_option(
                    version,
                    &source,
                    "lecture os-release VERSION_ID/VERSION",
                ),
                os_id: field_from_option(id, &source, "lecture os-release ID"),
            }
        }
        Err(e) => {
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

pub fn collect_kernel(ctx: &Context) -> KernelInfo {
    let proc = &ctx.roots.proc;
    let ostype = read_to_string_trim(&proc.join("sys/kernel/ostype"));
    let osrelease = read_to_string_trim(&proc.join("sys/kernel/osrelease"));
    let version = read_to_string_trim(&proc.join("sys/kernel/version"));

    // Repli syscall uname(2) si procfs refusé (dégradation honnête, cas PRoot observé).
    let uname_fb = if ostype.is_err() || osrelease.is_err() || version.is_err() {
        uname_syscall()
    } else {
        None
    };

    let name = match ostype {
        Ok(v) => Field::known(
            v,
            crate::model::Level::Lu,
            Provenance::new(
                proc.join("sys/kernel/ostype")
                    .to_string_lossy()
                    .into_owned(),
                "lecture procfs",
            ),
        ),
        Err(e) => match uname_fb.as_ref().and_then(|u| u.sysname.clone()) {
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
                Provenance::new(
                    proc.join("sys/kernel/ostype")
                        .to_string_lossy()
                        .into_owned(),
                    "lecture procfs",
                )
                .with_limit(format!("{e}; repli uname(2) indisponible")),
            ),
        },
    };
    let release = match osrelease {
        Ok(v) => Field::known(
            v,
            crate::model::Level::Lu,
            Provenance::new(
                proc.join("sys/kernel/osrelease")
                    .to_string_lossy()
                    .into_owned(),
                "lecture procfs",
            ),
        ),
        Err(e) => match uname_fb.as_ref().and_then(|u| u.release.clone()) {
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
                Provenance::new(
                    proc.join("sys/kernel/osrelease")
                        .to_string_lossy()
                        .into_owned(),
                    "lecture procfs",
                )
                .with_limit(format!("{e}; repli uname(2) indisponible")),
            ),
        },
    };
    let kversion = match version {
        Ok(v) => Field::known(
            v,
            crate::model::Level::Lu,
            Provenance::new(
                proc.join("sys/kernel/version")
                    .to_string_lossy()
                    .into_owned(),
                "lecture procfs",
            ),
        ),
        Err(e) => match uname_fb.as_ref().and_then(|u| u.version.clone()) {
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
                Provenance::new(
                    proc.join("sys/kernel/version")
                        .to_string_lossy()
                        .into_owned(),
                    "lecture procfs",
                )
                .with_limit(format!("{e}; repli uname(2) indisponible")),
            ),
        },
    };

    let arch = detect_arch(ctx, uname_fb.as_ref().and_then(|u| u.machine.clone()));

    KernelInfo {
        name,
        release,
        version: kversion,
        architecture: arch,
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
                        "architecture du binaire courant, pas forcément celle du noyau hôte",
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
    let class = bytes[4]; // 1=32, 2=64
    let data = bytes[5]; // 1=LE, 2=BE
    let e_machine_off = 18usize;
    if bytes.len() < e_machine_off + 2 {
        return None;
    }
    let e_machine = match data {
        1 => u16::from_le_bytes([bytes[e_machine_off], bytes[e_machine_off + 1]]),
        2 => u16::from_be_bytes([bytes[e_machine_off], bytes[e_machine_off + 1]]),
        _ => return None,
    };
    let name = match e_machine {
        3 => "i386",
        40 => "arm",
        62 => "x86_64",
        183 => "aarch64",
        243 => "riscv64",
        20 => "powerpc64",
        21 => "powerpc64le",
        22 => "s390x",
        8 => "mips",
        _ => return None,
    };
    let _ = class; // informative only
    Some(name.to_string())
}

fn field_from_option(val: Option<String>, source: &str, method: &str) -> Field<String> {
    match val {
        Some(v) if !v.is_empty() => {
            Field::known(v, crate::model::Level::Lu, Provenance::new(source, method))
        }
        _ => Field::unknown(Provenance::new(source, method).with_limit("champ absent")),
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
    target_pointer_width = "64",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
extern "C" {
    fn uname(buf: *mut UtsName) -> std::os::raw::c_int;
}

fn cstr_from_buf(buf: &[u8]) -> Option<String> {
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    let s = String::from_utf8_lossy(&buf[..end]).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn uname_syscall() -> Option<UnameData> {
    // Garde ABI stricte (arbitrage Rom: maintien validé sous gardes).
    // Activé uniquement sur Linux 64-bit aarch64/x86_64. Bionic/Termux non prouvé => repli INCONNU.
    #[cfg(not(all(
        target_os = "linux",
        target_pointer_width = "64",
        any(target_arch = "aarch64", target_arch = "x86_64")
    )))]
    {
        return None;
    }
    #[cfg(all(
        target_os = "linux",
        target_pointer_width = "64",
        any(target_arch = "aarch64", target_arch = "x86_64")
    ))]
    {
        // JUSTIFICATION UNSAFE (écrite, lot 1-bis point 1/7) — maintien validé sous gardes ABI strictes (Rom).
        // But: repli quand /proc/sys/kernel/* est illisible (cas observé en PRoot), sans sous-processus.
        // Alternative sûre: aucune API std; /proc tenté en premier.
        // Périmètre: 1 appel uname(2), buffer local valide, aucune écriture hors buffer.
        // ABI: struct utsname Linux 6x65 octets sur Linux glibc/musl aarch64/x86_64.
        //     Bionic/Termux non prouvé = cette branche non activée par analogie (android != linux).
        const _: () = assert!(std::mem::size_of::<UtsName>() == 390);
        let mut buf: UtsName = unsafe { std::mem::zeroed() };
        let rc = unsafe { uname(&mut buf as *mut UtsName) };
        if rc != 0 {
            return None;
        }
        Some(UnameData {
            sysname: cstr_from_buf(&buf.sysname),
            nodename: cstr_from_buf(&buf.nodename),
            release: cstr_from_buf(&buf.release),
            version: cstr_from_buf(&buf.version),
            machine: cstr_from_buf(&buf.machine),
        })
    }
}

pub fn uname_hostname_fallback() -> Option<String> {
    uname_syscall().and_then(|u| u.nodename)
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
}
