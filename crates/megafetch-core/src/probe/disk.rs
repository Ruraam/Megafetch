// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Field, Level, Provenance};
use crate::probe::Context;
use crate::report::DiskInfo;
use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;

pub fn collect(ctx: &Context) -> DiskInfo {
    let path = ctx.cwd.clone();
    let path_str = path.to_string_lossy().into_owned();
    let source = format!("statvfs:{}", path_str);

    match statvfs_bytes(&path) {
        Some((total, free)) => DiskInfo {
            scope_path: Field::known(
                path_str,
                Level::Lu,
                Provenance::new("proc/self/cwd", "répertoire courant du processus"),
            ),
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
        },
        None => DiskInfo {
            scope_path: Field::known(
                path_str,
                Level::Lu,
                Provenance::new("proc/self/cwd", "répertoire courant du processus"),
            ),
            total_bytes: Field::unknown(
                Provenance::new(&source, "appel statvfs")
                    .with_limit("statvfs indisponible ou chemin invalide"),
            ),
            free_bytes: Field::unknown(
                Provenance::new(&source, "appel statvfs")
                    .with_limit("statvfs indisponible ou chemin invalide"),
            ),
            source: Field::unknown(
                Provenance::new(&source, "appel statvfs")
                    .with_limit("statvfs indisponible ou chemin invalide"),
            ),
        },
    }
}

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

// Use target-appropriate C types without external libc crate.
// On Linux glibc/musl, unsigned long is usize-sized on both aarch64/x86_64.
#[allow(non_camel_case_types)]
type libc_ulong = ::std::os::raw::c_ulong;
#[allow(non_camel_case_types)]
type libc_u64 = u64;

extern "C" {
    fn statvfs(path: *const ::std::os::raw::c_char, buf: *mut Statvfs) -> ::std::os::raw::c_int;
}

fn statvfs_bytes(path: &std::path::Path) -> Option<(u64, u64)> {
    let c = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut buf: Statvfs = unsafe { std::mem::zeroed() };
    // JUSTIFICATION UNSAFE (préalable, écrite) :
    // - But : obtenir la taille/espace libre du FS du périmètre courant sans sous-processus.
    // - Alternative sans unsafe : aucune API std stable; /proc ne fournit pas ces tailles.
    // - Périmètre : 1 appel FFI statvfs(3), pointeurs valides (CString NUL-terminé, buffer local).
    // - Risque : faible, ABI libc standard Linux. Mesure : couvert par tests sur système réel.
    let rc = unsafe { statvfs(c.as_ptr(), &mut buf as *mut Statvfs) };
    if rc != 0 {
        return None;
    }
    let frsize = if buf.f_frsize == 0 {
        buf.f_bsize as u64
    } else {
        buf.f_frsize as u64
    };
    let total = (buf.f_blocks as u64).saturating_mul(frsize);
    let free = (buf.f_bavail as u64).saturating_mul(frsize);
    Some((total, free))
}
