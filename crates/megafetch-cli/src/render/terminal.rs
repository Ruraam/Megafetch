// SPDX-License-Identifier: GPL-3.0-only

use megafetch_core::model::Field;
use megafetch_core::redact::{is_allowed, RedactedReport};
use megafetch_core::report::field_names as F;
use std::env;

pub fn render(rr: &RedactedReport) -> String {
    let report = rr.report();
    let allowlist = rr.allowlist();
    let mut out = String::new();
    let color = use_color();
    let (b, d, r) = if color {
        ("\x1b[1m", "\x1b[2m", "\x1b[0m")
    } else {
        ("", "", "")
    };

    if is_allowed(allowlist, F::ENVELOPE) {
        pushln(
            &mut out,
            &format!(
                "{b}MegaFetch{r}  {}  (schéma {})",
                report.envelope.megafetch_version, report.envelope.schema_version
            ),
        );
        pushln(
            &mut out,
            &format!("{d}Mesuré · Empilé · Garanti · Agent-ready{r}"),
        );
        out.push('\n');
    }

    // Stratigraphie (linéarisé)
    if is_allowed(allowlist, F::GRAPH) {
        pushln(
            &mut out,
            &format!("{b}Stratigraphie{r} (parcours explicite)"),
        );
        for (depth, node) in report.graph.linearized_tree() {
            let indent = "  ".repeat(depth);
            let connector = if depth == 0 { "" } else { "-> " };
            pushln(
                &mut out,
                &format!(
                    "{indent}{connector}[{}] {}  [{}]",
                    node.kind.as_str(),
                    node.label,
                    node.level.as_str()
                ),
            );
        }
        out.push('\n');
    }
    if is_allowed(allowlist, F::DETECTIONS) && !report.detections.is_empty() {
        pushln(
            &mut out,
            &format!("{b}Détections{r} (toutes, sans élection)"),
        );
        for d in &report.detections {
            pushln(
                &mut out,
                &format!(
                    "  - {} [{}] : {}",
                    d.name,
                    d.level.as_str(),
                    d.indices.join("; ")
                ),
            );
        }
        out.push('\n');
    }

    // Fields
    if is_allowed(allowlist, F::SYSTEM_OS_NAME)
        || is_allowed(allowlist, F::SYSTEM_OS_VERSION)
        || is_allowed(allowlist, F::SYSTEM_OS_ID)
    {
        show_str(
            &mut out,
            "Système",
            &report.system.os_name,
            allowlist,
            F::SYSTEM_OS_NAME,
        );
        // show version on same logical line only if present; keep simple
        if is_allowed(allowlist, F::SYSTEM_OS_VERSION) {
            show_str(
                &mut out,
                "Version",
                &report.system.os_version,
                allowlist,
                F::SYSTEM_OS_VERSION,
            );
        }
        if is_allowed(allowlist, F::SYSTEM_OS_ID) {
            show_str(
                &mut out,
                "ID",
                &report.system.os_id,
                allowlist,
                F::SYSTEM_OS_ID,
            );
        }
    }
    if is_allowed(allowlist, F::KERNEL_NAME)
        || is_allowed(allowlist, F::KERNEL_RELEASE)
        || is_allowed(allowlist, F::KERNEL_VERSION)
        || is_allowed(allowlist, F::KERNEL_ARCHITECTURE)
    {
        show_str(
            &mut out,
            "Noyau",
            &report.kernel.name,
            allowlist,
            F::KERNEL_NAME,
        );
        show_str(
            &mut out,
            "Release",
            &report.kernel.release,
            allowlist,
            F::KERNEL_RELEASE,
        );
        show_str(
            &mut out,
            "Version noyau",
            &report.kernel.version,
            allowlist,
            F::KERNEL_VERSION,
        );
        show_str(
            &mut out,
            "Arch",
            &report.kernel.architecture,
            allowlist,
            F::KERNEL_ARCHITECTURE,
        );
    }
    if is_allowed(allowlist, F::CPU_MODEL) {
        show_str(&mut out, "CPU", &report.cpu.model, allowlist, F::CPU_MODEL);
    }
    if is_allowed(allowlist, F::CPU_AFFINITY_ALLOWED_COUNT) {
        show_u32(
            &mut out,
            "Cœurs autorisés (affinité)",
            &report.cpu.affinity_allowed_count,
            allowlist,
            F::CPU_AFFINITY_ALLOWED_COUNT,
        );
    }
    if is_allowed(allowlist, F::CPU_AFFINITY) {
        show_str(
            &mut out,
            "Affinité CPU",
            &report.cpu.affinity,
            allowlist,
            F::CPU_AFFINITY,
        );
    }

    if is_allowed(allowlist, F::MEMORY_TOTAL_KIB) {
        show_mem(
            &mut out,
            "RAM totale",
            &report.memory.total_kib,
            allowlist,
            F::MEMORY_TOTAL_KIB,
        );
    }
    if is_allowed(allowlist, F::MEMORY_AVAILABLE_KIB) {
        show_mem(
            &mut out,
            "RAM dispo",
            &report.memory.available_kib,
            allowlist,
            F::MEMORY_AVAILABLE_KIB,
        );
    }
    if is_allowed(allowlist, F::MEMORY_SCOPE_LIMIT_KIB) {
        show_mem(
            &mut out,
            "Limite dure",
            &report.memory.scope_limit_kib,
            allowlist,
            F::MEMORY_SCOPE_LIMIT_KIB,
        );
    }
    if is_allowed(allowlist, F::MEMORY_SCOPE_LIMIT_SOURCE) {
        show_str(
            &mut out,
            "Source lim. dure",
            &report.memory.scope_limit_source,
            allowlist,
            F::MEMORY_SCOPE_LIMIT_SOURCE,
        );
    }
    if is_allowed(allowlist, F::MEMORY_SOFT_LIMIT_KIB) {
        show_mem(
            &mut out,
            "Limite souple",
            &report.memory.soft_limit_kib,
            allowlist,
            F::MEMORY_SOFT_LIMIT_KIB,
        );
    }
    if is_allowed(allowlist, F::MEMORY_SOFT_LIMIT_SOURCE) {
        show_str(
            &mut out,
            "Source lim. souple",
            &report.memory.soft_limit_source,
            allowlist,
            F::MEMORY_SOFT_LIMIT_SOURCE,
        );
    }

    if is_allowed(allowlist, F::DISK_TOTAL_BYTES) {
        show_bytes(
            &mut out,
            "Disque total",
            &report.disk.total_bytes,
            allowlist,
            F::DISK_TOTAL_BYTES,
        );
    }
    if is_allowed(allowlist, F::DISK_FREE_BYTES) {
        show_bytes(
            &mut out,
            "Disque libre",
            &report.disk.free_bytes,
            allowlist,
            F::DISK_FREE_BYTES,
        );
    }
    if is_allowed(allowlist, F::DISK_SCOPE_PATH) {
        show_str(
            &mut out,
            "Périmètre disque",
            &report.disk.scope_path,
            allowlist,
            F::DISK_SCOPE_PATH,
        );
    }
    if is_allowed(allowlist, F::DISK_SOURCE) {
        show_str(
            &mut out,
            "Source disque",
            &report.disk.source,
            allowlist,
            F::DISK_SOURCE,
        );
    }

    if is_allowed(allowlist, F::UPTIME_SECONDS) {
        show_u64(
            &mut out,
            "Uptime (s)",
            &report.uptime.seconds,
            allowlist,
            F::UPTIME_SECONDS,
        );
    }

    if is_allowed(allowlist, F::CONTEXT_USER) {
        show_str(
            &mut out,
            "Utilisateur",
            &report.context.user,
            allowlist,
            F::CONTEXT_USER,
        );
    }
    if is_allowed(allowlist, F::CONTEXT_HOSTNAME) {
        show_str(
            &mut out,
            "Hostname",
            &report.context.hostname,
            allowlist,
            F::CONTEXT_HOSTNAME,
        );
    }
    if is_allowed(allowlist, F::CONTEXT_SHELL) {
        show_str(
            &mut out,
            "Shell",
            &report.context.shell,
            allowlist,
            F::CONTEXT_SHELL,
        );
    }
    if is_allowed(allowlist, F::CONTEXT_TERMINAL_TYPE) {
        show_str(
            &mut out,
            "Terminal (type)",
            &report.context.terminal_type,
            allowlist,
            F::CONTEXT_TERMINAL_TYPE,
        );
    }
    if is_allowed(allowlist, F::CONTEXT_TTY_PATH) {
        show_str(
            &mut out,
            "TTY",
            &report.context.tty_path,
            allowlist,
            F::CONTEXT_TTY_PATH,
        );
    }

    // Conflicts
    if is_allowed(allowlist, F::CONFLICTS) && !report.conflicts.is_empty() {
        out.push('\n');
        pushln(&mut out, &format!("{b}Conflits{r} (non arbitrés)"));
        for c in &report.conflicts {
            pushln(&mut out, &format!("  ! {} : {}", c.field, c.note));
            for cand in &c.candidates {
                pushln(
                    &mut out,
                    &format!(
                        "    - [{}] {} (source: {}, méthode: {})",
                        cand.level.as_str(),
                        cand.value,
                        cand.source,
                        cand.method
                    ),
                );
            }
        }
    }

    // Visibility boundary
    if is_allowed(allowlist, F::VISIBILITY_BOUNDARY) {
        out.push('\n');
        pushln(
            &mut out,
            &format!("{b}Frontière{r}: {}", report.visibility_boundary.label),
        );
        pushln(
            &mut out,
            &format!("  {d}{}{r}", report.visibility_boundary.reason),
        );
    }

    // Sobriety
    if is_allowed(allowlist, F::SOBRIETY) {
        out.push('\n');
        pushln(&mut out, &format!("{b}Autosobriété{r}"));
        pushln(
            &mut out,
            &format!("  collecte: {} us", report.sobriety.collect_time_us),
        );
        match report.sobriety.render_time_us {
            Some(v) => pushln(&mut out, &format!("  rendu: {} us", v)),
            None => pushln(&mut out, "  rendu: INCONNU (non mesuré)"),
        }
        pushln(
            &mut out,
            &format!("  sous-processus: {}", report.sobriety.subprocess_count),
        );
        match report.sobriety.rss_kib {
            Some(v) => pushln(&mut out, &format!("  rss (VmRSS): {} KiB", v)),
            None => pushln(&mut out, "  rss (VmRSS): INCONNU"),
        }
        match report.sobriety.rss_hwm_kib {
            Some(v) => pushln(&mut out, &format!("  pic rss (VmHWM): {} KiB", v)),
            None => pushln(&mut out, "  pic rss (VmHWM): INCONNU"),
        }
        match report.sobriety.binary_bytes {
            Some(v) => pushln(&mut out, &format!("  binaire: {} octets", v)),
            None => pushln(&mut out, "  binaire: INCONNU"),
        }
    }

    // Redaction notice : alignée sur la règle de masquage de l'enveloppe,
    // comme l'en-tête version/schéma.
    if is_allowed(allowlist, F::ENVELOPE) && report.envelope.redaction.active {
        out.push('\n');
        pushln(
            &mut out,
            &format!(
                "{d}redaction: active (allowlist fail-closed, {} champs autorisés){r}",
                report.envelope.redaction.allowed_fields.len()
            ),
        );
    }

    out
}

fn use_color() -> bool {
    // Respect NO_COLOR (any presence) and TERM=dumb. No animation.
    if env::var_os("NO_COLOR").is_some() {
        return false;
    }
    match env::var("TERM") {
        Ok(v) if v == "dumb" => return false,
        _ => {}
    }
    // also avoid color when not a tty? can't detect without unsafe; default to no color for sobriety/simplicity.
    false
}

fn pushln(out: &mut String, s: &str) {
    out.push_str(&crate::render::sanitize_text(s));
    out.push('\n');
}

/// Libellé d'état : CONFLIT explicite, jamais INCONNU pour deux valeurs connues.
fn state_label(state: megafetch_core::model::FieldState) -> &'static str {
    match state {
        megafetch_core::model::FieldState::Known => "",
        megafetch_core::model::FieldState::Unknown => "INCONNU",
        megafetch_core::model::FieldState::Conflict => "CONFLIT",
    }
}

fn show_str(
    out: &mut String,
    label: &str,
    f: &Field<String>,
    allow: Option<&[String]>,
    name: &str,
) {
    if !is_allowed(allow, name) {
        return;
    }
    match &f.value {
        Some(v) => pushln(
            out,
            &format!(
                "{:<16} {}  [{}]",
                format!("{}:", label),
                v,
                f.level.as_str()
            ),
        ),
        None => pushln(
            out,
            &format!(
                "{:<16} {}  [{}]  {}",
                format!("{}:", label),
                state_label(f.state),
                f.level.as_str(),
                limit_hint(f)
            ),
        ),
    }
}
fn show_u32(out: &mut String, label: &str, f: &Field<u32>, allow: Option<&[String]>, name: &str) {
    if !is_allowed(allow, name) {
        return;
    }
    match f.value {
        Some(v) => pushln(
            out,
            &format!(
                "{:<16} {}  [{}]",
                format!("{}:", label),
                v,
                f.level.as_str()
            ),
        ),
        None => pushln(
            out,
            &format!(
                "{:<16} {}  [{}]  {}",
                format!("{}:", label),
                state_label(f.state),
                f.level.as_str(),
                limit_hint_u32(f)
            ),
        ),
    }
}
fn show_u64(out: &mut String, label: &str, f: &Field<u64>, allow: Option<&[String]>, name: &str) {
    if !is_allowed(allow, name) {
        return;
    }
    match f.value {
        Some(v) => pushln(
            out,
            &format!(
                "{:<16} {}  [{}]",
                format!("{}:", label),
                v,
                f.level.as_str()
            ),
        ),
        None => pushln(
            out,
            &format!(
                "{:<16} {}  [{}]  {}",
                format!("{}:", label),
                state_label(f.state),
                f.level.as_str(),
                limit_hint_u64(f)
            ),
        ),
    }
}
fn show_mem(out: &mut String, label: &str, f: &Field<u64>, allow: Option<&[String]>, name: &str) {
    if !is_allowed(allow, name) {
        return;
    }
    match f.value {
        Some(kib) => {
            let mib = kib as f64 / 1024.0;
            pushln(
                out,
                &format!(
                    "{:<16} {:.1} MiB ({} KiB)  [{}]",
                    format!("{}:", label),
                    mib,
                    kib,
                    f.level.as_str()
                ),
            );
        }
        None => pushln(
            out,
            &format!(
                "{:<16} {}  [{}]  {}",
                format!("{}:", label),
                state_label(f.state),
                f.level.as_str(),
                limit_hint_u64(f)
            ),
        ),
    }
}
fn show_bytes(out: &mut String, label: &str, f: &Field<u64>, allow: Option<&[String]>, name: &str) {
    if !is_allowed(allow, name) {
        return;
    }
    match f.value {
        Some(b) => {
            let gib = b as f64 / (1024.0 * 1024.0 * 1024.0);
            pushln(
                out,
                &format!(
                    "{:<16} {:.2} GiB ({} B)  [{}]",
                    format!("{}:", label),
                    gib,
                    b,
                    f.level.as_str()
                ),
            );
        }
        None => pushln(
            out,
            &format!(
                "{:<16} {}  [{}]  {}",
                format!("{}:", label),
                state_label(f.state),
                f.level.as_str(),
                limit_hint_u64(f)
            ),
        ),
    }
}

fn limit_hint(f: &Field<String>) -> String {
    f.provenance.limits.first().cloned().unwrap_or_default()
}
fn limit_hint_u32(f: &Field<u32>) -> String {
    f.provenance.limits.first().cloned().unwrap_or_default()
}
fn limit_hint_u64(f: &Field<u64>) -> String {
    f.provenance.limits.first().cloned().unwrap_or_default()
}
