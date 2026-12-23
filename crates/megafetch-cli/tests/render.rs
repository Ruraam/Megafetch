// SPDX-License-Identifier: GPL-3.0-only

use megafetch_core::probe::{Context, Env, Roots};
use megafetch_core::report::field_names as F;
use std::fs;
use std::path::{Path, PathBuf};

fn tmpdir(name: &str) -> PathBuf {
    let p = PathBuf::from(format!(
        "/tmp/opencode/megafetch-cli-test-{}-{}",
        name,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}
fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}
fn fixture_ctx(name: &str) -> Context {
    let root = tmpdir(name);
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
    }
}

#[test]
fn json_is_deterministic() {
    let ctx = fixture_ctx("jsondet");
    let report = megafetch_core::collect::collect(&ctx);
    let a = megafetch_cli::render::json::render(&report, None);
    let b = megafetch_cli::render::json::render(&report, None);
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
    let ctx = fixture_ctx("redact");
    let mut report = megafetch_core::collect::collect(&ctx);
    let allow = vec![
        F::KERNEL_RELEASE.to_string(),
        F::SOBRIETY.to_string(),
        F::ENVELOPE.to_string(),
    ];
    report.envelope.redaction = megafetch_core::model::RedactionState::allowlist(allow.clone());
    let json = megafetch_cli::render::json::render(&report, Some(&allow));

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
    let ctx = fixture_ctx("budget");
    let report = megafetch_core::collect::collect(&ctx);
    let out = megafetch_cli::render::ai::render(&report, None, 120);
    assert!(
        out.len() <= 120,
        "output exceeded budget: {} > 120",
        out.len()
    );
}

#[test]
fn ai_contains_proof_levels() {
    let ctx = fixture_ctx("ailevels");
    let report = megafetch_core::collect::collect(&ctx);
    let out = megafetch_cli::render::ai::render(&report, None, 4000);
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
    let mut ctx = fixture_ctx("sanitize");
    // inject control sequences into env-derived fields
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice\x1b[31mBAD\x07"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm\x1b]0;evil\x07"),
        ("HOSTNAME", "host\nFAKE: injected"),
    ]);
    let report = megafetch_core::collect::collect(&ctx);
    let term = megafetch_cli::render::terminal::render(&report, None);
    assert!(!term.contains("\x1b[31m"));
    assert!(!term.contains("\x07"));
    assert!(!term.contains("FAKE: injected\nFAKE")); // no injected line break from value
    assert!(term.contains("\\x1b") || term.contains("\\x07") || term.contains("\\x0a"));

    let ai = megafetch_cli::render::ai::render(&report, None, 4000);
    assert!(!ai.contains("\x1b[31m"));
    assert!(!ai.contains("\x07"));
}

#[test]
fn redact_allowlist_in_all_renders() {
    let ctx = fixture_ctx("redact-all");
    let mut report = megafetch_core::collect::collect(&ctx);
    let allow = vec![
        F::KERNEL_RELEASE.to_string(),
        F::SOBRIETY.to_string(),
        F::ENVELOPE.to_string(),
    ];
    report.envelope.redaction = megafetch_core::model::RedactionState::allowlist(allow.clone());
    let a = Some(allow.as_slice());

    let json = megafetch_cli::render::json::render(&report, a);
    let term = megafetch_cli::render::terminal::render(&report, a);
    let ai = megafetch_cli::render::ai::render(&report, a, 4000);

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
    let ctx = fixture_ctx("jsonvalid");
    let mut ctx = ctx;
    ctx.env = Env::from_pairs(vec![
        ("USER", "éléphant 🐘"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("HOSTNAME", "hôte"),
    ]);
    let report = megafetch_core::collect::collect(&ctx);
    let json = megafetch_cli::render::json::render(&report, None);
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
    let ctx = fixture_ctx("smallbudget");
    let report = megafetch_core::collect::collect(&ctx);
    for budget in 0..=64 {
        let out = megafetch_cli::render::ai::render(&report, None, budget);
        assert!(out.len() <= budget, "budget={budget} len={}", out.len());
    }
}

#[test]
fn redact_no_leak_graph_conflict_provenance() {
    let mut ctx = fixture_ctx("leak");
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
    let mut report = megafetch_core::collect::collect(&ctx);
    let allow = vec![F::KERNEL_RELEASE.to_string(), F::SOBRIETY.to_string()];
    report = megafetch_core::redact::scrub_report(&report, &allow);
    report.envelope.redaction = megafetch_core::model::RedactionState::allowlist(allow.clone());
    let a = Some(allow.as_slice());
    let json = megafetch_cli::render::json::render(&report, a);
    let term = megafetch_cli::render::terminal::render(&report, a);
    let ai = megafetch_cli::render::ai::render(&report, a, 4000);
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
    let mut ctx = fixture_ctx("e04-render");
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("PROOT_TMP_DIR", "/tmp/proot"),
    ]);
    let report = megafetch_core::collect::collect(&ctx);
    let json = megafetch_cli::render::json::render(&report, None);
    let term = megafetch_cli::render::terminal::render(&report, None);
    let ai = megafetch_cli::render::ai::render(&report, None, 4000);
    assert!(json.contains("\"detections\""));
    assert!(term.contains("Détections"));
    assert!(ai.contains("detections="));
    for out in [&json, &term, &ai] {
        assert!(out.contains("proot"), "détection absente d'un rendu: {out}");
    }
}
