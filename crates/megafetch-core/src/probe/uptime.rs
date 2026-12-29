// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Field, Level, ProbeState, Provenance};
use crate::probe::{read_to_string_meta, truncation_limit, Context, ProbeLog, PROBE_PROCFS_UPTIME};
use crate::report::UptimeInfo;

pub fn collect(ctx: &Context, probes: &mut ProbeLog) -> UptimeInfo {
    let path = ctx.roots.proc.join("uptime");
    let (info, state, detail) = match read_to_string_meta(&path) {
        Ok(rt) => {
            let first = rt.text.split_whitespace().next().unwrap_or("");
            let suffix = if rt.truncated { " (tronqué)" } else { "" };
            match parse_uptime_seconds(first) {
                Some(secs) => {
                    let mut p = Provenance::new(
                        path.to_string_lossy(),
                        "lecture /proc/uptime (premier champ, secondes)",
                    );
                    if rt.truncated {
                        p = p.with_limit(truncation_limit());
                    }
                    (
                        UptimeInfo {
                            seconds: Field::known(secs, Level::Lu, p),
                        },
                        ProbeState::Used,
                        format!("{} lu{suffix}; {secs} s", path.display()),
                    )
                }
                None => {
                    let mut p = Provenance::new(path.to_string_lossy(), "lecture /proc/uptime")
                        .with_limit(
                            "format inattendu (secondes décimales non négatives attendues, sans notation scientifique; jamais saturé en u64::MAX)",
                        );
                    if rt.truncated {
                        p = p.with_limit(truncation_limit());
                    }
                    (
                        UptimeInfo {
                            seconds: Field::unknown(p),
                        },
                        ProbeState::Unreadable,
                        format!(
                            "{} lu{suffix}; format inattendu du premier champ",
                            path.display()
                        ),
                    )
                }
            }
        }
        Err(e) => (
            UptimeInfo {
                seconds: Field::unknown(
                    Provenance::new(path.to_string_lossy(), "lecture /proc/uptime")
                        .with_limit(e.clone()),
                ),
            },
            ProbeState::Unreadable,
            format!("{} illisible: {e}", path.display()),
        ),
    };
    probes.record(PROBE_PROCFS_UPTIME, state, detail);
    info
}

/// Parse la partie entière décimale du premier champ de `/proc/uptime`.
/// Refuse la notation scientifique, les signes et tout dépassement de `u64`
/// (aucune saturation silencieuse en `u64::MAX`).
fn parse_uptime_seconds(token: &str) -> Option<u64> {
    let (integer, fraction) = match token.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (token, None),
    };
    if integer.is_empty() || !integer.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if let Some(f) = fraction {
        if f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
    }
    integer.parse::<u64>().ok()
}
