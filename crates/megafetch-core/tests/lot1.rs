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
        cwd_error: None,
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
    // Montage cgroup2 visible à la racine, hiérarchie résolue via mountinfo (E-02).
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        &format!(
            "30 1 0:26 / {} rw,nosuid - cgroup2 cgroup rw\n",
            ctx.roots.sys.join("fs/cgroup").display()
        ),
    );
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
    // État conflit explicite, plus jamais INCONNU pour deux valeurs connues (E-03).
    assert_eq!(
        report.context.hostname.state,
        megafetch_core::model::FieldState::Conflict
    );
    assert_eq!(report.context.hostname.level, Level::Declare);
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
    // Aucune couche d'isolation détectée : pas de nœud env:*, chaîne shell -> noyau.
    assert!(!report.graph.nodes.iter().any(|n| n.id.starts_with("env:")));
    assert!(report.detections.is_empty());
    assert!(report
        .graph
        .edges
        .iter()
        .any(|e| e.from == "shell" && e.to == "kernel"));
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
    // UML = noyau, pas un environnement : noyau UML distinct du noyau hôte.
    assert!(report.graph.nodes.iter().any(|n| n.id == "kernel:uml"));
    assert!(report.graph.nodes.iter().any(|n| n.id == "kernel"));
    assert!(report.graph.nodes.iter().any(|n| n.kind == NodeKind::Host));
    assert!(report.detections.iter().any(|d| d.name == "uml"));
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

// ---------------------------------------------------------------------------
// Lot 1-sexies (E-01 à E-06)
// ---------------------------------------------------------------------------

fn set_fd_link(ctx: &Context, fd: &str, target: &str) {
    let d = ctx.roots.proc.join("self/fd");
    fs::create_dir_all(&d).unwrap();
    let p = d.join(fd);
    let _ = fs::remove_file(&p);
    std::os::unix::fs::symlink(target, &p).unwrap();
}

#[test]
fn e01_exact_offsets_never_parse_partial_line() {
    let cap = megafetch_core::probe::MAX_READ_BYTES;
    let (_root, ctx) = base_fixture("e01-offsets");
    // Construction : lignes complètes jusqu'à cap-4, puis une ligne MemTotal coupée.
    let mut content = String::new();
    while content.len() + 14 <= cap - 5 {
        content.push_str("Filler: 1 kB\n");
    }
    let rem = cap - 4 - content.len();
    content.push_str(&"X".repeat(rem));
    content.push('\n');
    content.push_str("MemTotal:       123456 kB\n");
    assert!(content.len() > cap);
    write(&ctx.roots.proc.join("meminfo"), &content);

    let report = megafetch_core::collect::collect(&ctx);
    assert!(
        report.memory.total_kib.value.is_none(),
        "une ligne inachevée ne doit jamais être parsée"
    );
    assert!(report
        .memory
        .total_kib
        .provenance
        .limits
        .iter()
        .any(|l| l.contains("truncated=true")));
    // Agrégation dans l'enveloppe.
    assert!(report
        .envelope
        .limitations
        .iter()
        .any(|l| l.contains("troncature de lecture")));
}

#[test]
fn e01_cpu_list_and_status_truncated_propagated() {
    let cap = megafetch_core::probe::MAX_READ_BYTES;
    let (_root, ctx) = base_fixture("e01-cpu");
    let mut status = String::new();
    while status.len() + 12 <= cap - 6 {
        status.push_str("Filler:\t1\n");
    }
    let rem = cap - 5 - status.len();
    status.push_str(&"Y".repeat(rem));
    status.push('\n');
    status.push_str("Cpus_allowed_list:\t0-3\n");
    assert!(status.len() > cap);
    write(&ctx.roots.proc.join("self/status"), &status);

    let report = megafetch_core::collect::collect(&ctx);
    assert!(report.cpu.affinity.value.is_none());
    assert!(
        report
            .cpu
            .affinity_allowed_count
            .provenance
            .limits
            .iter()
            .any(|l| l.contains("truncated=true")),
        "limite de troncature non propagée à affinity_allowed_count"
    );
}

#[test]
fn e01_os_release_and_kernel_truncated() {
    let cap = megafetch_core::probe::MAX_READ_BYTES;
    let (_root, ctx) = base_fixture("e01-os");
    // os-release : ID coupé.
    let mut osr = String::new();
    while osr.len() + 2 <= cap - 4 {
        osr.push_str("#\n");
    }
    let rem = cap - 3 - osr.len();
    osr.push_str(&"Z".repeat(rem));
    osr.push('\n');
    osr.push_str("ID=valeur_cachee\n");
    assert!(osr.len() > cap);
    write(&ctx.roots.etc.join("os-release"), &osr);

    // /proc/sys/kernel/osrelease : ligne coupée.
    let mut rel = String::new();
    while rel.len() + 2 <= cap - 2 {
        rel.push_str("#\n");
    }
    let rem = cap - 1 - rel.len();
    rel.push_str(&"W".repeat(rem));
    rel.push('\n');
    rel.push_str("Linux 6.0-secret\n");
    assert!(rel.len() > cap);
    write(&ctx.roots.proc.join("sys/kernel/osrelease"), &rel);

    let report = megafetch_core::collect::collect(&ctx);
    assert!(report.system.os_id.value.is_none());
    assert!(report
        .system
        .os_id
        .provenance
        .limits
        .iter()
        .any(|l| l.contains("truncated=true")));
    if let Some(v) = &report.kernel.release.value {
        assert!(
            !v.contains("Linux 6.0-secret"),
            "ligne inachevée parsée: {v}"
        );
    }
}

#[test]
fn e02_cgroup_hierarchy_min_of_finite_ancestors() {
    let (_root, ctx) = base_fixture("e02-hier");
    let mp = ctx.roots.sys.join("fs/cgroup");
    fs::create_dir_all(mp.join("a/b")).unwrap();
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        &format!(
            "30 1 0:26 / {} rw,nosuid - cgroup2 cgroup rw\n",
            mp.display()
        ),
    );
    write(&ctx.roots.proc.join("self/cgroup"), "0::/a/b\n");
    write(&mp.join("memory.max"), "4294967296\n"); // 4 GiB
    write(&mp.join("a/memory.max"), "2147483648\n"); // 2 GiB
    write(&mp.join("a/b/memory.max"), "max\n");
    write(&mp.join("a/memory.high"), "1073741824\n"); // 1 GiB souple
    let report = megafetch_core::collect::collect(&ctx);
    assert_eq!(report.memory.scope_limit_kib.value, Some(2 * 1024 * 1024));
    assert_eq!(report.memory.soft_limit_kib.value, Some(1024 * 1024));
    assert!(report
        .memory
        .scope_limit_source
        .value
        .as_deref()
        .unwrap_or("")
        .contains("state=limited"));
}

#[test]
fn e02_cgroup_unlimited_unreadable_not_mounted_outside() {
    // unlimited
    let (_root, ctx) = base_fixture("e02-unlimited");
    let mp = ctx.roots.sys.join("fs/cgroup");
    fs::create_dir_all(&mp).unwrap();
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        &format!("30 1 0:26 / {} rw - cgroup2 cgroup rw\n", mp.display()),
    );
    write(&ctx.roots.proc.join("self/cgroup"), "0::/\n");
    write(&mp.join("memory.max"), "max\n");
    let r = megafetch_core::collect::collect(&ctx);
    assert!(r.memory.scope_limit_kib.value.is_none());
    assert_eq!(
        r.memory.scope_limit_source.value.as_deref(),
        Some("state=unlimited")
    );

    // unreadable : memory.max est un répertoire.
    let (_root, ctx) = base_fixture("e02-unreadable");
    let mp = ctx.roots.sys.join("fs/cgroup");
    fs::create_dir_all(mp.join("memory.max")).unwrap();
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        &format!("30 1 0:26 / {} rw - cgroup2 cgroup rw\n", mp.display()),
    );
    write(&ctx.roots.proc.join("self/cgroup"), "0::/\n");
    let r = megafetch_core::collect::collect(&ctx);
    assert!(r.memory.scope_limit_kib.value.is_none());
    assert!(r
        .memory
        .scope_limit_source
        .value
        .as_deref()
        .unwrap_or("")
        .contains("state=unreadable"));

    // not mounted
    let (_root, ctx) = base_fixture("e02-notmounted");
    let r = megafetch_core::collect::collect(&ctx);
    assert!(r.memory.scope_limit_kib.value.is_none());
    assert_eq!(
        r.memory.scope_limit_source.value.as_deref(),
        Some("state=not_mounted")
    );

    // outside visible hierarchy
    let (_root, ctx) = base_fixture("e02-outside");
    let mp = ctx.roots.sys.join("fs/cgroup");
    fs::create_dir_all(&mp).unwrap();
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        &format!(
            "30 1 0:26 /visible {} rw - cgroup2 cgroup rw\n",
            mp.display()
        ),
    );
    write(&ctx.roots.proc.join("self/cgroup"), "0::/other\n");
    let r = megafetch_core::collect::collect(&ctx);
    assert!(r.memory.scope_limit_kib.value.is_none());
    assert_eq!(
        r.memory.scope_limit_source.value.as_deref(),
        Some("state=outside_visible_hierarchy")
    );
}

#[test]
fn e02_memory_high_is_separate_soft_limit() {
    let (_root, ctx) = base_fixture("e02-soft");
    let mp = ctx.roots.sys.join("fs/cgroup");
    fs::create_dir_all(&mp).unwrap();
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        &format!("30 1 0:26 / {} rw - cgroup2 cgroup rw\n", mp.display()),
    );
    write(&ctx.roots.proc.join("self/cgroup"), "0::/\n");
    write(&mp.join("memory.max"), "max\n");
    write(&mp.join("memory.high"), "536870912\n"); // 512 MiB
    let r = megafetch_core::collect::collect(&ctx);
    assert!(
        r.memory.scope_limit_kib.value.is_none(),
        "limite dure illimitée"
    );
    assert_eq!(r.memory.soft_limit_kib.value, Some(512 * 1024));
}

#[test]
fn e03_terminal_split_type_and_tty_no_pseudo_conflict() {
    let (_root, ctx) = base_fixture("e03-split");
    set_fd_link(&ctx, "0", "/dev/pts/1");
    let mut ctx = ctx;
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm-256color"),
    ]);
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(r.context.terminal_type.level, Level::Declare);
    assert_eq!(
        r.context.terminal_type.value.as_deref(),
        Some("TERM=xterm-256color")
    );
    assert_eq!(r.context.tty_path.level, Level::Lu);
    assert_eq!(r.context.tty_path.value.as_deref(), Some("/dev/pts/1"));
    assert!(r
        .conflicts
        .iter()
        .all(|c| c.field != "context.terminal_type" && c.field != "context.tty_path"));
}

#[test]
fn e03_term_without_tty_is_not_a_conflict() {
    let (_root, ctx) = base_fixture("e03-notty");
    // aucun fd tty, TERM interactif : champs séparés, aucun pseudo-conflit.
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(r.context.terminal_type.level, Level::Declare);
    assert_eq!(
        r.context.tty_path.state,
        megafetch_core::model::FieldState::Unknown
    );
    assert!(r.conflicts.iter().all(|c| c.field != "context.tty_path"));
}

#[test]
fn e03_real_tty_conflict_is_explicit() {
    let (_root, ctx) = base_fixture("e03-conflict");
    set_fd_link(&ctx, "0", "/dev/pts/1");
    set_fd_link(&ctx, "1", "/dev/pts/2");
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(
        r.context.tty_path.state,
        megafetch_core::model::FieldState::Conflict
    );
    assert_eq!(r.context.tty_path.level, Level::Lu);
    let c = r
        .conflicts
        .iter()
        .find(|c| c.field == "context.tty_path")
        .expect("conflit tty explicite attendu");
    assert_eq!(c.candidates.len(), 2);
}

#[test]
fn e04_all_detected_layers_are_nodes() {
    // PRoot + conteneur + Termux co-détectés : aucun élu par priorité exclusive.
    let (root, mut ctx) = base_fixture("e04-multi");
    write(&root.join(".dockerenv"), "");
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("PROOT_TMP_DIR", "/tmp/proot"),
        ("PREFIX", "/data/data/com.termux/files/usr"),
    ]);
    let r = megafetch_core::collect::collect(&ctx);
    for id in ["env:proot", "env:container", "env:termux"] {
        assert!(
            r.graph.nodes.iter().any(|n| n.id == id),
            "couche perdue: {id}"
        );
    }
    for name in ["proot", "conteneur", "termux"] {
        assert!(
            r.detections.iter().any(|d| d.name == name),
            "détection absente du rapport: {name}"
        );
    }
}

#[test]
fn e04_uml_and_termux_coexist() {
    let (_root, ctx) = base_fixture("e04-uml-termux");
    write(
        &ctx.roots.proc.join("version"),
        "Linux version 6.8.0 (user@host) (gcc) #1 User Mode Linux\n",
    );
    write(&ctx.roots.proc.join("filesystems"), "nodev\thostfs\n");
    let mut ctx = ctx;
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("PREFIX", "/data/data/com.termux/files/usr"),
    ]);
    let r = megafetch_core::collect::collect(&ctx);
    for id in ["kernel:uml", "kernel", "host", "env:termux"] {
        assert!(
            r.graph.nodes.iter().any(|n| n.id == id),
            "nœud manquant: {id}"
        );
    }
    assert!(r.detections.iter().any(|d| d.name == "uml"));
    assert!(r.detections.iter().any(|d| d.name == "termux"));
}

#[test]
fn e04_nesting_only_when_proven() {
    // Sans preuve : aucune arête runs_on PRoot -> Termux.
    let (_root, mut ctx) = base_fixture("e04-noproof");
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("PROOT_TMP_DIR", "/tmp/proot"),
        ("PREFIX", "/data/data/com.termux/files/usr"),
    ]);
    let r = megafetch_core::collect::collect(&ctx);
    assert!(!r
        .graph
        .edges
        .iter()
        .any(|e| e.from == "env:proot" && e.to == "env:termux" && e.kind.as_str() == "runs_on"));

    // Avec preuve (chemin PRoot sous le préfixe Termux) : arête présente.
    let (_root, mut ctx) = base_fixture("e04-proof");
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("PROOT_TMP_DIR", "/data/data/com.termux/files/usr/tmp"),
        ("PREFIX", "/data/data/com.termux/files/usr"),
    ]);
    let r = megafetch_core::collect::collect(&ctx);
    assert!(r
        .graph
        .edges
        .iter()
        .any(|e| e.from == "env:proot" && e.to == "env:termux" && e.kind.as_str() == "runs_on"));
}

#[test]
fn e04_linearization_is_deterministic_explicit_traversal() {
    let (_root, ctx) = base_fixture("e04-lin");
    let r = megafetch_core::collect::collect(&ctx);
    let a: Vec<String> = r
        .graph
        .linearized_tree()
        .iter()
        .map(|(d, n)| format!("{d}:{}", n.id))
        .collect();
    let b: Vec<String> = r
        .graph
        .linearized_tree()
        .iter()
        .map(|(d, n)| format!("{d}:{}", n.id))
        .collect();
    assert_eq!(a, b);
    assert_eq!(a.first().map(|s| s.as_str()), Some("0:terminal"));
    assert!(a.iter().any(|s| s.starts_with("1:shell")));
    assert!(a.iter().any(|s| s.contains("beyond")));
}

#[test]
fn e05_env_only_is_declared_never_read() {
    let (_root, mut ctx) = base_fixture("e05-env");
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("PROOT_TMP_DIR", "/tmp/proot"),
        ("PREFIX", "/data/data/com.termux/files/usr"),
    ]);
    let r = megafetch_core::collect::collect(&ctx);
    let proot = r.detections.iter().find(|d| d.name == "proot").unwrap();
    let termux = r.detections.iter().find(|d| d.name == "termux").unwrap();
    assert_eq!(proot.level, Level::Declare);
    assert_eq!(termux.level, Level::Declare);
}

#[test]
fn e05_container_zero_rejected() {
    let (_root, mut ctx) = base_fixture("e05-container0");
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("container", "0"),
    ]);
    let r = megafetch_core::collect::collect(&ctx);
    assert!(!r.detections.iter().any(|d| d.name == "conteneur"));
}

#[test]
fn e05_uml_signature_is_precise() {
    let (_root, ctx) = base_fixture("e05-uml");
    // "umbrella" contient "uml" : ne doit pas déclencher UML.
    write(
        &ctx.roots.proc.join("version"),
        "Linux version 6.8.0 umbrella-test\n",
    );
    let r = megafetch_core::collect::collect(&ctx);
    assert!(!r.detections.iter().any(|d| d.name == "uml"));
}

#[test]
fn e05_edge_level_is_min_of_connected_levels() {
    let (_root, ctx) = base_fixture("e05-min");
    let r = megafetch_core::collect::collect(&ctx);
    // terminal_type = DÉCLARÉ (env), shell = 0 (aucun shell dans le fixture -> INCONNU? on vérifie le principe)
    let e = r
        .graph
        .edges
        .iter()
        .find(|e| e.from == "terminal" && e.to == "shell")
        .unwrap();
    let from = r.graph.nodes.iter().find(|n| n.id == "terminal").unwrap();
    let to = r.graph.nodes.iter().find(|n| n.id == "shell").unwrap();
    assert_eq!(e.level, from.level.min(to.level));
}

#[test]
fn e05_kernel_fallback_provenance_is_used_in_graph() {
    let (root, ctx) = base_fixture("e05-uname");
    fs::remove_file(root.join("proc/sys/kernel/ostype")).unwrap();
    fs::remove_file(root.join("proc/sys/kernel/osrelease")).unwrap();
    fs::remove_file(root.join("proc/sys/kernel/version")).unwrap();
    let r = megafetch_core::collect::collect(&ctx);
    // Sur Linux, le repli uname(2) doit fournir le noyau et la provenance réelle.
    assert_eq!(r.kernel.release.provenance.source, "syscall:uname");
    let e = r
        .graph
        .edges
        .iter()
        .find(|e| e.from == "shell" || e.from == "env:proot" || e.from == "env:container")
        .unwrap();
    assert!(
        e.provenance.source.contains("syscall:uname"),
        "provenance d'arête doit refléter l'observation réelle: {}",
        e.provenance.source
    );
}

#[test]
fn e05_cwd_failure_is_unknown_not_root() {
    let (_root, mut ctx) = base_fixture("e05-cwd");
    ctx.cwd = std::path::PathBuf::new();
    ctx.cwd_error = Some("getcwd a échoué: test".into());
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(
        r.disk.scope_path.state,
        megafetch_core::model::FieldState::Unknown
    );
    assert!(r.disk.scope_path.value.is_none());
    assert!(r
        .disk
        .scope_path
        .provenance
        .limits
        .iter()
        .any(|l| l.contains("getcwd")));
}

#[test]
fn e05_os_release_source_is_real_path() {
    let (root, ctx) = base_fixture("e05-osrel");
    fs::remove_file(root.join("etc/os-release")).unwrap();
    write(
        &ctx.roots.root.join("usr/lib/os-release"),
        "ID=usrlib\nPRETTY_NAME=\"UsrLib OS\"\n",
    );
    let r = megafetch_core::collect::collect(&ctx);
    assert!(r
        .system
        .os_name
        .provenance
        .source
        .contains("usr/lib/os-release"));
    assert_eq!(r.system.os_name.value.as_deref(), Some("UsrLib OS"));
}

#[test]
fn e05_stronger_index_raises_level_above_env_only() {
    // Env seule = DÉCLARÉ.
    let (_root, mut ctx) = base_fixture("e05-strong-env");
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("PREFIX", "/data/data/com.termux/files/usr"),
    ]);
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(
        r.detections
            .iter()
            .find(|d| d.name == "termux")
            .unwrap()
            .level,
        Level::Declare
    );

    // Indice non-env (chemin réel présent) = LU, jamais écrasé par une détection DÉCLARÉE.
    let (_root, mut ctx) = base_fixture("e05-strong-path");
    fs::create_dir_all(ctx.roots.root.join("data/data/com.termux/files/usr")).unwrap();
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("PREFIX", "/data/data/com.termux/files/usr"),
    ]);
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(
        r.detections
            .iter()
            .find(|d| d.name == "termux")
            .unwrap()
            .level,
        Level::Lu
    );
}
