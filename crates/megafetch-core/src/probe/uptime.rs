// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Field, Level, Provenance};
use crate::probe::{read_to_string_meta, truncation_limit, Context};
use crate::report::UptimeInfo;

pub fn collect(ctx: &Context) -> UptimeInfo {
    let path = ctx.roots.proc.join("uptime");
    match read_to_string_meta(&path) {
        Ok(rt) => {
            let first = rt.text.split_whitespace().next().unwrap_or("");
            match first.parse::<f64>() {
                Ok(secs) if secs.is_finite() && secs >= 0.0 => {
                    let mut p = Provenance::new(
                        path.to_string_lossy(),
                        "lecture /proc/uptime (premier champ, secondes)",
                    );
                    if rt.truncated {
                        p = p.with_limit(truncation_limit());
                    }
                    UptimeInfo {
                        seconds: Field::known(secs as u64, Level::Lu, p),
                    }
                }
                _ => {
                    let mut p = Provenance::new(path.to_string_lossy(), "lecture /proc/uptime")
                        .with_limit("format inattendu");
                    if rt.truncated {
                        p = p.with_limit(truncation_limit());
                    }
                    UptimeInfo {
                        seconds: Field::unknown(p),
                    }
                }
            }
        }
        Err(e) => UptimeInfo {
            seconds: Field::unknown(
                Provenance::new(path.to_string_lossy(), "lecture /proc/uptime").with_limit(e),
            ),
        },
    }
}
