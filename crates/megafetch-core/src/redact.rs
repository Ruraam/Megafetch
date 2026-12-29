// SPDX-License-Identifier: GPL-3.0-only

/// Vérifie si un champ nommé est autorisé par la liste d'autorisation.
/// Fail-closed : si l'allowlist est active, seul un nom explicitement listé passe.
/// Un champ nouveau ou inconnu est exclu par défaut.
pub fn is_allowed(allowlist: Option<&[String]>, field_name: &str) -> bool {
    match allowlist {
        None => true, // pas de rédaction active
        Some(list) => list.iter().any(|a| a == field_name),
    }
}

/// Parse une liste "a,b,c" en noms triés/dédupliqués. Vide = rien n'est autorisé.
pub fn parse_allowlist(spec: &str) -> Vec<String> {
    let mut v: Vec<String> = spec
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();
    v.sort();
    v.dedup();
    v
}

use crate::model::{Candidate, Field, Provenance};
use crate::report::{field_names as F, Report};

/// Rapport dont les champs ont été filtrés par `scrub_report` (ou marqué non-redacté).
/// Frontière de type : les rendus publics n'acceptent que ce type, ce qui empêche
/// d'exposer des données sensibles en contournant le scrub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedactedReport {
    report: Report,
    /// None = pas de rédaction (vue complète). Some = allowlist appliquée (rapport déjà scrubé).
    allowlist: Option<Vec<String>>,
}

impl RedactedReport {
    /// Enveloppe un rapport sans rédaction (vue complète). Aucune donnée masquée.
    pub fn unredacted(report: Report) -> Self {
        Self {
            report,
            allowlist: None,
        }
    }

    /// Construit un rapport scrubé (fail-closed) à partir d'une allowlist.
    pub fn scrub(report: &Report, allowlist: &[String]) -> Self {
        scrub_report(report, allowlist)
    }

    pub fn report(&self) -> &Report {
        &self.report
    }

    pub fn allowlist(&self) -> Option<&[String]> {
        self.allowlist.as_deref()
    }

    /// Copie avec render_time_us=None (placeholder pour mesure cohérente).
    /// Préserve le statut de rédaction.
    pub fn with_render_time_unknown(&self) -> Self {
        let mut report = self.report.clone();
        report.sobriety.render_time_us = None;
        Self {
            report,
            allowlist: self.allowlist.clone(),
        }
    }
}

pub fn scrub_report(report: &Report, allowlist: &[String]) -> RedactedReport {
    let mut r = report.clone();
    let a = Some(allowlist);
    let red = Provenance::new("redacted", "masqué par --redact allowlist");
    let red_prov = Provenance::new(
        "redacted",
        "provenance masquée par --redact (évite fuite de chemins/valeurs)",
    );

    fn scrub_field<T: Clone>(
        f: &mut Field<T>,
        allowed: bool,
        red: &Provenance,
        red_prov: &Provenance,
    ) {
        if !allowed {
            *f = Field::unknown(red.clone());
        } else {
            // garder valeur/niveau, mais masquer provenance (peut contenir chemins/valeurs d'autres champs)
            f.provenance = red_prov.clone();
        }
    }

    scrub_field(
        &mut r.system.os_name,
        is_allowed(a, F::SYSTEM_OS_NAME),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.system.os_version,
        is_allowed(a, F::SYSTEM_OS_VERSION),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.system.os_id,
        is_allowed(a, F::SYSTEM_OS_ID),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.kernel.name,
        is_allowed(a, F::KERNEL_NAME),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.kernel.release,
        is_allowed(a, F::KERNEL_RELEASE),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.kernel.version,
        is_allowed(a, F::KERNEL_VERSION),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.kernel.architecture,
        is_allowed(a, F::KERNEL_ARCHITECTURE),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.cpu.model,
        is_allowed(a, F::CPU_MODEL),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.cpu.affinity_allowed_count,
        is_allowed(a, F::CPU_AFFINITY_ALLOWED_COUNT),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.cpu.affinity,
        is_allowed(a, F::CPU_AFFINITY),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.memory.total_kib,
        is_allowed(a, F::MEMORY_TOTAL_KIB),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.memory.available_kib,
        is_allowed(a, F::MEMORY_AVAILABLE_KIB),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.memory.scope_limit_kib,
        is_allowed(a, F::MEMORY_SCOPE_LIMIT_KIB),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.memory.scope_limit_source,
        is_allowed(a, F::MEMORY_SCOPE_LIMIT_SOURCE),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.memory.soft_limit_kib,
        is_allowed(a, F::MEMORY_SOFT_LIMIT_KIB),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.memory.soft_limit_source,
        is_allowed(a, F::MEMORY_SOFT_LIMIT_SOURCE),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.disk.scope_path,
        is_allowed(a, F::DISK_SCOPE_PATH),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.disk.total_bytes,
        is_allowed(a, F::DISK_TOTAL_BYTES),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.disk.free_bytes,
        is_allowed(a, F::DISK_FREE_BYTES),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.disk.source,
        is_allowed(a, F::DISK_SOURCE),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.uptime.seconds,
        is_allowed(a, F::UPTIME_SECONDS),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.context.user,
        is_allowed(a, F::CONTEXT_USER),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.context.hostname,
        is_allowed(a, F::CONTEXT_HOSTNAME),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.context.shell,
        is_allowed(a, F::CONTEXT_SHELL),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.context.terminal_type,
        is_allowed(a, F::CONTEXT_TERMINAL_TYPE),
        &red,
        &red_prov,
    );
    scrub_field(
        &mut r.context.tty_path,
        is_allowed(a, F::CONTEXT_TTY_PATH),
        &red,
        &red_prov,
    );

    // Conflicts: only for allowed fields; scrub all candidate details.
    if !is_allowed(a, F::CONFLICTS) {
        r.conflicts.clear();
    } else {
        r.conflicts = r
            .conflicts
            .into_iter()
            .filter(|c| is_allowed(a, &c.field))
            .map(|mut c| {
                c.candidates = c
                    .candidates
                    .into_iter()
                    .map(|cand| Candidate {
                        value: "[redacted]".into(),
                        level: cand.level,
                        source: "[redacted]".into(),
                        method: "[redacted]".into(),
                        freshness: cand.freshness,
                        limits: vec!["valeur masquée par --redact".into()],
                    })
                    .collect();
                c.note = "conflit masqué par --redact (détails retirés)".into();
                c
            })
            .collect();
    }

    // Détections : contiennent des valeurs d'environnement.
    if !is_allowed(a, F::DETECTIONS) {
        r.detections.clear();
    } else {
        for d in &mut r.detections {
            d.indices = vec!["[redacted]".into()];
            d.false_positives.clear();
        }
    }

    // Graph: if not allowed clear; if allowed scrub labels/details/provenance to avoid leaks.
    if !is_allowed(a, F::GRAPH) {
        r.graph.nodes.clear();
        r.graph.edges.clear();
    } else {
        for n in &mut r.graph.nodes {
            n.label = n.kind.as_str().to_string();
            n.details.clear();
        }
        for e in &mut r.graph.edges {
            e.provenance = red_prov.clone();
        }
    }

    if !is_allowed(a, F::VISIBILITY_BOUNDARY) {
        r.visibility_boundary.label = "[redacted]".into();
        r.visibility_boundary.reason = "[redacted]".into();
    }

    if !is_allowed(a, F::SOBRIETY) {
        r.sobriety.collect_time_us = 0;
        r.sobriety.render_time_us = None;
        r.sobriety.subprocess_count = 0;
        r.sobriety.rss_kib = None;
        r.sobriety.rss_hwm_kib = None;
        r.sobriety.binary_bytes = None;
        r.sobriety.notes.clear();
    }

    if !is_allowed(a, F::ENVELOPE) {
        r.envelope.megafetch_version = "[redacted]".into();
        r.envelope.schema_version = 0;
        r.envelope.probes.clear();
        r.envelope.measurement_conditions.clear();
        r.envelope.limitations.clear();
    } else {
        r.envelope.limitations =
            vec!["détails masqués par --redact (peuvent contenir des valeurs de champs)".into()];
        r.envelope.measurement_conditions = vec!["collecte locale".into()];
        r.envelope.probes = vec![]; // noms de sondes ok, mais sobre; garder vide évite fuite indirecte
    }

    r.envelope.redaction = crate::model::RedactionState::allowlist(allowlist.to_vec());
    RedactedReport {
        report: r,
        allowlist: Some(allowlist.to_vec()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::Graph;
    use crate::model::{Envelope, RedactionState, Sobriety, VisibilityBoundary};
    use crate::model::{Field, FieldState, Level, Provenance};
    use crate::report::{
        field_names as F, ContextInfo, CpuInfo, DiskInfo, KernelInfo, MemoryInfo, Report,
        SystemInfo, UptimeInfo,
    };

    fn base_report() -> Report {
        let p = || Provenance::new("/proc/x", "lu");
        let fs = |v: &str| Field::known(v.to_string(), Level::Lu, p());
        let fu = |v: u64| Field::known(v, Level::Lu, p());
        let fu32 = |v: u32| Field::known(v, Level::Lu, p());
        Report {
            envelope: Envelope {
                megafetch_version: "0.1.0".into(),
                schema_version: 1,
                probes: vec![],
                measurement_conditions: vec!["c".into()],
                limitations: vec!["l".into()],
                redaction: RedactionState::inactive(),
            },
            system: SystemInfo {
                os_name: fs("N"),
                os_version: fs("V"),
                os_id: fs("id"),
            },
            kernel: KernelInfo {
                name: fs("Linux"),
                release: fs("6.0"),
                version: fs("#1"),
                architecture: fs("x86_64"),
            },
            cpu: CpuInfo {
                model: fs("cpu"),
                affinity_allowed_count: fu32(4),
                affinity: fs("0-3"),
            },
            memory: MemoryInfo {
                total_kib: fu(100),
                available_kib: fu(50),
                scope_limit_kib: fu(80),
                scope_limit_source: fs("cgroup"),
                soft_limit_kib: fu(70),
                soft_limit_source: fs("cgroup_soft"),
            },
            disk: DiskInfo {
                scope_path: fs("/"),
                total_bytes: fu(1000),
                free_bytes: fu(500),
                source: fs("statvfs"),
            },
            uptime: UptimeInfo { seconds: fu(10) },
            context: ContextInfo {
                user: fs("alice"),
                hostname: fs("h"),
                shell: fs("/bin/sh"),
                terminal_type: fs("xterm"),
                tty_path: fs("/dev/pts/0"),
            },
            graph: Graph {
                nodes: vec![],
                edges: vec![],
            },
            detections: vec![],
            conflicts: vec![],
            visibility_boundary: VisibilityBoundary {
                label: "host".into(),
                reason: "r".into(),
            },
            sobriety: Sobriety {
                collect_time_us: 1,
                render_time_us: Some(2),
                subprocess_count: 0,
                rss_kib: Some(1),
                rss_hwm_kib: Some(2),
                binary_bytes: Some(3),
                notes: vec!["n".into()],
            },
        }
    }

    #[test]
    fn scrub_is_exhaustive_for_soft_limits() {
        let r = base_report();
        let allow = vec![F::ENVELOPE.to_string()]; // do not allow soft limits
        let rr = scrub_report(&r, &allow);
        let out = rr.report();
        assert_eq!(out.memory.soft_limit_kib.state, FieldState::Unknown);
        assert_eq!(out.memory.soft_limit_kib.value, None);
        assert_eq!(out.memory.soft_limit_source.state, FieldState::Unknown);
        assert_eq!(out.memory.soft_limit_source.value, None);
        // control: allowed envelope kept
        assert_eq!(out.envelope.megafetch_version, "0.1.0");
    }

    #[test]
    fn scrub_exposes_allowlist_boundary() {
        let r = base_report();
        let rr = scrub_report(&r, &[F::KERNEL_RELEASE.to_string()]);
        assert_eq!(
            rr.allowlist(),
            Some([F::KERNEL_RELEASE.to_string()].as_slice())
        );
        let full = RedactedReport::unredacted(base_report());
        assert!(full.allowlist().is_none());
    }

    #[test]
    fn scrub_empty_allowlist_masks_all_sensitive_fields_including_nested() {
        let mut r = base_report();
        // add nested sensitive structures
        r.graph = Graph {
            nodes: vec![crate::graph::Node {
                id: "n1".into(),
                kind: crate::graph::NodeKind::Host,
                label: "SECRET_OS".into(),
                level: Level::Lu,
                details: vec![("k".into(), "SECRET_DETAIL".into())],
            }],
            edges: vec![crate::graph::Edge {
                from: "n1".into(),
                to: "n2".into(),
                kind: crate::graph::EdgeKind::RunsOn,
                level: Level::Lu,
                provenance: Provenance::new("/secret/path", "read_secret"),
            }],
        };
        r.detections = vec![crate::probe::strat::Detection {
            name: "proot".into(),
            level: Level::Declare,
            indices: vec!["SECRET_INDEX".into()],
            false_positives: vec!["SECRET_FP".into()],
        }];
        r.conflicts = vec![crate::model::Conflict {
            field: "context.hostname".into(),
            candidates: vec![crate::model::Candidate {
                value: "SECRET_HOST".into(),
                level: Level::Lu,
                source: "/secret/source".into(),
                method: "read_secret".into(),
                freshness: "now".into(),
                limits: vec!["SECRET_LIMIT".into()],
            }],
            note: "SECRET_NOTE".into(),
        }];

        let rr = scrub_report(&r, &[]); // fail-closed: nothing allowed
        let out = rr.report();

        // top-level sensitive values masked
        assert_eq!(out.system.os_name.value, None);
        assert_eq!(out.system.os_version.value, None);
        assert_eq!(out.system.os_id.value, None);
        assert_eq!(out.kernel.name.value, None);
        assert_eq!(out.kernel.release.value, None);
        assert_eq!(out.kernel.version.value, None);
        assert_eq!(out.kernel.architecture.value, None);
        assert_eq!(out.cpu.model.value, None);
        assert_eq!(out.cpu.affinity_allowed_count.value, None);
        assert_eq!(out.cpu.affinity.value, None);
        assert_eq!(out.memory.total_kib.value, None);
        assert_eq!(out.memory.available_kib.value, None);
        assert_eq!(out.memory.scope_limit_kib.value, None);
        assert_eq!(out.memory.scope_limit_source.value, None);
        assert_eq!(out.memory.soft_limit_kib.value, None);
        assert_eq!(out.memory.soft_limit_source.value, None);
        assert_eq!(out.disk.scope_path.value, None);
        assert_eq!(out.disk.total_bytes.value, None);
        assert_eq!(out.disk.free_bytes.value, None);
        assert_eq!(out.disk.source.value, None);
        assert_eq!(out.uptime.seconds.value, None);
        assert_eq!(out.context.user.value, None);
        assert_eq!(out.context.hostname.value, None);
        assert_eq!(out.context.shell.value, None);
        assert_eq!(out.context.terminal_type.value, None);
        assert_eq!(out.context.tty_path.value, None);

        // nested structures cleared/masked
        assert!(out.graph.nodes.is_empty());
        assert!(out.graph.edges.is_empty());
        assert!(out.detections.is_empty());
        assert!(out.conflicts.is_empty());
        assert_eq!(out.visibility_boundary.label, "[redacted]");
        assert_eq!(out.visibility_boundary.reason, "[redacted]");
        assert_eq!(out.sobriety.collect_time_us, 0);
        assert_eq!(out.sobriety.render_time_us, None);
        assert_eq!(out.sobriety.rss_kib, None);
        assert!(out.sobriety.notes.is_empty());
        // envelope masked
        assert_eq!(out.envelope.megafetch_version, "[redacted]");
        assert_eq!(out.envelope.schema_version, 0);
        assert!(out.envelope.probes.is_empty());

        // no secret strings left anywhere in debug representation
        let dbg = format!("{:?}", out);
        for secret in [
            "SECRET_OS",
            "SECRET_DETAIL",
            "SECRET_INDEX",
            "SECRET_FP",
            "SECRET_HOST",
            "SECRET_NOTE",
            "/secret/path",
            "read_secret",
            "SECRET_LIMIT",
            "alice",
            "/bin/sh",
            "xterm",
            "/dev/pts/0",
            "cgroup_soft",
        ] {
            assert!(!dbg.contains(secret), "secret leaked: {secret} in {dbg}");
        }
    }
}
