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

pub fn scrub_report(report: &Report, allowlist: &[String]) -> Report {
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

    // Détections : contiennent des valeurs d'environnement ; liées au graphe.
    if !is_allowed(a, F::GRAPH) {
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

    r
}
