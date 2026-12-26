// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Field, Level, ProbeState, Provenance};
use crate::probe::{CallOutcome, Context, ProbeLog, PROBE_STATVFS_DISK};
use crate::report::DiskInfo;
use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;

pub fn collect(ctx: &Context, probes: &mut ProbeLog) -> DiskInfo {
    // cwd en échec = INCONNU motivé, jamais "/" en LU.
    // Contrat statvfs-disk : le préalable cwd est résolu avant toute évaluation
    // de statvfs(3). Si getcwd échoue, aucun appel statvfs n'est tenté et la
    // sonde statvfs-disk n'est pas inscrite dans l'inventaire (ne pas inventer
    // une tentative qui n'a pas eu lieu).
    if let Some(err) = &ctx.cwd_error {
        let p = Provenance::new("syscall:getcwd", "répertoire courant du processus")
            .with_limit(err.clone());
        return DiskInfo {
            scope_path: Field::unknown(p.clone()),
            total_bytes: Field::unknown(p.clone()),
            free_bytes: Field::unknown(p.clone()),
            source: Field::unknown(p),
        };
    }
    let path = ctx.cwd.clone();
    let path_str = path.to_string_lossy().into_owned();
    let source = format!("statvfs:{}", path_str);
    let cwd_prov = Provenance::new(
        format!("syscall:getcwd -> {path_str}"),
        "répertoire courant du processus (std::env::current_dir)",
    );

    match statvfs_bytes(&path, ctx.caps.ffi_statvfs) {
        CallOutcome::Value((total, free)) => {
            probes.record(
                PROBE_STATVFS_DISK,
                ProbeState::Used,
                "appel statvfs(3) sur le répertoire courant",
            );
            DiskInfo {
                scope_path: Field::known(path_str, Level::Lu, cwd_prov.clone()),
                total_bytes: Field::known(
                    total,
                    Level::Mesure,
                    Provenance::new(
                        &source,
                        "appel statvfs (taille totale du système de fichiers du périmètre courant)",
                    ),
                ),
                free_bytes: Field::known(
                    free,
                    Level::Mesure,
                    Provenance::new(
                        &source,
                        "appel statvfs (espace disponible pour l'utilisateur courant, f_bavail)",
                    ),
                ),
                source: Field::known(
                    "statvfs".into(),
                    Level::Lu,
                    Provenance::new(&source, "appel système statvfs"),
                ),
            }
        }
        outcome => {
            let (reason, probe_state, probe_detail) = match outcome {
                CallOutcome::Disabled => (
                    "FFI statvfs désactivé: ABI non prouvée (gardes: linux 64-bit aarch64/x86_64 uniquement; bionic/Termux non prouvé)".to_string(),
                    ProbeState::Disabled,
                    "garde ABI: statvfs(3) non appelée (Linux 64-bit aarch64/x86_64 requis; bionic/Termux non prouvé)".to_string(),
                ),
                CallOutcome::Failed => (
                    "statvfs a échoué ou chemin invalide".to_string(),
                    ProbeState::Unreadable,
                    "appel statvfs(3) tenté mais en échec ou chemin invalide".to_string(),
                ),
                CallOutcome::Value(_) => unreachable!("cas Value traité ci-dessus"),
            };
            probes.record(PROBE_STATVFS_DISK, probe_state, probe_detail);
            DiskInfo {
                scope_path: Field::known(path_str, Level::Lu, cwd_prov.clone()),
                total_bytes: Field::unknown(
                    Provenance::new(&source, "appel statvfs").with_limit(reason.clone()),
                ),
                free_bytes: Field::unknown(
                    Provenance::new(&source, "appel statvfs").with_limit(reason.clone()),
                ),
                source: Field::unknown(
                    Provenance::new(&source, "appel statvfs").with_limit(reason),
                ),
            }
        }
    }
}

#[cfg(all(
    target_os = "linux",
    target_pointer_width = "64",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
#[repr(C)]
struct Statvfs {
    f_bsize: libc_ulong,
    f_frsize: libc_ulong,
    f_blocks: libc_u64,
    f_bfree: libc_u64,
    f_bavail: libc_u64,
    f_files: libc_u64,
    f_ffree: libc_u64,
    f_favail: libc_u64,
    f_fsid: libc_ulong,
    f_flag: libc_ulong,
    f_namemax: libc_ulong,
    __f_spare: [i32; 6],
}

#[cfg(all(
    target_os = "linux",
    target_pointer_width = "64",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
#[allow(non_camel_case_types)]
type libc_ulong = ::std::os::raw::c_ulong;
#[cfg(all(
    target_os = "linux",
    target_pointer_width = "64",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
#[allow(non_camel_case_types)]
type libc_u64 = u64;

#[cfg(all(
    target_os = "linux",
    target_pointer_width = "64",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
extern "C" {
    fn statvfs(path: *const ::std::os::raw::c_char, buf: *mut Statvfs) -> ::std::os::raw::c_int;
}

fn statvfs_bytes(path: &std::path::Path, ffi_enabled: bool) -> CallOutcome<(u64, u64)> {
    #[cfg(not(all(
        target_os = "linux",
        target_pointer_width = "64",
        any(target_arch = "aarch64", target_arch = "x86_64")
    )))]
    {
        let _ = (path, ffi_enabled);
        return CallOutcome::Disabled;
    }
    #[cfg(all(
        target_os = "linux",
        target_pointer_width = "64",
        any(target_arch = "aarch64", target_arch = "x86_64")
    ))]
    {
        if !ffi_enabled {
            return CallOutcome::Disabled;
        }
        // JUSTIFICATION UNSAFE (écrite) — maintien validé sous gardes ABI strictes (Rom, lot 1-ter).
        // But : taille/espace libre du FS du périmètre courant sans sous-processus.
        // Alternative sûre : aucune API std stable; /proc ne fournit pas ces tailles.
        // Périmètre : 1 appel FFI statvfs(3), pointeurs valides (CString NUL-terminé, buffer local).
        // ABI : struct statvfs Linux 64-bit aarch64/x86_64 (c_ulong 8 octets) ; bionic/Termux non prouvé => désactivé.
        const _: () = assert!(std::mem::size_of::<Statvfs>() == 112);
        let c = match CString::new(path.as_os_str().as_bytes()) {
            Ok(c) => c,
            Err(_) => return CallOutcome::Failed,
        };
        let mut buf: Statvfs = unsafe { std::mem::zeroed() };
        let rc = unsafe { statvfs(c.as_ptr(), &mut buf as *mut Statvfs) };
        if rc != 0 {
            return CallOutcome::Failed;
        }
        let frsize = if buf.f_frsize == 0 {
            buf.f_bsize as u64
        } else {
            buf.f_frsize as u64
        };
        let total = (buf.f_blocks as u64).saturating_mul(frsize);
        let free = (buf.f_bavail as u64).saturating_mul(frsize);
        CallOutcome::Value((total, free))
    }
}
