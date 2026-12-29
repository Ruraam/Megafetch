// SPDX-License-Identifier: GPL-3.0-only

use megafetch_core::probe::{Context, Env, PlatformCaps, Roots};
use megafetch_core::report::field_names as F;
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
    write(&roots.proc.join("cpuinfo"), "processor\t: 0\nmodel name\t: Test CPU\n\nprocessor\t: 1\nmodel name\t: Test CPU\n\nprocessor\t: 2\nmodel name\t: Test CPU\n\nprocessor\t: 3\nmodel name\t: Test CPU\n\n");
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

#[test]
fn json_is_deterministic() {
    let (ctx, _tmp) = fixture_ctx("jsondet");
    let report = megafetch_core::collect::collect(&ctx);
    let rr = megafetch_core::redact::RedactedReport::unredacted(report.clone());
    let a = megafetch_cli::render::json::render(&rr);
    let b = megafetch_cli::render::json::render(&rr);
    assert_eq!(a, b);
    // basic schema markers
    assert!(a.contains("\"schema_version\":1"));
    assert!(a.contains("\"megafetch_version\""));
    assert!(a.contains("\"visibility_boundary\""));
    assert!(a.contains("\"graph\""));
    assert!(a.contains("\"conflicts\""));
}

#[test]
fn redact_allowlist_hides_unlisted_fields() {
    let (ctx, _tmp) = fixture_ctx("redact");
    let report = megafetch_core::collect::collect(&ctx);
    let allow = vec![
        F::KERNEL_RELEASE.to_string(),
        F::SOBRIETY.to_string(),
        F::ENVELOPE.to_string(),
    ];
    let rr = megafetch_core::redact::RedactedReport::scrub(&report, &allow);
    let json = megafetch_cli::render::json::render(&rr);

    assert!(
        json.contains("6.8.0-test"),
        "allowed field value must be present"
    );
    assert!(json.contains("\"sobriety\""));
    assert!(json.contains("\"envelope\""));

    // non-listed must never appear
    assert!(!json.contains("testhost"));
    assert!(!json.contains("alice"));
    assert!(!json.contains("TestOS"));
    assert!(!json.contains("xterm"));
    assert!(!json.contains("\"context\""));
    assert!(!json.contains("\"system\""));
    assert!(!json.contains("\"cpu\""));
    assert!(!json.contains("\"memory\""));
    assert!(!json.contains("\"disk\""));
    assert!(!json.contains("\"graph\""));
    assert!(!json.contains("\"conflicts\""));
    assert!(!json.contains("\"visibility_boundary\""));
}

#[test]
fn ai_budget_is_bounded() {
    let (ctx, _tmp) = fixture_ctx("budget");
    let report = megafetch_core::collect::collect(&ctx);
    let rr = megafetch_core::redact::RedactedReport::unredacted(report.clone());
    let out = megafetch_cli::render::ai::render(&rr, 120);
    assert!(
        out.len() <= 120,
        "output exceeded budget: {} > 120",
        out.len()
    );
}

#[test]
fn ai_contains_proof_levels() {
    let (ctx, _tmp) = fixture_ctx("ailevels");
    let report = megafetch_core::collect::collect(&ctx);
    let out = megafetch_cli::render::ai::render(
        &megafetch_core::redact::RedactedReport::unredacted(report.clone()),
        4000,
    );
    assert!(
        out.contains("[LU]")
            || out.contains("[DÉCLARÉ]")
            || out.contains("[MESURÉ]")
            || out.contains("[INCONNU]")
    );
    assert!(out.contains("sobriety.subprocess_count=0"));
}

#[test]
fn terminal_control_sequences_are_neutralized() {
    let (mut ctx, _tmp) = fixture_ctx("sanitize");
    // inject control sequences into env-derived fields
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice\x1b[31mBAD\x07"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm\x1b]0;evil\x07"),
        ("HOSTNAME", "host\nFAKE: injected"),
    ]);
    let report = megafetch_core::collect::collect(&ctx);
    let rr = megafetch_core::redact::RedactedReport::unredacted(report.clone());
    let term =
        megafetch_cli::render::terminal::render_with_lang(&rr, megafetch_cli::i18n::Lang::Fr);
    assert!(!term.contains("\x1b[31m"));
    assert!(!term.contains("\x07"));
    assert!(!term.contains("FAKE: injected\nFAKE")); // no injected line break from value
    assert!(term.contains("\\x1b") || term.contains("\\x07") || term.contains("\\x0a"));

    let ai = megafetch_cli::render::ai::render(&rr, 4000);
    assert!(!ai.contains("\x1b[31m"));
    assert!(!ai.contains("\x07"));
}

#[test]
fn redact_allowlist_in_all_renders() {
    let (ctx, _tmp) = fixture_ctx("redact-all");
    let report = megafetch_core::collect::collect(&ctx);
    let allow = vec![
        F::KERNEL_RELEASE.to_string(),
        F::SOBRIETY.to_string(),
        F::ENVELOPE.to_string(),
    ];
    let rr = megafetch_core::redact::RedactedReport::scrub(&report, &allow);
    let json = megafetch_cli::render::json::render(&rr);
    let term =
        megafetch_cli::render::terminal::render_with_lang(&rr, megafetch_cli::i18n::Lang::Fr);
    let ai = megafetch_cli::render::ai::render(&rr, 4000);

    for out in [&json, &term, &ai] {
        assert!(!out.contains("testhost"), "hostname leaked: {out}");
        assert!(!out.contains("alice"), "user leaked: {out}");
        assert!(!out.contains("TestOS"), "os leaked: {out}");
        assert!(!out.contains("xterm"), "terminal leaked: {out}");
    }
    // allowed kernel release is present (value is 6.8.0-test in fixture; may be unknown on this real env? no we use fixture)
    assert!(json.contains("6.8.0-test"));
}

#[test]
fn json_is_valid_unicode_and_parseable_structure() {
    let (ctx, _tmp) = fixture_ctx("jsonvalid");
    let mut ctx = ctx;
    ctx.env = Env::from_pairs(vec![
        ("USER", "éléphant 🐘"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("HOSTNAME", "hôte"),
    ]);
    let report = megafetch_core::collect::collect(&ctx);
    let json = megafetch_cli::render::json::render(
        &megafetch_core::redact::RedactedReport::unredacted(report.clone()),
    );
    // valid UTF-8 (String guarantees) and contains the unicode
    assert!(json.contains("éléphant"));
    assert!(json.contains("hôte"));
    // basic structural validity: balanced braces/brackets
    let mut stack: Vec<char> = Vec::new();
    let mut in_str = false;
    let mut esc = false;
    for ch in json.chars() {
        if in_str {
            if esc {
                esc = false;
                continue;
            }
            if ch == '\\' {
                esc = true;
                continue;
            }
            if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '{' | '[' => stack.push(ch),
            '}' => {
                assert_eq!(stack.pop(), Some('{'));
            }
            ']' => {
                assert_eq!(stack.pop(), Some('['));
            }
            _ => {}
        }
    }
    assert!(stack.is_empty());
    assert!(!in_str);
}

#[test]
fn ai_budget_small_no_panic_and_bounded() {
    let (ctx, _tmp) = fixture_ctx("smallbudget");
    let report = megafetch_core::collect::collect(&ctx);
    for budget in 0..=64 {
        let out = megafetch_cli::render::ai::render(
            &megafetch_core::redact::RedactedReport::unredacted(report.clone()),
            budget,
        );
        assert!(out.len() <= budget, "budget={budget} len={}", out.len());
    }
}

#[test]
fn redact_no_leak_graph_conflict_provenance() {
    let (mut ctx, _tmp) = fixture_ctx("leak");
    // secret path in cwd
    ctx.cwd = std::path::PathBuf::from("/tmp/SECRET_CWD_PATH");
    // hostname conflict with secret values
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm-SECRETTERM"),
        ("HOSTNAME", "SECRET_HOSTNAME"),
    ]);
    // also make proc hostname differ to create conflict
    // base fixture already sets hostname to testhost
    let report = megafetch_core::collect::collect(&ctx);
    let allow = vec![F::KERNEL_RELEASE.to_string(), F::SOBRIETY.to_string()];
    let rr = megafetch_core::redact::RedactedReport::scrub(&report, &allow);
    let json = megafetch_cli::render::json::render(&rr);
    let term =
        megafetch_cli::render::terminal::render_with_lang(&rr, megafetch_cli::i18n::Lang::Fr);
    let ai = megafetch_cli::render::ai::render(&rr, 4000);
    for out in [&json, &term, &ai] {
        assert!(!out.contains("SECRET_HOSTNAME"), "hostname leak: {out}");
        assert!(!out.contains("SECRETTERM"), "term leak: {out}");
        assert!(!out.contains("SECRET_CWD_PATH"), "cwd leak: {out}");
        assert!(!out.contains("alice"), "user leak: {out}");
        assert!(!out.contains("testhost"), "proc hostname leak: {out}");
        assert!(!out.contains("/bin/bash"), "shell leak: {out}");
    }
}

#[test]
fn non_utf8_arg_no_panic() {
    use std::os::unix::ffi::OsStringExt;
    use std::process::Command;
    let bin = env!("CARGO_BIN_EXE_megafetch");
    let bad = std::ffi::OsString::from_vec(vec![0xff, 0xfe]);
    let out = Command::new(bin).arg(&bad).output().expect("run");
    assert!(out.status.code().is_some(), "process was signaled (panic?)");
    // bad arg should be rejected cleanly (unknown arg) not panic
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn e04_detections_present_in_all_renders() {
    let (mut ctx, _tmp) = fixture_ctx("e04-render");
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("PROOT_TMP_DIR", "/tmp/proot"),
    ]);
    let report = megafetch_core::collect::collect(&ctx);
    let rr = megafetch_core::redact::RedactedReport::unredacted(report.clone());
    let json = megafetch_cli::render::json::render(&rr);
    let term =
        megafetch_cli::render::terminal::render_with_lang(&rr, megafetch_cli::i18n::Lang::Fr);
    let ai = megafetch_cli::render::ai::render(&rr, 4000);
    assert!(json.contains("\"detections\""));
    assert!(term.contains("Détections"));
    assert!(ai.contains("detections="));
    for out in [&json, &term, &ai] {
        assert!(out.contains("proot"), "détection absente d'un rendu: {out}");
    }
}

#[test]
fn ai_and_terminal_omit_envelope_header_when_envelope_masked() {
    let (ctx, _tmp) = fixture_ctx("noenv");
    let report = megafetch_core::collect::collect(&ctx);
    // allow only kernel release: envelope masked
    let allow = vec![F::KERNEL_RELEASE.to_string()];
    let rr = megafetch_core::redact::RedactedReport::scrub(&report, &allow);
    let ai = megafetch_cli::render::ai::render(&rr, 4000);
    let term =
        megafetch_cli::render::terminal::render_with_lang(&rr, megafetch_cli::i18n::Lang::Fr);
    assert!(
        !ai.contains("megafetch schema="),
        "AI header must be omitted when envelope masked: {ai}"
    );
    assert!(
        !term.contains("MegaFetch"),
        "terminal header must be omitted when envelope masked: {term}"
    );
    assert!(ai.contains("kernel.release="));
    assert!(term.contains("Release"));
}

#[test]
fn detections_gated_by_detections_field_not_graph() {
    let (ctx, _tmp) = fixture_ctx("detgate");
    let report = megafetch_core::collect::collect(&ctx);
    // allow GRAPH but not DETECTIONS
    let allow = vec![F::GRAPH.to_string(), F::ENVELOPE.to_string()];
    let rr = megafetch_core::redact::RedactedReport::scrub(&report, &allow);
    let ai = megafetch_cli::render::ai::render(&rr, 4000);
    let term =
        megafetch_cli::render::terminal::render_with_lang(&rr, megafetch_cli::i18n::Lang::Fr);
    let json = megafetch_cli::render::json::render(&rr);
    assert!(ai.contains("strat="));
    assert!(term.contains("Stratigraphie"));
    assert!(json.contains("\"graph\""));
    assert!(!ai.contains("detections="));
    assert!(!term.contains("Détections"));
    assert!(!json.contains("\"detections\""));
}

#[test]
fn all_allowlisted_fields_are_rendered_when_allowed() {
    let (ctx, _tmp) = fixture_ctx("allfields");
    let report = megafetch_core::collect::collect(&ctx);
    let rr = megafetch_core::redact::RedactedReport::unredacted(report);
    let json = megafetch_cli::render::json::render(&rr);
    let term =
        megafetch_cli::render::terminal::render_with_lang(&rr, megafetch_cli::i18n::Lang::Fr);
    let ai = megafetch_cli::render::ai::render(&rr, 8000);

    // JSON: all schema fields present
    for key in [
        "\"os_name\"",
        "\"os_version\"",
        "\"os_id\"",
        "\"name\"",
        "\"release\"",
        "\"version\"",
        "\"architecture\"",
        "\"model\"",
        "\"affinity_allowed_count\"",
        "\"affinity\"",
        "\"total_kib\"",
        "\"available_kib\"",
        "\"scope_limit_kib\"",
        "\"scope_limit_source\"",
        "\"soft_limit_kib\"",
        "\"soft_limit_source\"",
        "\"scope_path\"",
        "\"total_bytes\"",
        "\"free_bytes\"",
        "\"source\"",
        "\"seconds\"",
        "\"user\"",
        "\"hostname\"",
        "\"shell\"",
        "\"terminal_type\"",
        "\"tty_path\"",
        "\"graph\"",
        "\"detections\"",
        "\"conflicts\"",
        "\"visibility_boundary\"",
        "\"sobriety\"",
        "\"envelope\"",
    ] {
        assert!(json.contains(key), "json missing {key}");
    }

    // AI: stable/compat keys present (aliases preserved)
    for key in [
        "system.os=",
        "system.os_version=",
        "system.os_id=",
        "kernel.name=",
        "kernel.release=",
        "kernel.arch=",
        "kernel.version=",
        "cpu.model=",
        "cpu.affinity_allowed_count=",
        "cpu.affinity=",
        "mem.total_kib=",
        "mem.available_kib=",
        "mem.scope_limit_kib=",
        "mem.scope_limit_source=",
        "mem.soft_limit_kib=",
        "mem.soft_limit_source=",
        "disk.total_bytes=",
        "disk.free_bytes=",
        "disk.scope_path=",
        "disk.source=",
        "uptime.seconds=",
        "context.user=",
        "context.hostname=",
        "context.shell=",
        "context.terminal_type=",
        "context.tty_path=",
        "conflicts.count=",
        "boundary=",
        "sobriety.collect_time_us=",
    ] {
        assert!(ai.contains(key), "ai missing {key}");
    }

    // Terminal: representative labels for all field groups
    for key in [
        "Système:",
        "Version:",
        "ID:",
        "Noyau:",
        "Release:",
        "Version noyau:",
        "Arch:",
        "CPU:",
        "Cœurs autorisés",
        "Affinité CPU:",
        "RAM totale:",
        "RAM dispo:",
        "Limite dure:",
        "Source lim. dure:",
        "Limite souple:",
        "Source lim. souple:",
        "Disque total:",
        "Disque libre:",
        "Périmètre disque:",
        "Source disque:",
        "Uptime (s):",
        "Utilisateur:",
        "Hostname:",
        "Shell:",
        "Terminal (type):",
        "TTY:",
        "Frontière:",
        "Autosobriété",
    ] {
        assert!(term.contains(key), "terminal missing {key}");
    }
}

#[test]
fn redaction_notice_present_when_envelope_allowed() {
    let (ctx, _tmp) = fixture_ctx("notice-on");
    let report = megafetch_core::collect::collect(&ctx);
    // allowlist contenant uniquement envelope : redaction active, enveloppe autorisée
    let rr = megafetch_core::redact::RedactedReport::scrub(&report, &[F::ENVELOPE.to_string()]);
    let term =
        megafetch_cli::render::terminal::render_with_lang(&rr, megafetch_cli::i18n::Lang::Fr);
    let ai = megafetch_cli::render::ai::render(&rr, 4000);
    assert!(
        term.contains("rédaction : active (allowlist fail-closed, 1 champs autorisés)"),
        "terminal notice manquante: {term}"
    );
    assert!(
        ai.contains("redaction=allowlist-fail-closed count=1"),
        "ai notice manquante: {ai}"
    );
    // l'enveloppe étant autorisée, l'en-tête version/schéma est présent
    assert!(term.contains("MegaFetch"));
    assert!(ai.contains("megafetch schema="));
}

#[test]
fn redaction_notice_omitted_when_envelope_masked() {
    let (ctx, _tmp) = fixture_ctx("notice-off");
    let report = megafetch_core::collect::collect(&ctx);
    // allowlist sans envelope : enveloppe masquée, notice donc masquée
    let rr =
        megafetch_core::redact::RedactedReport::scrub(&report, &[F::KERNEL_RELEASE.to_string()]);
    let term =
        megafetch_cli::render::terminal::render_with_lang(&rr, megafetch_cli::i18n::Lang::Fr);
    let ai = megafetch_cli::render::ai::render(&rr, 4000);
    assert!(
        !term.contains("redaction: active"),
        "terminal notice doit être omise quand l'enveloppe est masquée: {term}"
    );
    assert!(
        !ai.contains("redaction=allowlist-fail-closed"),
        "ai notice doit être omise quand l'enveloppe est masquée: {ai}"
    );
    // l'en-tête version/schéma reste omis (règle déjà vérée ailleurs)
    assert!(!term.contains("MegaFetch"));
    assert!(!ai.contains("megafetch schema="));
}

#[test]
fn system_block_opens_for_system_os_id_only() {
    let (ctx, _tmp) = fixture_ctx("sysidonly");
    let report = megafetch_core::collect::collect(&ctx);
    // allowlist contenant uniquement system.os_id
    let rr = megafetch_core::redact::RedactedReport::scrub(&report, &[F::SYSTEM_OS_ID.to_string()]);
    let term =
        megafetch_cli::render::terminal::render_with_lang(&rr, megafetch_cli::i18n::Lang::Fr);
    assert!(term.contains("ID:"), "ID line manquante: {term}");
    assert!(term.contains("testos"), "valeur os_id manquante: {term}");
    // rien d'autre de ce bloc (os_name, os_version absents)
    assert!(
        !term.contains("Version"),
        "Version ne doit pas figurer: {term}"
    );
    assert!(
        !term.contains("Système"),
        "Système ne doit pas figurer: {term}"
    );
    // pas d'autre section (enveloppe masquée etc.)
    assert!(
        !term.contains("MegaFetch"),
        "enveloppe ne doit pas figurer: {term}"
    );
}

#[test]
fn kernel_block_opens_for_kernel_version_only() {
    let (ctx, _tmp) = fixture_ctx("kernelversiononly");
    let report = megafetch_core::collect::collect(&ctx);
    // allowlist contenant uniquement kernel.version
    let rr =
        megafetch_core::redact::RedactedReport::scrub(&report, &[F::KERNEL_VERSION.to_string()]);
    let term =
        megafetch_cli::render::terminal::render_with_lang(&rr, megafetch_cli::i18n::Lang::Fr);
    assert!(
        term.contains("Version noyau:"),
        "Version noyau manquante: {term}"
    );
    assert!(
        term.contains("#1 SMP PREEMPT test"),
        "valeur kernel.version manquante: {term}"
    );
    assert!(!term.contains("Noyau"), "Noyau ne doit pas figurer: {term}");
    assert!(
        !term.contains("Release"),
        "Release ne doit pas figurer: {term}"
    );
    assert!(!term.contains("Arch"), "Arch ne doit pas figurer: {term}");
    assert!(
        !term.contains("MegaFetch"),
        "enveloppe ne doit pas figurer: {term}"
    );
}

#[test]
fn m07_json_envelope_probes_emit_state_and_detail() {
    let (mut ctx, _tmp) = fixture_ctx("m07-json");
    fs::remove_file(ctx.roots.etc.join("os-release")).unwrap();
    ctx.caps = PlatformCaps {
        ffi_statvfs: false,
        ffi_uname: false,
    };
    let report = megafetch_core::collect::collect(&ctx);
    let rr = megafetch_core::redact::RedactedReport::unredacted(report.clone());
    let json = megafetch_cli::render::json::render(&rr);
    assert!(json.contains("\"probes\":["), "{json}");
    assert!(
        json.contains(
            "\"name\":\"statvfs-disk\",\"version\":\"1\",\"state\":\"désactivée\",\"detail\":"
        ),
        "statvfs désactivée absente: {json}"
    );
    assert!(
        json.contains(
            "\"name\":\"os-release\",\"version\":\"1\",\"state\":\"illisible\",\"detail\":"
        ),
        "os-release illisible absent: {json}"
    );
    assert!(
        json.contains(
            "\"name\":\"procfs-kernel\",\"version\":\"1\",\"state\":\"utilisée\",\"detail\":"
        ),
        "procfs-kernel utilisée absente: {json}"
    );
    assert!(
        !json.contains("\"state\":\"partielle\""),
        "l'état partielle ne doit plus être émis: {json}"
    );
    assert!(json.contains("\"state\":\"utilisée\""), "{json}");

    // Enveloppe masquée : aucun probe ne doit fuiter.
    let masked_allow = vec![F::KERNEL_RELEASE.to_string()];
    let masked = megafetch_core::redact::RedactedReport::scrub(&report, &masked_allow);
    let masked_json = megafetch_cli::render::json::render(&masked);
    assert!(!masked_json.contains("\"probes\""), "{masked_json}");
    assert!(!masked_json.contains("\"garde ABI\""), "{masked_json}");

    // Enveloppe autorisée mais sobre : probes vide, aucun détail de sonde.
    let env_allow = vec![F::ENVELOPE.to_string()];
    let env_rr = megafetch_core::redact::RedactedReport::scrub(&report, &env_allow);
    let env_json = megafetch_cli::render::json::render(&env_rr);
    assert!(env_json.contains("\"probes\":[]"), "{env_json}");
    assert!(!env_json.contains("\"garde ABI\""), "{env_json}");
}

#[test]
fn error_path_keeps_explicit_lang_from_args() {
    use std::process::Command;
    let bin = env!("CARGO_BIN_EXE_megafetch");

    let out_en = Command::new(bin)
        .args(["--lang", "en", "--wat"])
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env("LANG", "fr_FR.UTF-8")
        .output()
        .expect("run");
    assert_eq!(out_en.status.code(), Some(2));
    let err_en = String::from_utf8_lossy(&out_en.stderr);
    assert!(err_en.contains("unknown option"), "err_en: {err_en}");
    assert!(err_en.contains("help"), "err_en: {err_en}");
    assert!(!err_en.contains("option inconnue"), "err_en: {err_en}");

    let out_fr = Command::new(bin)
        .args(["--lang", "fr", "--wat"])
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env("LANG", "en_US.UTF-8")
        .output()
        .expect("run");
    assert_eq!(out_fr.status.code(), Some(2));
    let err_fr = String::from_utf8_lossy(&out_fr.stderr);
    assert!(err_fr.contains("option inconnue"), "err_fr: {err_fr}");
    assert!(err_fr.contains("aide"), "err_fr: {err_fr}");
    assert!(!err_fr.contains("unknown option"), "err_fr: {err_fr}");
}

#[test]
fn error_path_last_valid_lang_wins_when_later_lang_invalid() {
    use std::process::Command;
    let bin = env!("CARGO_BIN_EXE_megafetch");

    // --lang en puis --lang de (invalide): dernière langue valide = en => erreur+aide EN
    let out_en = Command::new(bin)
        .args(["--lang", "en", "--lang", "de"])
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env("LANG", "fr_FR.UTF-8")
        .output()
        .expect("run");
    assert_eq!(out_en.status.code(), Some(2));
    let err_en = String::from_utf8_lossy(&out_en.stderr);
    assert!(err_en.contains("invalid value"), "err_en: {err_en}");
    assert!(err_en.contains("help"), "err_en: {err_en}");
    assert!(!err_en.contains("valeur invalide"), "err_en: {err_en}");
    assert!(!err_en.contains("aide"), "err_en: {err_en}");

    // inverse: --lang fr puis --lang de (invalide) => erreur+aide FR
    let out_fr = Command::new(bin)
        .args(["--lang", "fr", "--lang", "de"])
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env("LANG", "en_US.UTF-8")
        .output()
        .expect("run");
    assert_eq!(out_fr.status.code(), Some(2));
    let err_fr = String::from_utf8_lossy(&out_fr.stderr);
    assert!(err_fr.contains("valeur invalide"), "err_fr: {err_fr}");
    assert!(err_fr.contains("aide"), "err_fr: {err_fr}");
    assert!(!err_fr.contains("invalid value"), "err_fr: {err_fr}");
    assert!(
        !err_fr.contains("Usage: megafetch [--json] [--ai --budget N] [--redact FIELDS]"),
        "err_fr: {err_fr}"
    );
}
