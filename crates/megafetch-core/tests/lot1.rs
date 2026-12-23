// SPDX-License-Identifier: GPL-3.0-only

use megafetch_core::graph::NodeKind;
use megafetch_core::model::{Level, RedactionState};
use megafetch_core::probe::{Context, Env, Roots};
use megafetch_core::report::field_names as F;
use std::fs;
use std::path::{Path, PathBuf};

fn tmpdir(name: &str) -> PathBuf {
    let p = PathBuf::from(format!(
        "/tmp/opencode/megafetch-test-{}-{}",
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

fn base_fixture(name: &str) -> (PathBuf, Context) {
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
    write(&roots.proc.join("1/comm"), "init\n");
    write(
        &roots.etc.join("os-release"),
        "NAME=\"TestOS\"\nID=testos\nVERSION_ID=\"1.0\"\nPRETTY_NAME=\"TestOS 1.0\"\n",
    );
    let mut elf = vec![0u8; 64];
    elf[0..4].copy_from_slice(b"\x7fELF");
    elf[4] = 2;
    elf[5] = 1;
    elf[18] = 62; // x86_64
    fs::write(roots.proc.join("self/exe"), &elf).unwrap();
    let cwd = root.join("work");
    fs::create_dir_all(&cwd).unwrap();
    let ctx = Context {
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
    };
    (root, ctx)
}

fn collect_fixture(name: &str) -> megafetch_core::report::Report {
    let (_root, ctx) = base_fixture(name);
    megafetch_core::collect::collect(&ctx)
}

#[test]
fn os_release_and_uname_no_conflict() {
    let report = collect_fixture("osuname");
    assert!(report.conflicts.iter().all(|c| c.field != "system.os_name"
        && c.field != "kernel.release"
        && c.field != "kernel.name"));
    for c in &report.conflicts {
        let all = format!("{} {:?}", c.note, c.candidates);
        assert!(
            !(all.contains("os-release") && all.contains("uname")),
            "os-release/uname ne doivent pas être en conflit: {all}"
        );
    }
}

#[test]
fn perimeter_difference_not_conflict() {
    let (root, ctx) = base_fixture("perimeter");
    write(&ctx.roots.sys.join("fs/cgroup/memory.max"), "1073741824\n"); // 1 GiB
    write(&ctx.roots.proc.join("self/cgroup"), "0::/\n");
    let report = megafetch_core::collect::collect(&ctx);
    assert!(report.memory.total_kib.value.is_some());
    assert!(report.memory.scope_limit_kib.value.is_some());
    assert_ne!(
        report.memory.total_kib.value,
        report.memory.scope_limit_kib.value
    );
    assert!(
        report
            .conflicts
            .iter()
            .all(|c| !c.field.starts_with("memory.")),
        "différence de périmètre ne doit pas produire de conflit: {:?}",
        report.conflicts
    );
    let _ = root;
}

#[test]
fn real_contradiction_hostname_is_reported() {
    let (_root, mut ctx) = base_fixture("conflict-hostname");
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm-256color"),
        ("HOSTNAME", "otherhost"),
    ]);
    let report = megafetch_core::collect::collect(&ctx);
    let c = report
        .conflicts
        .iter()
        .find(|c| c.field == "context.hostname")
        .expect("hostname conflict expected");
    assert!(c.candidates.iter().any(|x| x.value == "testhost"));
    assert!(c.candidates.iter().any(|x| x.value == "otherhost"));
    assert!(report.context.hostname.value.is_none());
    assert_eq!(report.context.hostname.level, Level::Inconnu);
}

#[test]
fn visibility_boundary_present() {
    let report = collect_fixture("boundary");
    assert!(report
        .graph
        .nodes
        .iter()
        .any(|n| n.kind == NodeKind::VisibilityBoundary
            && n.label == "au-delà : non observable depuis ce processus"));
    assert_eq!(
        report.visibility_boundary.label,
        "au-delà : non observable depuis ce processus"
    );
}

#[test]
fn absent_field_is_unknown_with_reason() {
    let (root, ctx) = base_fixture("absent");
    // remove os-release
    fs::remove_file(root.join("etc/os-release")).unwrap();
    // remove meminfo
    fs::remove_file(root.join("proc/meminfo")).unwrap();
    let report = megafetch_core::collect::collect(&ctx);
    assert_eq!(report.system.os_name.level, Level::Inconnu);
    assert!(report.system.os_name.value.is_none());
    assert!(
        !report.system.os_name.provenance.limits.is_empty(),
        "raison manquante"
    );
    assert_eq!(report.memory.total_kib.level, Level::Inconnu);
    assert!(!report.memory.total_kib.provenance.limits.is_empty());
    let _ = ctx;
}

#[test]
fn redact_allowlist_fail_closed_core() {
    let allow = vec![F::KERNEL_RELEASE.to_string()];
    assert!(megafetch_core::redact::is_allowed(
        Some(&allow),
        F::KERNEL_RELEASE
    ));
    assert!(!megafetch_core::redact::is_allowed(
        Some(&allow),
        F::CONTEXT_HOSTNAME
    ));
    assert!(!megafetch_core::redact::is_allowed(
        Some(&allow),
        "some.future.field"
    ));
    // active state
    let st = RedactionState::allowlist(vec![
        "kernel.release".into(),
        "kernel.release".into(),
        "system.os_name".into(),
    ]);
    assert_eq!(
        st.allowed_fields,
        vec!["kernel.release".to_string(), "system.os_name".to_string()]
    );
}

#[test]
fn detection_native() {
    let report = collect_fixture("native");
    assert!(report.graph.nodes.iter().any(|n| n.id == "env:natif"));
}

#[test]
fn detection_proot() {
    let (_root, mut ctx) = base_fixture("proot");
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm-256color"),
        ("PROOT_TMP_DIR", "/tmp/proot"),
    ]);
    let report = megafetch_core::collect::collect(&ctx);
    assert!(report.graph.nodes.iter().any(|n| n.id == "env:proot"));
    // has intercepts_syscalls edge
    assert!(report
        .graph
        .edges
        .iter()
        .any(|e| e.from == "env:proot" && e.kind.as_str() == "intercepts_syscalls"));
}

#[test]
fn detection_uml() {
    let (_root, ctx) = base_fixture("uml");
    write(
        &ctx.roots.proc.join("version"),
        "Linux version 6.8.0 (user@host) (gcc) #1 User Mode Linux\n",
    );
    write(
        &ctx.roots.proc.join("filesystems"),
        "nodev\thostfs\nnodev\tproc\n",
    );
    let report = megafetch_core::collect::collect(&ctx);
    assert!(report.graph.nodes.iter().any(|n| n.id == "env:uml"));
}

#[test]
fn detection_termux() {
    let (_root, mut ctx) = base_fixture("termux");
    ctx.env = Env::from_pairs(vec![
        ("PREFIX", "/data/data/com.termux/files/usr"),
        ("TERMUX_VERSION", "0.118"),
        ("USER", "u0_a1"),
        ("SHELL", "/data/data/com.termux/files/usr/bin/bash"),
        ("TERM", "xterm-256color"),
    ]);
    let report = megafetch_core::collect::collect(&ctx);
    assert!(report.graph.nodes.iter().any(|n| n.id == "env:termux"));
}

#[test]
fn detection_container() {
    let (root, ctx) = base_fixture("container");
    write(&root.join(".dockerenv"), "");
    let report = megafetch_core::collect::collect(&ctx);
    assert!(report.graph.nodes.iter().any(|n| n.id == "env:container"));
}

#[test]
fn malformed_and_truncated_inputs_do_not_panic() {
    let (root, ctx) = base_fixture("malformed");
    // malformed /proc/meminfo
    write(
        &ctx.roots.proc.join("meminfo"),
        "MemTotal: not_a_number\nMemAvailable: \n\x00\x01garbage\n",
    );
    // truncated cpuinfo
    write(
        &ctx.roots.proc.join("cpuinfo"),
        "processor\t: 0\nmodel name\t: ",
    );
    // malformed os-release
    write(
        &ctx.roots.etc.join("os-release"),
        "THIS IS NOT KV\n=broken\nNOEQUALS\nNAME=\"unterminated\n",
    );
    // malformed uptime
    write(&ctx.roots.proc.join("uptime"), "nan nope\n");
    // malformed stat
    write(
        &ctx.roots.proc.join("self/status"),
        "garbage\nUid:\t\nTracerPid:\tx\n",
    );
    // huge file (bounded read by std::fs::read_to_string still reads; but shouldn't panic)
    let huge = "A".repeat(1024 * 256);
    write(&ctx.roots.proc.join("version"), &huge);
    let report = megafetch_core::collect::collect(&ctx);
    // should produce a report, no panic; unknowns are acceptable
    assert_eq!(report.sobriety.subprocess_count, 0);
    let _ = root;
}

#[test]
fn cpu_perimeter_difference_not_conflict_fixture() {
    let (_root, ctx) = base_fixture("cpu-perimeter");
    // cpuinfo exposes 4 CPUs but affinity allows only 1 (cpu 9 listed as single)
    write(&ctx.roots.proc.join("cpuinfo"), "processor\t: 0\nmodel name\t: Test CPU\n\nprocessor\t: 1\nmodel name\t: Test CPU\n\nprocessor\t: 2\nmodel name\t: Test CPU\n\nprocessor\t: 3\nmodel name\t: Test CPU\n\n");
    write(&ctx.roots.proc.join("self/status"), "Name:\tmegafetch\nUid:\t1000\t1000\t1000\t1000\nPPid:\t1\nTracerPid:\t0\nCpus_allowed_list:\t9\n");
    let report = megafetch_core::collect::collect(&ctx);
    assert!(
        report
            .conflicts
            .iter()
            .all(|c| c.field != "cpu.affinity_allowed_count"),
        "affinité/cpuinfo est une différence de périmètre, pas un conflit: {:?}",
        report.conflicts
    );
    assert_eq!(report.cpu.affinity_allowed_count.value, Some(1));
    assert_eq!(report.cpu.affinity_allowed_count.level, Level::Lu);
    assert!(report
        .cpu
        .affinity_allowed_count
        .provenance
        .limits
        .iter()
        .any(|l| l.contains("périmètre")));
}

#[test]
fn non_utf8_env_does_not_panic() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    // Reproduit le cas Muse: variable d'env non-UTF8 (\xff\xfe) ne doit pas faire paniquer.
    let k = OsString::from("BAD");
    let v = OsString::from_vec(vec![0xff, 0xfe, b'A']);
    let env = Env::from_os_pairs(vec![(k, v)]);
    let val = env.get("BAD").expect("key present");
    assert!(val.contains('A'));
    assert!(
        val.contains('\u{FFFD}'),
        "perte UTF-8 doit être explicite (U+FFFD): {val:?}"
    );
}

#[test]
fn bounded_read_truncation_is_structured_not_in_value() {
    let root = tmpdir("bounded-structured");
    let roots = Roots::from_root(&root);
    let p = roots.proc.join("cpuinfo");
    // > 256 KiB
    let big = "processor\t: 0\nmodel name\t: Test CPU\n".repeat(20000);
    write(&p, &big);
    let rt = megafetch_core::probe::read_to_string_meta(&p).expect("read");
    assert!(rt.truncated);
    assert!(
        !rt.text.contains("[TRONQUÉ"),
        "marker must not be in content"
    );
    // field provenance must carry truncation limit
    let (_root2, ctx) = base_fixture("bounded-field");
    write(&ctx.roots.proc.join("cpuinfo"), &big);
    let report = megafetch_core::collect::collect(&ctx);
    let model = &report.cpu.model;
    let val = model.value.as_deref().unwrap_or("");
    assert!(!val.contains("[TRONQUÉ"), "value must not contain marker");
    assert!(
        model
            .provenance
            .limits
            .iter()
            .any(|l| l.contains("truncated=true")),
        "truncation limit missing: {:?}",
        model.provenance.limits
    );
}

#[test]
fn bounded_read_truncates_large_file() {
    // Conservé (nom 1-ter) : comportement corrigé 1-quater (pas de marqueur dans le contenu).
    let root = tmpdir("bounded");
    let roots = Roots::from_root(&root);
    let p = roots.proc.join("cpuinfo");
    let big = "processor\t: 0\nmodel name\t: X\n".repeat(20000);
    write(&p, &big);
    let rt = megafetch_core::probe::read_to_string_meta(&p).expect("read");
    assert!(rt.truncated);
    assert!(rt.text.len() <= 256 * 1024);
    assert!(
        !rt.text.contains("[TRONQUÉ"),
        "marker must not be in content"
    );
}

#[test]
fn elf_header_read_bounded_f08() {
    // F-08: /proc/self/exe ne doit pas être lu en entier; un gros fichier avec en-tête ELF valide suffit.
    let (_root, ctx) = base_fixture("elf-bounded");
    let mut elf = vec![0u8; 1024 * 1024]; // 1 MiB
    elf[0..4].copy_from_slice(b"\x7fELF");
    elf[4] = 2;
    elf[5] = 1;
    elf[18] = 183; // aarch64
    std::fs::write(ctx.roots.proc.join("self/exe"), &elf).unwrap();
    let report = megafetch_core::collect::collect(&ctx);
    assert_eq!(report.kernel.architecture.value.as_deref(), Some("aarch64"));
}
