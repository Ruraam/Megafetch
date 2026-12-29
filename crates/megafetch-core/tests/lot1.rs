// SPDX-License-Identifier: GPL-3.0-only

use megafetch_core::graph::NodeKind;
use megafetch_core::model::{Level, ProbeInfo, ProbeState, RedactionState};
use megafetch_core::probe::{Context, Env, PlatformCaps, Roots};
use megafetch_core::report::{field_names as F, Report};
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
        caps: PlatformCaps::detected(),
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
    write(&mp.join("memory.high"), "max\n");
    write(&mp.join("a/memory.high"), "1073741824\n"); // 1 GiB souple
    write(&mp.join("a/b/memory.high"), "max\n");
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

    // not mounted : mountinfo lisible mais aucun montage cgroup.
    let (_root, ctx) = base_fixture("e02-notmounted");
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        "20 1 0:20 / / rw - ext4 /dev/root rw\n",
    );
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

// ---------------------------------------------------------------------------
// Lot 1-septies (reliquats E-01/E-02/E-04)
// ---------------------------------------------------------------------------

#[test]
fn e01_unknown_after_truncation_is_not_indistinguishable_from_absent() {
    let cap = megafetch_core::probe::MAX_READ_BYTES;

    // cpu.model introuvable après lecture tronquée de cpuinfo.
    let (_root, ctx) = base_fixture("e01s-model");
    let mut cpuinfo = String::new();
    while cpuinfo.len() + 2 <= cap + 10 {
        cpuinfo.push_str("#\n");
    }
    write(&ctx.roots.proc.join("cpuinfo"), &cpuinfo);
    let r = megafetch_core::collect::collect(&ctx);
    assert!(r.cpu.model.value.is_none());
    assert!(
        r.cpu
            .model
            .provenance
            .limits
            .iter()
            .any(|l| l.contains("truncated=true")),
        "cpu.model INCONNU après troncature doit porter la limite: {:?}",
        r.cpu.model.provenance.limits
    );

    // cpu.affinity INCONNU après status tronqué.
    let (_root, ctx) = base_fixture("e01s-aff");
    let mut status = String::new();
    while status.len() + 12 <= cap + 10 {
        status.push_str("Filler:\t1\n");
    }
    write(&ctx.roots.proc.join("self/status"), &status);
    let r = megafetch_core::collect::collect(&ctx);
    assert!(r.cpu.affinity.value.is_none());
    assert!(r
        .cpu
        .affinity
        .provenance
        .limits
        .iter()
        .any(|l| l.contains("truncated=true")));

    // uptime : branche inconnue après lecture tronquée.
    let (_root, ctx) = base_fixture("e01s-uptime");
    let mut up = String::from("bogus ");
    while up.len() + 2 <= cap + 10 {
        up.push_str("#\n");
    }
    write(&ctx.roots.proc.join("uptime"), &up);
    let r = megafetch_core::collect::collect(&ctx);
    assert!(r.uptime.seconds.value.is_none());
    assert!(r
        .uptime
        .seconds
        .provenance
        .limits
        .iter()
        .any(|l| l.contains("truncated=true")));

    // hostname via lecture méta : troncature conservée.
    let (_root, ctx) = base_fixture("e01s-host");
    let mut host = String::from("myhost\n");
    while host.len() + 2 <= cap + 10 {
        host.push_str("#\n");
    }
    write(&ctx.roots.proc.join("sys/kernel/hostname"), &host);
    let r = megafetch_core::collect::collect(&ctx);
    assert!(r
        .context
        .hostname
        .provenance
        .limits
        .iter()
        .any(|l| l.contains("truncated=true")));

    // shell : comm du parent tronqué via lecture méta.
    let (_root, ctx) = base_fixture("e01s-shell");
    let mut comm = String::from("bash\n");
    while comm.len() + 2 <= cap + 10 {
        comm.push_str("#\n");
    }
    write(&ctx.roots.proc.join("1/comm"), &comm);
    let r = megafetch_core::collect::collect(&ctx);
    assert!(r
        .context
        .shell
        .provenance
        .limits
        .iter()
        .any(|l| l.contains("truncated=true")));
}

#[test]
fn e02_mountinfo_error_is_unreadable_never_not_mounted() {
    let (_root, ctx) = base_fixture("e02s-mountinfo-err");
    // mountinfo est un répertoire => erreur de lecture.
    fs::create_dir_all(ctx.roots.proc.join("self/mountinfo")).unwrap();
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(
        r.memory.scope_limit_source.value.as_deref(),
        Some("state=unreadable")
    );
}

#[test]
fn e02_cgroup2_without_zero_entry_is_explicit_no_v1_fallback() {
    let (_root, ctx) = base_fixture("e02s-nozero");
    let mp = ctx.roots.sys.join("fs/cgroup");
    fs::create_dir_all(&mp).unwrap();
    // cgroup2 monté + montage v1 memory présent : aucun repli v1 silencieux.
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        &format!(
            "30 1 0:26 / {} rw - cgroup2 cgroup rw\n31 1 0:27 / {} rw - cgroup memory rw\n",
            mp.display(),
            mp.display()
        ),
    );
    // aucune entrée 0:: ; une entrée v1 existe pourtant.
    write(&ctx.roots.proc.join("self/cgroup"), "1:memory:/somewhere\n");
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(
        r.memory.scope_limit_source.value.as_deref(),
        Some("state=unreadable"),
        "le repli v1 ne doit pas être silencieux quand cgroup2 est monté"
    );
}

#[test]
fn e02_multiple_cgroup2_mounts_try_candidates() {
    let (_root, ctx) = base_fixture("e02s-multi");
    let mp1 = ctx.roots.sys.join("fs/cgroup/incompatible");
    let mp2 = ctx.roots.sys.join("fs/cgroup/compatible");
    fs::create_dir_all(&mp1).unwrap();
    fs::create_dir_all(mp2.join("sub")).unwrap();
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        &format!(
            "30 1 0:26 /autre {} rw - cgroup2 cgroup rw\n31 1 0:27 / {} rw - cgroup2 cgroup rw\n",
            mp1.display(),
            mp2.display()
        ),
    );
    write(&ctx.roots.proc.join("self/cgroup"), "0::/sub\n");
    write(&mp2.join("memory.max"), "1073741824\n"); // 1 GiB au montage compatible
    write(&mp2.join("sub/memory.max"), "max\n");
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(r.memory.scope_limit_kib.value, Some(1024 * 1024));
}

#[test]
fn e02_absent_is_distinct_from_not_mounted_and_missing_is_reported() {
    // Montage présent, aucun fichier memory.max : état absent, PAS not_mounted.
    let (_root, ctx) = base_fixture("e02s-absent");
    let mp = ctx.roots.sys.join("fs/cgroup");
    fs::create_dir_all(&mp).unwrap();
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        &format!("30 1 0:26 / {} rw - cgroup2 cgroup rw\n", mp.display()),
    );
    write(&ctx.roots.proc.join("self/cgroup"), "0::/\n");
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(
        r.memory.scope_limit_source.value.as_deref(),
        Some("state=absent")
    );
    let limits = r.memory.scope_limit_kib.provenance.limits.join(" ");
    assert!(
        limits.contains("PAS not_mounted")
            || limits.contains("pas not_mounted")
            || limits.contains("n'est pas not_mounted")
    );
}

#[test]
fn e02_partial_hierarchy_missing_ancestor_reported() {
    let (_root, ctx) = base_fixture("e02s-partial");
    let mp = ctx.roots.sys.join("fs/cgroup");
    fs::create_dir_all(mp.join("a/b")).unwrap();
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        &format!("30 1 0:26 / {} rw - cgroup2 cgroup rw\n", mp.display()),
    );
    write(&ctx.roots.proc.join("self/cgroup"), "0::/a/b\n");
    // Racine avec limite, ancêtre a sans fichier, b avec max.
    write(&mp.join("memory.max"), "2147483648\n");
    write(&mp.join("a/b/memory.max"), "max\n");
    let r = megafetch_core::collect::collect(&ctx);
    // Hiérarchie partielle : le minimum visible n'est PAS une limite effective certaine.
    assert!(r.memory.scope_limit_kib.value.is_none());
    assert_eq!(
        r.memory.scope_limit_source.value.as_deref(),
        Some("state=partial")
    );
    let limits = r.memory.scope_limit_kib.provenance.limits.join(" ");
    assert!(
        limits.contains("sans fichier"),
        "ancêtre manquant non rapporté: {limits}"
    );
    assert!(
        limits.contains("minimum observé"),
        "observation partielle perdue: {limits}"
    );
    assert!(
        limits.contains("NON garanti effectif"),
        "limite présentée comme certaine: {limits}"
    );
}

#[test]
fn e01s_hostname_conflict_keeps_truncation() {
    let cap = megafetch_core::probe::MAX_READ_BYTES;
    let (_root, mut ctx) = base_fixture("e01s-host-conflict");
    let mut host = String::from("proc-host\n");
    while host.len() + 2 <= cap + 10 {
        host.push_str("#\n");
    }
    write(&ctx.roots.proc.join("sys/kernel/hostname"), &host);
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("HOSTNAME", "env-host"),
    ]);
    let r = megafetch_core::collect::collect(&ctx);
    let c = r
        .conflicts
        .iter()
        .find(|c| c.field == "context.hostname")
        .expect("conflit hostname attendu");
    let proc_cand = c
        .candidates
        .iter()
        .find(|x| x.source.contains("hostname"))
        .expect("candidat procfs");
    assert!(
        proc_cand
            .limits
            .iter()
            .any(|l| l.contains("truncated=true")),
        "candidat procfs sans limite de troncature: {:?}",
        proc_cand.limits
    );
    assert!(
        r.context
            .hostname
            .provenance
            .limits
            .iter()
            .any(|l| l.contains("truncated=true")),
        "provenance du champ en conflit sans troncature"
    );
}

#[test]
fn e01s_uname_fallback_after_truncated_procfs_keeps_limit() {
    let cap = megafetch_core::probe::MAX_READ_BYTES;
    let (_root, mut ctx) = base_fixture("e01s-uname-host");
    // Uniquement des sauts de ligne : après trim, aucune valeur, mais lecture tronquée.
    write(
        &ctx.roots.proc.join("sys/kernel/hostname"),
        &"\n".repeat(cap + 10),
    );
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
    ]);
    let r = megafetch_core::collect::collect(&ctx);
    assert!(
        r.context
            .hostname
            .provenance
            .limits
            .iter()
            .any(|l| l.contains("truncated=true")),
        "repli uname sans conservation de la troncature: {:?}",
        r.context.hostname.provenance.limits
    );
}

#[test]
fn e02s_soft_partial_hierarchy_never_unlimited() {
    let (_root, ctx) = base_fixture("e02s-soft-partial");
    let mp = ctx.roots.sys.join("fs/cgroup");
    fs::create_dir_all(mp.join("a/b")).unwrap();
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        &format!("30 1 0:26 / {} rw - cgroup2 cgroup rw\n", mp.display()),
    );
    write(&ctx.roots.proc.join("self/cgroup"), "0::/a/b\n");
    write(&mp.join("memory.max"), "max\n");
    write(&mp.join("memory.high"), "1073741824\n"); // 1 GiB sur la racine
                                                    // a manquant, b illimité.
    write(&mp.join("a/b/memory.high"), "max\n");
    let r = megafetch_core::collect::collect(&ctx);
    assert!(
        r.memory.soft_limit_kib.value.is_none(),
        "limite souple partielle ne doit pas être certaine"
    );
    assert_eq!(
        r.memory.soft_limit_source.value.as_deref(),
        Some("state=partial")
    );
    let limits = r.memory.soft_limit_kib.provenance.limits.join(" ");
    assert!(limits.contains("minimum observé"), "{limits}");
    assert!(limits.contains("NON garanti effectif"), "{limits}");
}

#[test]
fn e04_service_nodes_present_in_terminal_traversal() {
    let (_root, mut ctx) = base_fixture("e04s-service");
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("SSH_CONNECTION", "10.0.0.1 22 10.0.0.2 22"),
        ("CI", "true"),
    ]);
    let r = megafetch_core::collect::collect(&ctx);
    let ids: Vec<String> = r
        .graph
        .linearized_tree()
        .iter()
        .map(|(_, n)| n.id.clone())
        .collect();
    assert!(
        ids.iter().any(|i| i == "ctx:ssh"),
        "ctx:ssh absent du parcours: {ids:?}"
    );
    assert!(
        ids.iter().any(|i| i == "ctx:ci"),
        "ctx:ci absent du parcours: {ids:?}"
    );
}

#[test]
fn e04_sibling_layers_no_invented_edges() {
    let (root, mut ctx) = base_fixture("e04s-siblings");
    write(&root.join(".dockerenv"), "");
    ctx.env = Env::from_pairs(vec![
        ("USER", "alice"),
        ("SHELL", "/bin/bash"),
        ("TERM", "xterm"),
        ("PROOT_TMP_DIR", "/tmp/proot"),
        ("PREFIX", "/data/data/com.termux/files/usr"),
    ]);
    let r = megafetch_core::collect::collect(&ctx);
    // Aucune imbrication prouvée : aucune arête entre nœuds d'environnement.
    let between_envs = r
        .graph
        .edges
        .iter()
        .any(|e| e.from.starts_with("env:") && e.to.starts_with("env:"));
    assert!(
        !between_envs,
        "arête inventée entre environnements: {:?}",
        r.graph.edges
    );
}

#[test]
fn e04_uml_hostfs_only_is_declared_with_false_positive_label() {
    let (_root, ctx) = base_fixture("e04s-hostfs");
    write(&ctx.roots.proc.join("filesystems"), "nodev\thostfs\n");
    let r = megafetch_core::collect::collect(&ctx);
    let d = r.detections.iter().find(|d| d.name == "uml").unwrap();
    assert_eq!(d.level, Level::Declare, "hostfs seul = DÉCLARÉ, jamais LU");
    let n = r.graph.nodes.iter().find(|n| n.id == "kernel:uml").unwrap();
    assert_eq!(n.level, Level::Declare);
    assert!(
        n.label.contains("faux positif possible"),
        "libellé: {}",
        n.label
    );
}

#[test]
fn micro_soft_unreadable_keeps_missing_ancestors() {
    let (_root, ctx) = base_fixture("micro-soft-unreadable");
    let mp = ctx.roots.sys.join("fs/cgroup");
    fs::create_dir_all(mp.join("a/b/memory.high")).unwrap(); // répertoire => lecture illisible
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        &format!("30 1 0:26 / {} rw - cgroup2 cgroup rw\n", mp.display()),
    );
    write(&ctx.roots.proc.join("self/cgroup"), "0::/a/b\n");
    // memory.high absent à la racine et en a : ancêtres manquants.
    let r = megafetch_core::collect::collect(&ctx);
    // La priorité reste unreadable.
    assert_eq!(
        r.memory.soft_limit_source.value.as_deref(),
        Some("state=unreadable")
    );
    let limits = r.memory.soft_limit_kib.provenance.limits.join(" ");
    assert!(limits.contains("state=unreadable"), "{limits}");
    assert!(
        limits.contains("sans fichier"),
        "ancêtres manquants perdus: {limits}"
    );
}

// ---------------------------------------------------------------------------
// Lot M-C (M-05) — robustesse des parseurs
// ---------------------------------------------------------------------------

#[test]
fn m05_uptime_scientific_notation_never_saturates_u64_max() {
    // 1e300 : jamais de saturation silencieuse en u64::MAX LU.
    let (_root, ctx) = base_fixture("m05-uptime-exp");
    write(&ctx.roots.proc.join("uptime"), "1e300 9999.00\n");
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(r.uptime.seconds.value, None);
    assert_eq!(
        r.uptime.seconds.state,
        megafetch_core::model::FieldState::Unknown
    );
    assert_eq!(r.uptime.seconds.level, Level::Inconnu);
    let limits = r.uptime.seconds.provenance.limits.join(" ");
    assert!(limits.contains("format inattendu"), "{limits}");
    assert!(limits.contains("jamais saturé"), "{limits}");

    // Partie entière > u64::MAX : refusée, jamais bornée implicitement.
    let (_root, ctx) = base_fixture("m05-uptime-overflow");
    write(
        &ctx.roots.proc.join("uptime"),
        "18446744073709551616.00 9999.00\n",
    );
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(r.uptime.seconds.value, None);
    assert_eq!(
        r.uptime.seconds.state,
        megafetch_core::model::FieldState::Unknown
    );

    // Format valide préservé : partie entière décimale, LU.
    let (_root, ctx) = base_fixture("m05-uptime-valid");
    write(&ctx.roots.proc.join("uptime"), "1234.56 9999.00\n");
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(r.uptime.seconds.value, Some(1234));
    assert_eq!(r.uptime.seconds.level, Level::Lu);
}

#[test]
fn m05_cpuset_overlaps_deduplicated_and_separators_rejected() {
    // Chevauchement : "0-3,2-5" = 6 CPU uniques.
    let (_root, ctx) = base_fixture("m05-cpuset-overlap");
    let mut cpuinfo = String::new();
    for i in 0..8 {
        cpuinfo.push_str(&format!("processor\t: {i}\nmodel name\t: Test CPU\n\n"));
    }
    write(&ctx.roots.proc.join("cpuinfo"), &cpuinfo);
    write(
        &ctx.roots.proc.join("self/status"),
        "Name:\tmegafetch\nUid:\t1000\t1000\t1000\t1000\nPPid:\t1\nTracerPid:\t0\nCpus_allowed_list:\t0-3,2-5\n",
    );
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(r.cpu.affinity_allowed_count.value, Some(6));
    assert_eq!(r.cpu.affinity_allowed_count.level, Level::Lu);

    // Séparateurs seuls : rejetés, jamais un compte de 0.
    let (_root, ctx) = base_fixture("m05-cpuset-separators");
    write(
        &ctx.roots.proc.join("self/status"),
        "Name:\tmegafetch\nUid:\t1000\t1000\t1000\t1000\nPPid:\t1\nTracerPid:\t0\nCpus_allowed_list:\t , \n",
    );
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(r.cpu.affinity_allowed_count.value, None);
    assert_ne!(r.cpu.affinity_allowed_count.value, Some(0));
    assert_eq!(
        r.cpu.affinity_allowed_count.state,
        megafetch_core::model::FieldState::Unknown
    );
    let limits = r.cpu.affinity_allowed_count.provenance.limits.join(" ");
    assert!(
        limits.contains("affinité non lisible ou invalide"),
        "{limits}"
    );
}

#[test]
fn m05_cpu_affinity_fallback_unknown_never_cpuinfo_count() {
    let (_root, ctx) = base_fixture("m05-affinity-fallback");
    // Status sans Cpus_allowed_list ; cpuinfo expose 4 processeurs.
    write(
        &ctx.roots.proc.join("self/status"),
        "Name:\tmegafetch\nUid:\t1000\t1000\t1000\t1000\nPPid:\t1\nTracerPid:\t0\n",
    );
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(r.cpu.affinity_allowed_count.value, None);
    assert_eq!(
        r.cpu.affinity_allowed_count.state,
        megafetch_core::model::FieldState::Unknown
    );
    assert_eq!(r.cpu.affinity_allowed_count.level, Level::Inconnu);
    let limits = r.cpu.affinity_allowed_count.provenance.limits.join(" ");
    assert!(limits.contains("cpuinfo=4"), "{limits}");
    assert!(limits.contains("non publié"), "{limits}");
    assert!(
        !r.conflicts
            .iter()
            .any(|c| c.field == "cpu.affinity_allowed_count"),
        "pas de conflit inventé: {:?}",
        r.conflicts
    );
}

#[test]
fn m05_meminfo_wrong_or_missing_unit_is_never_kib() {
    // "8 MB" n'est pas 8 KiB ; l'unité kB est requise.
    let (_root, ctx) = base_fixture("m05-meminfo-unit");
    write(
        &ctx.roots.proc.join("meminfo"),
        "MemTotal: 8 MB\nMemAvailable: 4 MB\nMemFree: 2 kB\n",
    );
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(r.memory.total_kib.value, None);
    assert_eq!(
        r.memory.total_kib.state,
        megafetch_core::model::FieldState::Unknown
    );
    let limits = r.memory.total_kib.provenance.limits.join(" ");
    assert!(limits.contains("kB"), "{limits}");
    // MemAvailable invalide (MB) => repli MemFree valide en kB seulement.
    assert_eq!(r.memory.available_kib.value, Some(2));
    assert!(r.memory.available_kib.provenance.method.contains("MemFree"));
    assert!(r
        .memory
        .available_kib
        .provenance
        .limits
        .iter()
        .any(|l| l.contains("repli")));

    // Valeurs valides en kB préservées.
    let (_root, ctx) = base_fixture("m05-meminfo-valid");
    write(
        &ctx.roots.proc.join("meminfo"),
        "MemTotal: 8 kB\nMemAvailable: 4 kB\n",
    );
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(r.memory.total_kib.value, Some(8));
    assert_eq!(r.memory.available_kib.value, Some(4));
}

#[test]
fn m05_os_release_quoting_and_empty_key() {
    let content = r#"=vide
   =aussi_vide
PRETTY_NAME="Test \"Quoted\" \\ \$ \` OS"
NAME='Single \ Literal'
ID=testos
VERSION_ID="1.0"
BROKEN="unterminated
"#;
    let map = megafetch_core::probe::parse_os_release(content);
    assert!(!map.contains_key(""), "clé vide acceptée: {map:?}");
    assert!(!map.contains_key("   "), "clé blanche acceptée: {map:?}");
    assert!(!map.contains_key("BROKEN"), "guillemet non fermé accepté");
    assert_eq!(
        map.get("PRETTY_NAME").map(String::as_str),
        Some(r#"Test "Quoted" \ $ ` OS"#)
    );
    assert_eq!(
        map.get("NAME").map(String::as_str),
        Some(r#"Single \ Literal"#)
    );
    assert_eq!(map.get("ID").map(String::as_str), Some("testos"));
    assert_eq!(map.get("VERSION_ID").map(String::as_str), Some("1.0"));

    let (_root, ctx) = base_fixture("m05-os-release");
    write(&ctx.roots.etc.join("os-release"), content);
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(
        r.system.os_name.value.as_deref(),
        Some(r#"Test "Quoted" \ $ ` OS"#)
    );
    assert_eq!(r.system.os_id.value.as_deref(), Some("testos"));
    assert_eq!(r.system.os_id.level, Level::Lu);
}

fn set_elf_header(ctx: &Context, class: u8, data: u8, machine: u16) {
    let mut elf = vec![0u8; 64];
    elf[0..4].copy_from_slice(b"\x7fELF");
    elf[4] = class;
    elf[5] = data;
    let m = if data == 2 {
        machine.to_be_bytes()
    } else {
        machine.to_le_bytes()
    };
    elf[18] = m[0];
    elf[19] = m[1];
    fs::write(ctx.roots.proc.join("self/exe"), &elf).unwrap();
}

#[test]
fn m05_elf_class_endianness_and_ppc_mapping() {
    let cases: [(u8, u8, u16, &str); 6] = [
        (1, 2, 20, "powerpc"),     // EM_PPC = 32 bits
        (2, 1, 21, "powerpc64le"), // EM_PPC64 little-endian
        (2, 2, 21, "powerpc64"),   // EM_PPC64 big-endian
        (1, 1, 8, "mipsel"),       // EM_MIPS 32 LE
        (2, 2, 8, "mips64"),       // EM_MIPS 64 BE
        (2, 1, 183, "aarch64"),    // EM_AARCH64 64 LE
    ];
    for (class, data, machine, expected) in cases {
        let (_root, ctx) = base_fixture(&format!("m05-elf-{class}-{data}-{machine}"));
        set_elf_header(&ctx, class, data, machine);
        let r = megafetch_core::collect::collect(&ctx);
        assert_eq!(
            r.kernel.architecture.value.as_deref(),
            Some(expected),
            "class={class} data={data} machine={machine}"
        );
        assert!(r
            .kernel
            .architecture
            .provenance
            .source
            .ends_with("self/exe"));
    }

    // Classe incohérente ou invalide : l'en-tête n'est pas exploité, repli explicite.
    for (class, data, machine) in [(3, 1, 62), (2, 1, 40), (1, 1, 62)] {
        let (_root, ctx) = base_fixture(&format!("m05-elf-invalid-{class}-{data}-{machine}"));
        set_elf_header(&ctx, class, data, machine);
        let r = megafetch_core::collect::collect(&ctx);
        assert!(
            r.kernel
                .architecture
                .provenance
                .source
                .starts_with("compile-time"),
            "repli attendu hors ELF invalide, source={}",
            r.kernel.architecture.provenance.source
        );
    }
}

#[test]
fn m05_elf_kernel_arch_not_claimed_without_explicit_limit() {
    let (_root, ctx) = base_fixture("m05-elf-limit");
    set_elf_header(&ctx, 2, 1, 62);
    let r = megafetch_core::collect::collect(&ctx);
    assert_eq!(r.kernel.architecture.value.as_deref(), Some("x86_64"));
    assert_eq!(r.kernel.architecture.level, Level::Lu);
    let limits = r.kernel.architecture.provenance.limits.join(" ");
    assert!(limits.contains("binaire"), "{limits}");
    assert!(limits.contains("noyau hôte"), "{limits}");
    assert!(
        limits.contains("pas forcément") || limits.contains("aucune déduction"),
        "{limits}"
    );
}

fn probe_by_name<'a>(report: &'a Report, name: &str) -> &'a ProbeInfo {
    report
        .envelope
        .probes
        .iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| {
            panic!(
                "sonde {name} absente de l'inventaire: {:?}",
                report.envelope.probes
            )
        })
}

#[test]
fn m07_linux_inventory_reports_used_probes_and_no_unconditional_fallback() {
    let (_root, ctx) = base_fixture("m07-linux-inventory");
    write(
        &ctx.roots.proc.join("self/mountinfo"),
        &format!(
            "30 1 0:26 / {} rw,nosuid - cgroup2 cgroup rw\n",
            ctx.roots.sys.join("fs/cgroup").display()
        ),
    );
    write(&ctx.roots.sys.join("fs/cgroup/memory.max"), "1073741824\n");
    let report = megafetch_core::collect::collect(&ctx);

    let names: Vec<&str> = report
        .envelope
        .probes
        .iter()
        .map(|p| p.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec![
            "os-release",
            "procfs-kernel",
            "procfs-cpu",
            "procfs-meminfo",
            "cgroup-memory-limit",
            "statvfs-disk",
            "procfs-uptime",
            "env-context",
            "strat-detect",
        ],
        "sur Linux avec procfs lisible, l'inventaire contient exactement les sondes tentées"
    );
    for p in &report.envelope.probes {
        assert_eq!(p.version, "1");
        assert!(!p.detail.is_empty(), "détail manquant pour {}", p.name);
    }

    for name in [
        "os-release",
        "procfs-cpu",
        "procfs-meminfo",
        "cgroup-memory-limit",
        "procfs-uptime",
        "env-context",
        "strat-detect",
    ] {
        assert_eq!(
            probe_by_name(&report, name).state,
            ProbeState::Used,
            "sonde {name} devrait être utilisée"
        );
    }
    assert_eq!(
        probe_by_name(&report, "procfs-kernel").state,
        ProbeState::Used
    );
    let expected_disk = if PlatformCaps::detected().ffi_statvfs {
        ProbeState::Used
    } else {
        ProbeState::Disabled
    };
    assert_eq!(probe_by_name(&report, "statvfs-disk").state, expected_disk);
    assert!(
        !report
            .envelope
            .probes
            .iter()
            .any(|p| p.name == "uname-kernel" || p.name == "uname-hostname"),
        "aucun repli uname ne doit être listé quand procfs a répondu"
    );
    assert!(report.system.os_name.value.is_some());
    assert!(report.kernel.release.value.is_some());
    assert!(report.cpu.model.value.is_some());
    assert!(report.memory.total_kib.value.is_some());
    assert!(report.memory.scope_limit_kib.value.is_some());
    assert!(report.uptime.seconds.value.is_some());
    assert!(report.context.hostname.value.is_some());
}

#[test]
fn m07_disabled_ffi_guards_are_explicit_and_separate_from_procfs() {
    let (_root, mut ctx) = base_fixture("m07-disabled-ffi");
    // Procfs reste lisible : la garde ABI sur uname ne doit pas dégrader
    // l'état de la lecture procfs réussie ; le repli uname reste séparé.
    ctx.caps = PlatformCaps {
        ffi_statvfs: false,
        ffi_uname: false,
    };
    let report = megafetch_core::collect::collect(&ctx);

    let disk = probe_by_name(&report, "statvfs-disk");
    assert_eq!(disk.state, ProbeState::Disabled);
    assert!(disk.detail.contains("garde ABI"), "{}", disk.detail);

    let procfs_kernel = probe_by_name(&report, "procfs-kernel");
    assert_eq!(procfs_kernel.state, ProbeState::Used);
    assert!(
        procfs_kernel.detail.contains("lecture /proc/sys/kernel"),
        "{}",
        procfs_kernel.detail
    );
    assert!(
        !procfs_kernel.detail.contains("garde ABI"),
        "l'état/détail procfs ne doit pas mélanger la garde ABI uname: {}",
        procfs_kernel.detail
    );
    assert!(
        !report
            .envelope
            .probes
            .iter()
            .any(|p| p.name == "uname-kernel" || p.name == "uname-hostname"),
        "le repli uname ne doit pas être listé quand procfs a répondu"
    );
    assert_eq!(probe_by_name(&report, "os-release").state, ProbeState::Used);
    assert_eq!(report.kernel.release.value.as_deref(), Some("6.8.0-test"));
    assert_eq!(report.context.hostname.value.as_deref(), Some("testhost"));
    assert_eq!(report.disk.total_bytes.value, None);
}

#[test]
fn m07_disabled_ffi_with_unreadable_procfs_distinguishes_unreadable_and_disabled() {
    let (_root, mut ctx) = base_fixture("m07-disabled-ffi-unreadable");
    // Fixture Bionic simulée : procfs noyau/hostname indisponible et gardes ABI off.
    for rel in [
        "sys/kernel/ostype",
        "sys/kernel/osrelease",
        "sys/kernel/version",
        "sys/kernel/hostname",
    ] {
        fs::remove_file(ctx.roots.proc.join(rel)).unwrap();
    }
    ctx.caps = PlatformCaps {
        ffi_statvfs: false,
        ffi_uname: false,
    };
    let report = megafetch_core::collect::collect(&ctx);

    let procfs_kernel = probe_by_name(&report, "procfs-kernel");
    assert_eq!(procfs_kernel.state, ProbeState::Unreadable);
    assert!(
        !procfs_kernel.detail.contains("garde ABI"),
        "l'échec procfs ne doit pas être fusionné avec la garde ABI uname: {}",
        procfs_kernel.detail
    );

    let uname_kernel = probe_by_name(&report, "uname-kernel");
    assert_eq!(uname_kernel.state, ProbeState::Disabled);
    assert!(
        uname_kernel.detail.contains("garde ABI"),
        "{}",
        uname_kernel.detail
    );

    let uname_hostname = probe_by_name(&report, "uname-hostname");
    assert_eq!(uname_hostname.state, ProbeState::Disabled);
    assert!(
        uname_hostname.detail.contains("garde ABI"),
        "{}",
        uname_hostname.detail
    );

    for name in [
        "statvfs-disk",
        "procfs-kernel",
        "uname-kernel",
        "uname-hostname",
    ] {
        assert_ne!(
            probe_by_name(&report, name).state,
            ProbeState::Used,
            "aucune sonde FFI/noyau ne doit être annoncée utilisée sur plateforme désactivée: {name}"
        );
    }
    assert_eq!(probe_by_name(&report, "os-release").state, ProbeState::Used);
    assert_eq!(report.kernel.release.value, None);
    assert_eq!(report.kernel.name.value, None);
    assert_eq!(report.disk.total_bytes.value, None);
    assert_eq!(report.context.hostname.value, None);
}

#[test]
fn m07_unreadable_attempted_probes_are_explicit() {
    let (_root, mut ctx) = base_fixture("m07-unreadable");
    for rel in [
        "sys/kernel/ostype",
        "sys/kernel/osrelease",
        "sys/kernel/version",
        "sys/kernel/hostname",
        "cpuinfo",
        "self/status",
        "meminfo",
        "1/cgroup",
        "self/cgroup",
        "self/mountinfo",
        "uptime",
    ] {
        let _ = fs::remove_file(ctx.roots.proc.join(rel));
    }
    let _ = fs::remove_file(ctx.roots.etc.join("os-release"));
    let _ = fs::remove_file(ctx.roots.root.join("usr/lib/os-release"));
    ctx.env = Env::from_pairs(vec![]);
    ctx.ppid = None;
    ctx.euid = None;
    ctx.cwd_error = Some("getcwd a échoué: test M-07".into());

    let report = megafetch_core::collect::collect(&ctx);
    for name in [
        "os-release",
        "procfs-kernel",
        "procfs-cpu",
        "procfs-meminfo",
        "cgroup-memory-limit",
        "procfs-uptime",
        "env-context",
        "strat-detect",
    ] {
        let probe = probe_by_name(&report, name);
        assert_eq!(
            probe.state,
            ProbeState::Unreadable,
            "sonde {name} tentée en échec doit être illisible: {}",
            probe.detail
        );
        assert!(!probe.detail.is_empty());
    }
    // getcwd en échec : statvfs(3) n'a jamais été tenté, la sonde ne doit pas
    // être inscrite comme si l'appel avait été tenté puis avait échoué.
    assert!(
        !report
            .envelope
            .probes
            .iter()
            .any(|p| p.name == "statvfs-disk"),
        "statvfs-disk ne doit pas être inventée sans appel: {:?}",
        report.envelope.probes
    );
    assert_eq!(report.disk.total_bytes.value, None);
    assert!(report
        .disk
        .scope_path
        .provenance
        .limits
        .iter()
        .any(|l| l.contains("getcwd")));

    // Les gardes ABI restent distinguables de l'échec de lecture tenté.
    let (_root2, mut ctx2) = base_fixture("m07-unreadable-vs-disabled");
    ctx2.caps = PlatformCaps {
        ffi_statvfs: false,
        ffi_uname: false,
    };
    let report2 = megafetch_core::collect::collect(&ctx2);
    assert_eq!(
        probe_by_name(&report2, "statvfs-disk").state,
        ProbeState::Disabled
    );
    assert_eq!(
        probe_by_name(&report2, "os-release").state,
        ProbeState::Used
    );
}

#[test]
fn m07_statvfs_disabled_and_attempted_failure_are_distinct() {
    let (_root, mut ctx) = base_fixture("m07-statvfs-states");
    ctx.cwd = ctx.roots.root.join("chemin-inexistant-m07");
    ctx.caps.ffi_statvfs = false;
    let report = megafetch_core::collect::collect(&ctx);
    let disabled = probe_by_name(&report, "statvfs-disk");
    assert_eq!(disabled.state, ProbeState::Disabled);
    assert!(disabled.detail.contains("garde ABI"), "{}", disabled.detail);
    assert_eq!(report.disk.total_bytes.value, None);

    if cfg!(all(
        target_os = "linux",
        target_pointer_width = "64",
        any(target_arch = "aarch64", target_arch = "x86_64")
    )) {
        ctx.caps.ffi_statvfs = true;
        let report = megafetch_core::collect::collect(&ctx);
        let failed = probe_by_name(&report, "statvfs-disk");
        assert_eq!(failed.state, ProbeState::Unreadable);
        assert!(
            failed.detail.contains("tenté") || failed.detail.contains("échec"),
            "{}",
            failed.detail
        );
        assert_eq!(report.disk.total_bytes.value, None);
    }
}

#[test]
fn m07_uname_fallback_entries_appear_only_when_attempted() {
    let (_root, ctx) = base_fixture("m07-uname-fallback");
    for rel in [
        "sys/kernel/ostype",
        "sys/kernel/osrelease",
        "sys/kernel/version",
        "sys/kernel/hostname",
    ] {
        fs::remove_file(ctx.roots.proc.join(rel)).unwrap();
    }
    let report = megafetch_core::collect::collect(&ctx);
    let procfs_kernel = probe_by_name(&report, "procfs-kernel");
    assert_eq!(procfs_kernel.state, ProbeState::Unreadable);
    assert!(
        procfs_kernel.detail.contains("sans valeur exploitable")
            || procfs_kernel.detail.contains("illisible"),
        "{}",
        procfs_kernel.detail
    );
    assert!(
        !procfs_kernel.detail.contains("repli uname")
            && !procfs_kernel.detail.contains("garde ABI"),
        "le détail procfs ne doit pas mélanger le repli uname: {}",
        procfs_kernel.detail
    );
    let expected = if PlatformCaps::detected().ffi_uname {
        ProbeState::Used
    } else {
        ProbeState::Disabled
    };
    assert_eq!(probe_by_name(&report, "uname-kernel").state, expected);
    assert_eq!(probe_by_name(&report, "uname-hostname").state, expected);
    if expected == ProbeState::Used {
        let uname_kernel = probe_by_name(&report, "uname-kernel");
        assert!(
            uname_kernel.detail.contains("repli syscall:uname(2)"),
            "{}",
            uname_kernel.detail
        );
        assert_eq!(report.kernel.release.provenance.source, "syscall:uname");
        assert_eq!(report.context.hostname.provenance.source, "syscall:uname");
        assert!(report.kernel.release.value.is_some());
        assert!(report.context.hostname.value.is_some());
    } else {
        let uname_kernel = probe_by_name(&report, "uname-kernel");
        assert!(
            uname_kernel.detail.contains("garde ABI"),
            "{}",
            uname_kernel.detail
        );
        assert_eq!(report.kernel.release.value, None);
        assert_eq!(report.context.hostname.value, None);
    }
}

#[test]
fn m07_strat_negative_detection_vs_absent_data() {
    // Lectures procfs réussies, aucune signature : détection négative observée.
    let (_root, ctx) = base_fixture("m07-strat-negative");
    let report = megafetch_core::collect::collect(&ctx);
    let negative = probe_by_name(&report, "strat-detect");
    assert_eq!(negative.state, ProbeState::Used);
    assert!(
        negative.detail.contains("détection négative observée"),
        "{}",
        negative.detail
    );
    assert!(
        negative.detail.contains("lectures réussies"),
        "{}",
        negative.detail
    );
    assert!(report.detections.is_empty());

    // Toutes les sources de strat-detect sont absentes/illisibles et l'env est vide :
    // absence totale de données => illisible, jamais utilisée par défaut.
    let (_root, mut ctx) = base_fixture("m07-strat-absent");
    for rel in [
        "self/maps",
        "self/status",
        "version",
        "filesystems",
        "1/cgroup",
        "self/cgroup",
    ] {
        let _ = fs::remove_file(ctx.roots.proc.join(rel));
    }
    ctx.env = Env::from_pairs(vec![]);
    let report = megafetch_core::collect::collect(&ctx);
    let absent = probe_by_name(&report, "strat-detect");
    assert_eq!(absent.state, ProbeState::Unreadable);
    assert!(
        absent.detail.contains("absence totale de données"),
        "{}",
        absent.detail
    );
    assert!(report.detections.is_empty());

    // Fichiers lisibles mais vides : aucune donnée exploitable non plus.
    let (_root, mut ctx) = base_fixture("m07-strat-empty");
    for rel in [
        "self/maps",
        "self/status",
        "version",
        "filesystems",
        "1/cgroup",
        "self/cgroup",
    ] {
        write(&ctx.roots.proc.join(rel), "\n");
    }
    ctx.env = Env::from_pairs(vec![]);
    let report = megafetch_core::collect::collect(&ctx);
    let empty = probe_by_name(&report, "strat-detect");
    assert_eq!(empty.state, ProbeState::Unreadable);
    assert!(
        empty.detail.contains("lectures vides") || empty.detail.contains("absence totale"),
        "{}",
        empty.detail
    );
}

#[test]
fn m07_readable_but_inexploitable_os_release_is_not_used() {
    for (label, content) in [
        ("vide", ""),
        (
            "malforme",
            "THIS IS NOT KV\n=broken\nNOEQUALS\nNAME=\"unterminated\n",
        ),
        ("sans_champ_utile", "HOME_URL=https://example.invalid\n"),
        ("blanc_seul", "PRETTY_NAME=\"   \"\nID=\"\"\n"),
    ] {
        let (_root, ctx) = base_fixture(&format!("m07-osr-{label}"));
        write(&ctx.roots.etc.join("os-release"), content);
        let report = megafetch_core::collect::collect(&ctx);
        let probe = probe_by_name(&report, "os-release");
        assert_eq!(
            probe.state,
            ProbeState::Unreadable,
            "{label}: lecture lisible mais inexploitable ne doit pas être utilisée: {}",
            probe.detail
        );
        assert!(
            probe.detail.contains("sans champ exploitable"),
            "{label}: {}",
            probe.detail
        );
        assert!(report.system.os_name.value.is_none());
        assert!(report.system.os_version.value.is_none());
        assert!(report.system.os_id.value.is_none());
    }

    // Un champ vide n'empêche pas un autre champ valide de rendre la source exploitable.
    let (_root, ctx) = base_fixture("m07-osr-empty-pretty");
    write(
        &ctx.roots.etc.join("os-release"),
        "PRETTY_NAME=\"\"\nNAME=TestOS\n",
    );
    let report = megafetch_core::collect::collect(&ctx);
    assert_eq!(probe_by_name(&report, "os-release").state, ProbeState::Used);
    assert_eq!(report.system.os_name.value.as_deref(), Some("TestOS"));
}

#[test]
fn m07_readable_meminfo_without_valid_field_is_not_used() {
    for (label, content) in [
        ("vide", ""),
        (
            "malforme",
            "MemTotal: not_a_number\nMemAvailable: \n\x00garbage\n",
        ),
        ("mauvaise_unite", "MemTotal: 8 MB\nMemAvailable: 4 MB\n"),
    ] {
        let (_root, ctx) = base_fixture(&format!("m07-meminfo-{label}"));
        write(&ctx.roots.proc.join("meminfo"), content);
        let report = megafetch_core::collect::collect(&ctx);
        let probe = probe_by_name(&report, "procfs-meminfo");
        assert_eq!(
            probe.state,
            ProbeState::Unreadable,
            "{label}: {}",
            probe.detail
        );
        assert!(
            probe.detail.contains("aucun champ valide"),
            "{label}: {}",
            probe.detail
        );
        assert!(report.memory.total_kib.value.is_none());
        assert!(report.memory.available_kib.value.is_none());
    }
}

#[test]
fn m07_readable_empty_procfs_kernel_is_not_used() {
    for (label, content) in [("vide", ""), ("blanc", " \n\t\n")] {
        let (_root, ctx) = base_fixture(&format!("m07-kernel-{label}"));
        for rel in [
            "sys/kernel/ostype",
            "sys/kernel/osrelease",
            "sys/kernel/version",
        ] {
            write(&ctx.roots.proc.join(rel), content);
        }
        let report = megafetch_core::collect::collect(&ctx);
        let probe = probe_by_name(&report, "procfs-kernel");
        assert_eq!(
            probe.state,
            ProbeState::Unreadable,
            "{label}: {}",
            probe.detail
        );
        assert!(
            probe.detail.contains("sans valeur exploitable"),
            "{label}: {}",
            probe.detail
        );
        assert!(report.kernel.name.value.is_none());
        assert!(report.kernel.release.value.is_none());
        assert!(report.kernel.version.value.is_none());
        assert!(
            !report
                .envelope
                .probes
                .iter()
                .any(|p| p.name == "uname-kernel"),
            "lecture vide sans erreur: aucun repli uname tenté"
        );
    }
}

#[test]
fn m07_readable_cpu_without_exploitable_info_is_not_used() {
    for (label, cpuinfo) in [
        ("vide", ""),
        ("malforme", "garbage\nprocessor\nmodel name\t: \n"),
    ] {
        let (_root, ctx) = base_fixture(&format!("m07-cpu-{label}"));
        write(&ctx.roots.proc.join("cpuinfo"), cpuinfo);
        write(
            &ctx.roots.proc.join("self/status"),
            "Name:\tmegafetch\nUid:\t1000\t1000\t1000\t1000\nPPid:\t1\nTracerPid:\t0\n",
        );
        let report = megafetch_core::collect::collect(&ctx);
        let probe = probe_by_name(&report, "procfs-cpu");
        assert_eq!(
            probe.state,
            ProbeState::Unreadable,
            "{label}: {}",
            probe.detail
        );
        assert!(
            probe.detail.contains("sans information exploitable"),
            "{label}: {}",
            probe.detail
        );
        assert!(report.cpu.model.value.is_none());
        assert!(report.cpu.affinity.value.is_none());
        assert!(report.cpu.affinity_allowed_count.value.is_none());
    }
}

#[test]
fn m07_statvfs_missing_cwd_does_not_invent_attempt() {
    let (_root, mut ctx) = base_fixture("m07-statvfs-cwd-error");
    ctx.cwd = PathBuf::new();
    ctx.cwd_error = Some("getcwd a échoué: test M-07".into());
    ctx.caps.ffi_statvfs = true;
    let report = megafetch_core::collect::collect(&ctx);
    assert!(
        !report
            .envelope
            .probes
            .iter()
            .any(|p| p.name == "statvfs-disk"),
        "aucun appel statvfs tenté sans cwd: {:?}",
        report.envelope.probes
    );
    assert!(report.disk.total_bytes.value.is_none());
    assert!(report.disk.free_bytes.value.is_none());
    assert!(report.disk.source.value.is_none());
    assert!(report
        .disk
        .scope_path
        .provenance
        .limits
        .iter()
        .any(|l| l.contains("getcwd")));
}
