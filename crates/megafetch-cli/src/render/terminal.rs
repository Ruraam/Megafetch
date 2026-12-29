// SPDX-License-Identifier: GPL-3.0-only

use crate::i18n::{Lang, Texts};
use megafetch_core::model::Field;
use megafetch_core::redact::{is_allowed, RedactedReport};
use megafetch_core::report::field_names as F;
use std::io::IsTerminal;

#[derive(Debug, Clone, Copy)]
struct Style {
    enabled: bool,
}

impl Style {
    fn detect() -> Self {
        let no_color = std::env::var("NO_COLOR").ok();
        Self {
            enabled: color_enabled(
                no_color.as_deref(),
                std::env::var("TERM").ok().as_deref(),
                std::io::stdout().is_terminal(),
            ),
        }
    }

    fn bold(&self) -> &'static str {
        if self.enabled {
            "\x1b[1m"
        } else {
            ""
        }
    }
    fn dim(&self) -> &'static str {
        if self.enabled {
            "\x1b[2m"
        } else {
            ""
        }
    }
    fn reset(&self) -> &'static str {
        if self.enabled {
            "\x1b[0m"
        } else {
            ""
        }
    }
}

pub fn render(rr: &RedactedReport) -> String {
    render_with_lang(rr, Lang::detect())
}

pub fn render_with_lang(rr: &RedactedReport, lang: Lang) -> String {
    render_with_options(rr, lang, Style::detect().enabled)
}

/// Politique couleur (convention explicitement documentée):
/// - `NO_COLOR` présent ET non vide => aucun style ANSI.
/// - `NO_COLOR` absent ou vide => couleur autorisée si sortie TTY et `TERM != dumb`.
fn color_enabled(no_color: Option<&str>, term: Option<&str>, is_tty: bool) -> bool {
    if matches!(no_color, Some(v) if !v.is_empty()) {
        return false;
    }
    if matches!(term, Some("dumb")) {
        return false;
    }
    is_tty
}
pub fn render_with_options(rr: &RedactedReport, lang: Lang, color: bool) -> String {
    let t = Texts::new(lang);
    let st = Style { enabled: color };
    let report = rr.report();
    let allowlist = rr.allowlist();
    let mut out = String::new();

    if is_allowed(allowlist, F::ENVELOPE) {
        pushln_styled(
            &mut out,
            st.bold(),
            &format!(
                "MegaFetch  {}  ({} {})",
                report.envelope.megafetch_version,
                match lang {
                    Lang::Fr => "schéma",
                    Lang::En => "schema",
                },
                report.envelope.schema_version
            ),
            st.reset(),
        );
        pushln_styled(&mut out, st.dim(), t.t_tagline(), st.reset());
        out.push('\n');
    }

    // Stratigraphie (linéarisé)
    if is_allowed(allowlist, F::GRAPH) {
        pushln_styled(&mut out, st.bold(), t.t_stratigraphy(), st.reset());
        for (depth, node) in report.graph.linearized_tree() {
            let indent = "  ".repeat(depth);
            let connector = if depth == 0 { "" } else { "-> " };
            pushln(
                &mut out,
                &format!(
                    "{indent}{connector}[{}] {}  [{}]",
                    t.node_kind(node.kind.as_str()),
                    t.node_label(&node.label),
                    t.level(node.level.as_str())
                ),
            );
        }
        out.push('\n');
    }
    if is_allowed(allowlist, F::DETECTIONS) && !report.detections.is_empty() {
        pushln_styled(&mut out, st.bold(), t.t_detections(), st.reset());
        for d in &report.detections {
            pushln(
                &mut out,
                &format!(
                    "  - {} [{}] : {}",
                    t.node_label(&d.name),
                    t.level(d.level.as_str()),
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
            &t,
            t.l_system(),
            &report.system.os_name,
            allowlist,
            F::SYSTEM_OS_NAME,
        );
        if is_allowed(allowlist, F::SYSTEM_OS_VERSION) {
            show_str(
                &mut out,
                &t,
                t.l_version(),
                &report.system.os_version,
                allowlist,
                F::SYSTEM_OS_VERSION,
            );
        }
        if is_allowed(allowlist, F::SYSTEM_OS_ID) {
            show_str(
                &mut out,
                &t,
                t.l_id(),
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
            &t,
            t.l_kernel(),
            &report.kernel.name,
            allowlist,
            F::KERNEL_NAME,
        );
        show_str(
            &mut out,
            &t,
            t.l_release(),
            &report.kernel.release,
            allowlist,
            F::KERNEL_RELEASE,
        );
        show_str(
            &mut out,
            &t,
            t.l_kernel_version(),
            &report.kernel.version,
            allowlist,
            F::KERNEL_VERSION,
        );
        show_str(
            &mut out,
            &t,
            t.l_arch(),
            &report.kernel.architecture,
            allowlist,
            F::KERNEL_ARCHITECTURE,
        );
    }
    if is_allowed(allowlist, F::CPU_MODEL) {
        show_str(
            &mut out,
            &t,
            t.l_cpu(),
            &report.cpu.model,
            allowlist,
            F::CPU_MODEL,
        );
    }
    if is_allowed(allowlist, F::CPU_AFFINITY_ALLOWED_COUNT) {
        show_u32(
            &mut out,
            &t,
            t.l_cpu_affinity_allowed(),
            &report.cpu.affinity_allowed_count,
            allowlist,
            F::CPU_AFFINITY_ALLOWED_COUNT,
        );
    }
    if is_allowed(allowlist, F::CPU_AFFINITY) {
        show_str(
            &mut out,
            &t,
            t.l_cpu_affinity(),
            &report.cpu.affinity,
            allowlist,
            F::CPU_AFFINITY,
        );
    }

    if is_allowed(allowlist, F::MEMORY_TOTAL_KIB) {
        show_mem(
            &mut out,
            &t,
            t.l_ram_total(),
            &report.memory.total_kib,
            allowlist,
            F::MEMORY_TOTAL_KIB,
        );
    }
    if is_allowed(allowlist, F::MEMORY_AVAILABLE_KIB) {
        show_mem(
            &mut out,
            &t,
            t.l_ram_available(),
            &report.memory.available_kib,
            allowlist,
            F::MEMORY_AVAILABLE_KIB,
        );
    }
    if is_allowed(allowlist, F::MEMORY_SCOPE_LIMIT_KIB) {
        show_mem(
            &mut out,
            &t,
            t.l_hard_limit(),
            &report.memory.scope_limit_kib,
            allowlist,
            F::MEMORY_SCOPE_LIMIT_KIB,
        );
    }
    if is_allowed(allowlist, F::MEMORY_SCOPE_LIMIT_SOURCE) {
        show_str(
            &mut out,
            &t,
            t.l_hard_limit_source(),
            &report.memory.scope_limit_source,
            allowlist,
            F::MEMORY_SCOPE_LIMIT_SOURCE,
        );
    }
    if is_allowed(allowlist, F::MEMORY_SOFT_LIMIT_KIB) {
        show_mem(
            &mut out,
            &t,
            t.l_soft_limit(),
            &report.memory.soft_limit_kib,
            allowlist,
            F::MEMORY_SOFT_LIMIT_KIB,
        );
    }
    if is_allowed(allowlist, F::MEMORY_SOFT_LIMIT_SOURCE) {
        show_str(
            &mut out,
            &t,
            t.l_soft_limit_source(),
            &report.memory.soft_limit_source,
            allowlist,
            F::MEMORY_SOFT_LIMIT_SOURCE,
        );
    }

    if is_allowed(allowlist, F::DISK_TOTAL_BYTES) {
        show_bytes(
            &mut out,
            &t,
            t.l_disk_total(),
            &report.disk.total_bytes,
            allowlist,
            F::DISK_TOTAL_BYTES,
        );
    }
    if is_allowed(allowlist, F::DISK_FREE_BYTES) {
        show_bytes(
            &mut out,
            &t,
            t.l_disk_free(),
            &report.disk.free_bytes,
            allowlist,
            F::DISK_FREE_BYTES,
        );
    }
    if is_allowed(allowlist, F::DISK_SCOPE_PATH) {
        show_str(
            &mut out,
            &t,
            t.l_disk_scope(),
            &report.disk.scope_path,
            allowlist,
            F::DISK_SCOPE_PATH,
        );
    }
    if is_allowed(allowlist, F::DISK_SOURCE) {
        show_str(
            &mut out,
            &t,
            t.l_disk_source(),
            &report.disk.source,
            allowlist,
            F::DISK_SOURCE,
        );
    }

    if is_allowed(allowlist, F::UPTIME_SECONDS) {
        show_u64(
            &mut out,
            &t,
            t.l_uptime(),
            &report.uptime.seconds,
            allowlist,
            F::UPTIME_SECONDS,
        );
    }

    if is_allowed(allowlist, F::CONTEXT_USER) {
        show_str(
            &mut out,
            &t,
            t.l_user(),
            &report.context.user,
            allowlist,
            F::CONTEXT_USER,
        );
    }
    if is_allowed(allowlist, F::CONTEXT_HOSTNAME) {
        show_str(
            &mut out,
            &t,
            t.l_hostname(),
            &report.context.hostname,
            allowlist,
            F::CONTEXT_HOSTNAME,
        );
    }
    if is_allowed(allowlist, F::CONTEXT_SHELL) {
        show_str(
            &mut out,
            &t,
            t.l_shell(),
            &report.context.shell,
            allowlist,
            F::CONTEXT_SHELL,
        );
    }
    if is_allowed(allowlist, F::CONTEXT_TERMINAL_TYPE) {
        show_str(
            &mut out,
            &t,
            t.l_terminal_type(),
            &report.context.terminal_type,
            allowlist,
            F::CONTEXT_TERMINAL_TYPE,
        );
    }
    if is_allowed(allowlist, F::CONTEXT_TTY_PATH) {
        show_str(
            &mut out,
            &t,
            t.l_tty(),
            &report.context.tty_path,
            allowlist,
            F::CONTEXT_TTY_PATH,
        );
    }

    // Conflicts
    if is_allowed(allowlist, F::CONFLICTS) && !report.conflicts.is_empty() {
        out.push('\n');
        pushln_styled(&mut out, st.bold(), t.t_conflicts(), st.reset());
        for c in &report.conflicts {
            pushln(&mut out, &format!("  ! {} : {}", c.field, c.note));
            for cand in &c.candidates {
                pushln(
                    &mut out,
                    &format!(
                        "    - [{}] {} (source: {}, méthode: {})",
                        t.level(cand.level.as_str()),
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
        pushln_styled(
            &mut out,
            st.bold(),
            &format!(
                "{}: {}",
                t.t_boundary(),
                t.boundary_label(&report.visibility_boundary.label)
            ),
            st.reset(),
        );
        pushln_styled(
            &mut out,
            st.dim(),
            &format!(
                "  {}",
                t.boundary_reason(&report.visibility_boundary.reason)
            ),
            st.reset(),
        );
    }

    // Sobriety
    if is_allowed(allowlist, F::SOBRIETY) {
        out.push('\n');
        pushln_styled(&mut out, st.bold(), t.t_sobriety(), st.reset());
        pushln(
            &mut out,
            &format!("{}: {} us", t.t_collect(), report.sobriety.collect_time_us),
        );
        match report.sobriety.render_time_us {
            Some(v) => pushln(&mut out, &format!("{}: {} us", t.t_render(), v)),
            None => pushln(
                &mut out,
                &format!("{}: {}", t.t_render(), t.t_not_measured()),
            ),
        }
        pushln(
            &mut out,
            &format!(
                "{}: {}",
                t.t_subprocesses(),
                report.sobriety.subprocess_count
            ),
        );
        match report.sobriety.rss_kib {
            Some(v) => pushln(&mut out, &format!("  rss (VmRSS): {} KiB", v)),
            None => pushln(&mut out, &format!("  rss (VmRSS): {}", t.t_unknown())),
        }
        match report.sobriety.rss_hwm_kib {
            Some(v) => pushln(&mut out, &format!("  pic rss (VmHWM): {} KiB", v)),
            None => pushln(&mut out, &format!("  pic rss (VmHWM): {}", t.t_unknown())),
        }
        match report.sobriety.binary_bytes {
            Some(v) => pushln(
                &mut out,
                &format!("{}: {} {}", t.t_binary(), v, t.t_bytes()),
            ),
            None => pushln(&mut out, &format!("{}: {}", t.t_binary(), t.t_unknown())),
        }
    }

    // Redaction notice : alignée sur la règle de masquage de l'enveloppe,
    // comme l'en-tête version/schéma.
    if is_allowed(allowlist, F::ENVELOPE) && report.envelope.redaction.active {
        out.push('\n');
        pushln_styled(
            &mut out,
            st.dim(),
            &t.t_redaction(report.envelope.redaction.allowed_fields.len()),
            st.reset(),
        );
    }

    out
}

fn pushln(out: &mut String, s: &str) {
    out.push_str(&crate::render::sanitize_text(s));
    out.push('\n');
}

fn pushln_styled(out: &mut String, style_on: &str, s: &str, style_off: &str) {
    out.push_str(style_on);
    out.push_str(&crate::render::sanitize_text(s));
    out.push_str(style_off);
    out.push('\n');
}

/// Libellé d'état : CONFLIT explicite, jamais INCONNU pour deux valeurs connues.
fn state_label(state: megafetch_core::model::FieldState, t: &Texts) -> &'static str {
    match state {
        megafetch_core::model::FieldState::Known => "",
        megafetch_core::model::FieldState::Unknown => t.t_unknown(),
        megafetch_core::model::FieldState::Conflict => t.t_conflict(),
    }
}

fn show_str(
    out: &mut String,
    t: &Texts,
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
                t.level(f.level.as_str())
            ),
        ),
        None => pushln(
            out,
            &format!(
                "{:<16} {}  [{}]  {}",
                format!("{}:", label),
                state_label(f.state, t),
                t.level(f.level.as_str()),
                limit_hint(f)
            ),
        ),
    }
}
fn show_u32(
    out: &mut String,
    t: &Texts,
    label: &str,
    f: &Field<u32>,
    allow: Option<&[String]>,
    name: &str,
) {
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
                t.level(f.level.as_str())
            ),
        ),
        None => pushln(
            out,
            &format!(
                "{:<16} {}  [{}]  {}",
                format!("{}:", label),
                state_label(f.state, t),
                t.level(f.level.as_str()),
                limit_hint_u32(f)
            ),
        ),
    }
}
fn show_u64(
    out: &mut String,
    t: &Texts,
    label: &str,
    f: &Field<u64>,
    allow: Option<&[String]>,
    name: &str,
) {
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
                t.level(f.level.as_str())
            ),
        ),
        None => pushln(
            out,
            &format!(
                "{:<16} {}  [{}]  {}",
                format!("{}:", label),
                state_label(f.state, t),
                t.level(f.level.as_str()),
                limit_hint_u64(f)
            ),
        ),
    }
}
fn show_mem(
    out: &mut String,
    t: &Texts,
    label: &str,
    f: &Field<u64>,
    allow: Option<&[String]>,
    name: &str,
) {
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
                    t.level(f.level.as_str())
                ),
            );
        }
        None => pushln(
            out,
            &format!(
                "{:<16} {}  [{}]  {}",
                format!("{}:", label),
                state_label(f.state, t),
                t.level(f.level.as_str()),
                limit_hint_u64(f)
            ),
        ),
    }
}
fn show_bytes(
    out: &mut String,
    t: &Texts,
    label: &str,
    f: &Field<u64>,
    allow: Option<&[String]>,
    name: &str,
) {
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
                    t.level(f.level.as_str())
                ),
            );
        }
        None => pushln(
            out,
            &format!(
                "{:<16} {}  [{}]  {}",
                format!("{}:", label),
                state_label(f.state, t),
                t.level(f.level.as_str()),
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

#[cfg(test)]
mod tests {
    use super::render_with_options;
    use crate::i18n::Lang;
    use megafetch_core::probe::{Context, Env, PlatformCaps, Roots};
    use std::fs;
    use std::path::{Path, PathBuf};

    struct TmpDir(PathBuf);
    impl TmpDir {
        fn new(name: &str) -> Self {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let p = std::env::temp_dir().join(format!(
                "megafetch-cli-test-{}-{}-{}",
                name,
                std::process::id(),
                nanos
            ));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            Self(p)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for TmpDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn write(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }
    fn fixture_ctx(name: &str) -> (Context, TmpDir) {
        let tmp = TmpDir::new(name);
        let root = tmp.path().to_path_buf();
        let roots = Roots::from_root(&root);
        write(&roots.proc.join("sys/kernel/ostype"), "Linux\n");
        write(&roots.proc.join("sys/kernel/osrelease"), "6.8.0-test\n");
        write(
            &roots.proc.join("sys/kernel/version"),
            "#1 SMP PREEMPT test\n",
        );
        write(&roots.proc.join("sys/kernel/hostname"), "testhost\n");
        write(&roots.proc.join("uptime"), "1234.56 9999.00\n");
        write(&roots.proc.join("self/status"), "Name:\tmegafetch\nUid:\t1000\t1000\t1000\t1000\nPPid:\t1\nTracerPid:\t0\nCpus_allowed_list:\t0-3\n");
        write(&roots.proc.join("self/cgroup"), "0::/\n");
        write(
            &roots.proc.join("cpuinfo"),
            "processor\t: 0\nmodel name\t: Test CPU\n\nprocessor\t: 1\nmodel name\t: Test CPU\n\n",
        );
        write(
            &roots.proc.join("meminfo"),
            "MemTotal:       8000000 kB\nMemFree:        2000000 kB\nMemAvailable:   4000000 kB\n",
        );
        write(&roots.proc.join("1/cgroup"), "0::/init.scope\n");
        write(
            &roots.etc.join("os-release"),
            "NAME=\"TestOS\"\nID=testos\nVERSION_ID=\"1.0\"\nPRETTY_NAME=\"TestOS 1.0\"\n",
        );
        let mut elf = vec![0u8; 64];
        elf[0..4].copy_from_slice(b"\x7fELF");
        elf[4] = 2;
        elf[5] = 1;
        elf[18] = 62;
        fs::write(roots.proc.join("self/exe"), &elf).unwrap();
        let cwd = root.join("work");
        fs::create_dir_all(&cwd).unwrap();
        (
            Context {
                roots,
                env: Env::from_pairs(vec![
                    ("USER", "alice"),
                    ("SHELL", "/bin/bash"),
                    ("TERM", "xterm-256color"),
                ]),
                cwd,
                pid: 42,
                ppid: Some(1),
                euid: Some(1000),
                cwd_error: None,
                caps: PlatformCaps::detected(),
            },
            tmp,
        )
    }

    fn strip_ansi(s: &str) -> String {
        let mut out = String::new();
        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                // consume CSI-like sequence: ESC [ ... letter
                if matches!(chars.peek(), Some('[')) {
                    chars.next();
                    while let Some(&n) = chars.peek() {
                        chars.next();
                        if n.is_ascii_alphabetic() {
                            break;
                        }
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    #[test]
    fn styles_with_without_color_content_identical() {
        let (ctx, _tmp) = fixture_ctx("color-ident");
        let report = megafetch_core::collect::collect(&ctx);
        let rr = megafetch_core::redact::RedactedReport::unredacted(report);
        let plain = render_with_options(&rr, Lang::Fr, false);
        let colored = render_with_options(&rr, Lang::Fr, true);
        assert_ne!(plain, colored, "colored output should contain ANSI codes");
        assert_eq!(plain, strip_ansi(&colored));
        assert!(!plain.contains("\x1b["));
    }

    #[test]
    fn no_color_policy_non_empty_disables_absent_or_empty_allows() {
        // absent => autorise si tty
        assert!(super::color_enabled(None, Some("xterm-256color"), true));
        // present mais vide => autorise si tty (convention mandat)
        assert!(super::color_enabled(Some(""), Some("xterm-256color"), true));
        // present non-vide => désactive
        assert!(!super::color_enabled(
            Some("1"),
            Some("xterm-256color"),
            true
        ));
        assert!(!super::color_enabled(
            Some("true"),
            Some("xterm-256color"),
            true
        ));
        // TERM=dumb désactive
        assert!(!super::color_enabled(None, Some("dumb"), true));
        // non-tty désactive
        assert!(!super::color_enabled(None, Some("xterm"), false));
        // non-vide gagne même si le reste est ok
        assert!(!super::color_enabled(Some("yes"), Some("xterm"), true));
    }

    #[test]
    fn fr_en_terminal_labels() {
        let (ctx, _tmp) = fixture_ctx("i18n-term");
        let report = megafetch_core::collect::collect(&ctx);
        let rr = megafetch_core::redact::RedactedReport::unredacted(report);
        let fr = render_with_options(&rr, Lang::Fr, false);
        let en = render_with_options(&rr, Lang::En, false);
        assert!(fr.contains("Stratigraphie (parcours explicite)"));
        assert!(fr.contains("Autosobriété"));
        assert!(fr.contains("Frontière:"));
        assert!(fr.contains("  rendu: INCONNU (non mesuré)"));
        assert!(fr.contains("[noyau]"));
        assert!(fr.contains("[hôte]"));
        assert!(fr.contains("[frontière]"));
        assert!(
            fr.contains("[LU]")
                || fr.contains("[MESURÉ]")
                || fr.contains("[DÉCLARÉ]")
                || fr.contains("[INCONNU]")
        );

        assert!(en.contains("Stratigraphy (explicit traversal)"));
        assert!(en.contains("Self-sobriety"));
        assert!(en.contains("Boundary:"));
        assert!(en.contains("  render: UNKNOWN (not measured)"));
        assert!(en.contains("[kernel]"));
        assert!(en.contains("[host]"));
        assert!(en.contains("[boundary]"));
        assert!(en.contains("Linux kernel"));
        assert!(en.contains("host (machine)"));
        assert!(en.contains("beyond: not observable from this process"));
        assert!(en.contains("MegaFetch only observes what is readable from the current scope; no unobserved layer is asserted"));
        assert!(
            en.contains("[READ]")
                || en.contains("[MEASURED]")
                || en.contains("[DECLARED]")
                || en.contains("[UNKNOWN]")
        );
        assert!(!en.contains("[LU]"));
        assert!(!en.contains("[DÉCLARÉ]"));
        assert!(!en.contains("[INCONNU]"));
    }
}
