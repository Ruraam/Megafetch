// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Field, Provenance};
use crate::probe::{parse_os_release, read_to_string, read_to_string_trim, Context};
use crate::report::{KernelInfo, SystemInfo};

pub fn collect_system(ctx: &Context) -> SystemInfo {
    let os_release_path = ctx.roots.etc.join("os-release");
    let content = read_to_string(&os_release_path)
        .or_else(|_| read_to_string(&ctx.roots.usr_lib_os_release()));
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
        Err(e) => Field::unknown(
            Provenance::new(
                proc.join("sys/kernel/ostype")
                    .to_string_lossy()
                    .into_owned(),
                "lecture procfs",
            )
            .with_limit(e),
        ),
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
        Err(e) => Field::unknown(
            Provenance::new(
                proc.join("sys/kernel/osrelease")
                    .to_string_lossy()
                    .into_owned(),
                "lecture procfs",
            )
            .with_limit(e),
        ),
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
        Err(e) => Field::unknown(
            Provenance::new(
                proc.join("sys/kernel/version")
                    .to_string_lossy()
                    .into_owned(),
                "lecture procfs",
            )
            .with_limit(e),
        ),
    };

    let arch = detect_arch(ctx);

    KernelInfo {
        name,
        release,
        version: kversion,
        architecture: arch,
    }
}

fn detect_arch(ctx: &Context) -> Field<String> {
    // Prefer reading ELF header of /proc/self/exe (no subprocess, no unsafe).
    let exe = ctx.roots.proc.join("self/exe");
    if let Ok(bytes) = std::fs::read(&exe) {
        if let Some(arch) = arch_from_elf(&bytes) {
            return Field::known(
                arch,
                crate::model::Level::Lu,
                Provenance::new(
                    exe.to_string_lossy().into_owned(),
                    "lecture en-tête ELF e_machine",
                )
                .with_limit("architecture du binaire courant, pas forcément celle du noyau hôte"),
            );
        }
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

// helper trait-like access
trait RootsExt {
    fn usr_lib_os_release(&self) -> std::path::PathBuf;
}
impl RootsExt for crate::probe::Roots {
    fn usr_lib_os_release(&self) -> std::path::PathBuf {
        // /usr/lib/os-release relative to root
        self.root.join("usr/lib/os-release")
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
}
