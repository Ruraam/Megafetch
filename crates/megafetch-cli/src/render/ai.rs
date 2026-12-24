// SPDX-License-Identifier: GPL-3.0-only

use megafetch_core::model::Field;
use megafetch_core::redact::{is_allowed, RedactedReport};
use megafetch_core::report::field_names as F;

pub fn render(rr: &RedactedReport, budget: usize) -> String {
    let report = rr.report();
    let allowlist = rr.allowlist();
    let mut lines: Vec<String> = Vec::new();
    if is_allowed(allowlist, F::ENVELOPE) {
        lines.push(format!(
            "megafetch schema={} v={}",
            report.envelope.schema_version, report.envelope.megafetch_version
        ));
    }

    // strat path
    if is_allowed(allowlist, F::GRAPH) {
        let path = report.graph.linearized_tree();
        let names: Vec<String> = path
            .iter()
            .map(|(d, n)| format!("{}{}:{}", "  ".repeat(*d), n.kind.as_str(), n.label))
            .collect();
        lines.push(format!("strat=\n{}", names.join("\n")));
    }
    if is_allowed(allowlist, F::DETECTIONS) && !report.detections.is_empty() {
        let dets: Vec<String> = report
            .detections
            .iter()
            .map(|d| format!("{}[{}]", d.name, d.level.as_str()))
            .collect();
        lines.push(format!("detections={}", dets.join(",")));
    }

    // clé AI historique conservée: system.os (= system.os_name)
    push_str(
        &mut lines,
        "system.os",
        &report.system.os_name,
        allowlist,
        F::SYSTEM_OS_NAME,
    );
    push_str(
        &mut lines,
        "system.os_version",
        &report.system.os_version,
        allowlist,
        F::SYSTEM_OS_VERSION,
    );
    push_str(
        &mut lines,
        "system.os_id",
        &report.system.os_id,
        allowlist,
        F::SYSTEM_OS_ID,
    );
    push_str(
        &mut lines,
        "kernel.name",
        &report.kernel.name,
        allowlist,
        F::KERNEL_NAME,
    );
    push_str(
        &mut lines,
        "kernel.release",
        &report.kernel.release,
        allowlist,
        F::KERNEL_RELEASE,
    );
    push_str(
        &mut lines,
        "kernel.arch",
        &report.kernel.architecture,
        allowlist,
        F::KERNEL_ARCHITECTURE,
    );
    // alias schéma: kernel.architecture ; clé AI conservée: kernel.arch
    push_str(
        &mut lines,
        "kernel.version",
        &report.kernel.version,
        allowlist,
        F::KERNEL_VERSION,
    );
    push_str(
        &mut lines,
        "cpu.model",
        &report.cpu.model,
        allowlist,
        F::CPU_MODEL,
    );
    push_u32(
        &mut lines,
        "cpu.affinity_allowed_count",
        &report.cpu.affinity_allowed_count,
        allowlist,
        F::CPU_AFFINITY_ALLOWED_COUNT,
    );
    push_str(
        &mut lines,
        "cpu.affinity",
        &report.cpu.affinity,
        allowlist,
        F::CPU_AFFINITY,
    );
    push_u64(
        &mut lines,
        "mem.total_kib",
        &report.memory.total_kib,
        allowlist,
        F::MEMORY_TOTAL_KIB,
    );
    push_u64(
        &mut lines,
        "mem.available_kib",
        &report.memory.available_kib,
        allowlist,
        F::MEMORY_AVAILABLE_KIB,
    );
    push_u64(
        &mut lines,
        "mem.scope_limit_kib",
        &report.memory.scope_limit_kib,
        allowlist,
        F::MEMORY_SCOPE_LIMIT_KIB,
    );
    push_u64(
        &mut lines,
        "mem.soft_limit_kib",
        &report.memory.soft_limit_kib,
        allowlist,
        F::MEMORY_SOFT_LIMIT_KIB,
    );
    push_str(
        &mut lines,
        "mem.scope_limit_source",
        &report.memory.scope_limit_source,
        allowlist,
        F::MEMORY_SCOPE_LIMIT_SOURCE,
    );
    push_str(
        &mut lines,
        "mem.soft_limit_source",
        &report.memory.soft_limit_source,
        allowlist,
        F::MEMORY_SOFT_LIMIT_SOURCE,
    );
    push_u64(
        &mut lines,
        "disk.total_bytes",
        &report.disk.total_bytes,
        allowlist,
        F::DISK_TOTAL_BYTES,
    );
    push_u64(
        &mut lines,
        "disk.free_bytes",
        &report.disk.free_bytes,
        allowlist,
        F::DISK_FREE_BYTES,
    );
    push_str(
        &mut lines,
        "disk.scope_path",
        &report.disk.scope_path,
        allowlist,
        F::DISK_SCOPE_PATH,
    );
    push_str(
        &mut lines,
        "disk.source",
        &report.disk.source,
        allowlist,
        F::DISK_SOURCE,
    );
    push_u64(
        &mut lines,
        "uptime.seconds",
        &report.uptime.seconds,
        allowlist,
        F::UPTIME_SECONDS,
    );
    push_str(
        &mut lines,
        "context.user",
        &report.context.user,
        allowlist,
        F::CONTEXT_USER,
    );
    push_str(
        &mut lines,
        "context.hostname",
        &report.context.hostname,
        allowlist,
        F::CONTEXT_HOSTNAME,
    );
    push_str(
        &mut lines,
        "context.shell",
        &report.context.shell,
        allowlist,
        F::CONTEXT_SHELL,
    );
    push_str(
        &mut lines,
        "context.terminal_type",
        &report.context.terminal_type,
        allowlist,
        F::CONTEXT_TERMINAL_TYPE,
    );
    push_str(
        &mut lines,
        "context.tty_path",
        &report.context.tty_path,
        allowlist,
        F::CONTEXT_TTY_PATH,
    );

    if is_allowed(allowlist, F::CONFLICTS) {
        lines.push(format!("conflicts.count={}", report.conflicts.len()));
        for c in &report.conflicts {
            let vals: Vec<String> = c
                .candidates
                .iter()
                .map(|x| format!("{}[{}]", x.value, x.level.as_str()))
                .collect();
            lines.push(format!("conflict.{}={}", c.field, vals.join("|")));
        }
    }
    if is_allowed(allowlist, F::VISIBILITY_BOUNDARY) {
        lines.push(format!("boundary={}", report.visibility_boundary.label));
    }
    if is_allowed(allowlist, F::SOBRIETY) {
        lines.push(format!(
            "sobriety.collect_time_us={}",
            report.sobriety.collect_time_us
        ));
        lines.push(format!(
            "sobriety.render_time_us={}",
            report
                .sobriety
                .render_time_us
                .map(|v| v.to_string())
                .unwrap_or_else(|| "INCONNU".into())
        ));
        lines.push(format!(
            "sobriety.subprocess_count={}",
            report.sobriety.subprocess_count
        ));
        lines.push(format!(
            "sobriety.rss_kib={}",
            report
                .sobriety
                .rss_kib
                .map(|v| v.to_string())
                .unwrap_or_else(|| "INCONNU".into())
        ));
        lines.push(format!(
            "sobriety.rss_hwm_kib={}",
            report
                .sobriety
                .rss_hwm_kib
                .map(|v| v.to_string())
                .unwrap_or_else(|| "INCONNU".into())
        ));
        lines.push(format!(
            "sobriety.binary_bytes={}",
            report
                .sobriety
                .binary_bytes
                .map(|v| v.to_string())
                .unwrap_or_else(|| "INCONNU".into())
        ));
    }
    if is_allowed(allowlist, F::ENVELOPE) && report.envelope.redaction.active {
        lines.push(format!(
            "redaction=allowlist-fail-closed count={}",
            report.envelope.redaction.allowed_fields.len()
        ));
    }

    // Bound to budget bytes.
    let mut out = String::new();
    let marker = "[TRONQUÉ: budget atteint]\n";
    let mut truncated = false;
    for line in &lines {
        let line = crate::render::sanitize_text(line);
        let needed = line.len() + 1; // +\n
        if out.len() + needed > budget {
            truncated = true;
            break;
        }
        out.push_str(&line);
        out.push('\n');
    }
    if truncated {
        // Toujours signaler la troncature quand elle a lieu.
        // Réserver de la place pour le marqueur (sur frontière UTF-8).
        if out.len() + marker.len() > budget {
            let target = budget.saturating_sub(marker.len());
            let mut end = target.min(out.len());
            while end > 0 && !out.is_char_boundary(end) {
                end -= 1;
            }
            out.truncate(end);
        }
        let remaining = budget.saturating_sub(out.len());
        let mut end = remaining.min(marker.len());
        while end > 0 && !marker.is_char_boundary(end) {
            end -= 1;
        }
        if end > 0 {
            out.push_str(&marker[..end]);
        }
        // Si budget trop petit pour le marqueur, on garde un préfixe sûr du marqueur.
        if out.is_empty() && budget > 0 {
            let mut end = budget.min(marker.len());
            while end > 0 && !marker.is_char_boundary(end) {
                end -= 1;
            }
            out.push_str(&marker[..end]);
        }
    }
    if out.len() > budget {
        let mut end = budget;
        while end > 0 && !out.is_char_boundary(end) {
            end -= 1;
        }
        out.truncate(end);
    }
    out
}

fn push_str(
    lines: &mut Vec<String>,
    key: &str,
    f: &Field<String>,
    allow: Option<&[String]>,
    name: &str,
) {
    if !is_allowed(allow, name) {
        return;
    }
    match &f.value {
        Some(v) => lines.push(format!("{key}={v} [{}]", f.level.as_str())),
        None => lines.push(format!(
            "{key}={} [{}]",
            match f.state {
                megafetch_core::model::FieldState::Conflict => "CONFLIT",
                _ => "INCONNU",
            },
            f.level.as_str()
        )),
    }
}
fn push_u32(
    lines: &mut Vec<String>,
    key: &str,
    f: &Field<u32>,
    allow: Option<&[String]>,
    name: &str,
) {
    if !is_allowed(allow, name) {
        return;
    }
    match f.value {
        Some(v) => lines.push(format!("{key}={v} [{}]", f.level.as_str())),
        None => lines.push(format!(
            "{key}={} [{}]",
            match f.state {
                megafetch_core::model::FieldState::Conflict => "CONFLIT",
                _ => "INCONNU",
            },
            f.level.as_str()
        )),
    }
}
fn push_u64(
    lines: &mut Vec<String>,
    key: &str,
    f: &Field<u64>,
    allow: Option<&[String]>,
    name: &str,
) {
    if !is_allowed(allow, name) {
        return;
    }
    match f.value {
        Some(v) => lines.push(format!("{key}={v} [{}]", f.level.as_str())),
        None => lines.push(format!(
            "{key}={} [{}]",
            match f.state {
                megafetch_core::model::FieldState::Conflict => "CONFLIT",
                _ => "INCONNU",
            },
            f.level.as_str()
        )),
    }
}
