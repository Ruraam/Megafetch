// SPDX-License-Identifier: GPL-3.0-only

use megafetch_core::graph::{Edge, Graph};
use megafetch_core::model::{
    Candidate, Conflict, Envelope, Field, Provenance, RedactionState, Sobriety, VisibilityBoundary,
};
use megafetch_core::redact::{is_allowed, RedactedReport};
use megafetch_core::report::field_names as F;

pub fn render(rr: &RedactedReport) -> String {
    let report = rr.report();
    let allowlist = rr.allowlist();
    let mut o = Json::new();
    o.obj_open();
    // envelope
    if is_allowed(allowlist, F::ENVELOPE) {
        o.key("envelope");
        emit_envelope(&mut o, &report.envelope);
        o.comma();
    }
    // system
    emit_system(&mut o, &report.system, allowlist);
    // kernel
    emit_kernel(&mut o, &report.kernel, allowlist);
    // cpu
    emit_cpu(&mut o, &report.cpu, allowlist);
    // memory
    emit_memory(&mut o, &report.memory, allowlist);
    // disk
    emit_disk(&mut o, &report.disk, allowlist);
    // uptime
    if is_allowed(allowlist, F::UPTIME_SECONDS) {
        o.key("uptime");
        o.obj_open();
        o.key("seconds");
        emit_u64_field(&mut o, &report.uptime.seconds);
        o.obj_close();
        o.comma();
    }
    // context
    emit_context(&mut o, &report.context, allowlist);
    // graph
    if is_allowed(allowlist, F::GRAPH) {
        o.key("graph");
        emit_graph(&mut o, &report.graph);
        o.comma();
    }
    // detections : toutes les couches retenues
    if is_allowed(allowlist, F::DETECTIONS) {
        o.key("detections");
        o.arr_open();
        for (i, d) in report.detections.iter().enumerate() {
            if i > 0 {
                o.comma();
            }
            o.obj_open();
            o.key("name");
            o.str(&d.name);
            o.comma();
            o.key("level");
            o.str(d.level.as_str());
            o.comma();
            o.key("indices");
            o.str_arr(&d.indices);
            o.comma();
            o.key("false_positives");
            o.str_arr(&d.false_positives);
            o.obj_close();
        }
        o.arr_close();
        o.comma();
    }
    // conflicts
    if is_allowed(allowlist, F::CONFLICTS) {
        o.key("conflicts");
        o.arr_open();
        for (i, c) in report.conflicts.iter().enumerate() {
            if i > 0 {
                o.comma();
            }
            emit_conflict(&mut o, c);
        }
        o.arr_close();
        o.comma();
    }
    // visibility_boundary
    if is_allowed(allowlist, F::VISIBILITY_BOUNDARY) {
        o.key("visibility_boundary");
        emit_boundary(&mut o, &report.visibility_boundary);
        o.comma();
    }
    // sobriety
    if is_allowed(allowlist, F::SOBRIETY) {
        o.key("sobriety");
        emit_sobriety(&mut o, &report.sobriety);
        o.comma();
    }

    o.trim_trailing_comma();
    o.obj_close();
    o.s.push('\n');
    o.s
}

struct Json {
    s: String,
}
impl Json {
    fn new() -> Self {
        Self {
            s: String::with_capacity(4096),
        }
    }
    fn str(&mut self, v: &str) {
        self.s.push('"');
        for ch in v.chars() {
            match ch {
                '"' => self.s.push_str("\\\""),
                '\\' => self.s.push_str("\\\\"),
                '\n' => self.s.push_str("\\n"),
                '\r' => self.s.push_str("\\r"),
                '\t' => self.s.push_str("\\t"),
                c if c.is_control() => {
                    self.s.push_str(&format!("\\u{:04x}", c as u32));
                }
                c => self.s.push(c),
            }
        }
        self.s.push('"');
    }
    fn key(&mut self, k: &str) {
        self.str(k);
        self.s.push(':');
    }
    fn obj_open(&mut self) {
        self.s.push('{');
    }
    fn obj_close(&mut self) {
        self.trim_trailing_comma();
        self.s.push('}');
    }
    fn arr_open(&mut self) {
        self.s.push('[');
    }
    fn arr_close(&mut self) {
        self.trim_trailing_comma();
        self.s.push(']');
    }
    fn comma(&mut self) {
        self.s.push(',');
    }
    fn trim_trailing_comma(&mut self) {
        if self.s.ends_with(',') {
            self.s.pop();
        }
    }
    fn bool(&mut self, v: bool) {
        self.s.push_str(if v { "true" } else { "false" });
    }
    fn u64(&mut self, v: u64) {
        self.s.push_str(&v.to_string());
    }
    fn null(&mut self) {
        self.s.push_str("null");
    }
    fn str_arr(&mut self, items: &[String]) {
        self.arr_open();
        for (i, it) in items.iter().enumerate() {
            if i > 0 {
                self.comma();
            }
            self.str(it);
        }
        self.arr_close();
    }
}

fn emit_provenance(o: &mut Json, p: &Provenance) {
    o.obj_open();
    o.key("source");
    o.str(&p.source);
    o.comma();
    o.key("method");
    o.str(&p.method);
    o.comma();
    o.key("freshness");
    o.str(&p.freshness);
    o.comma();
    o.key("limits");
    o.str_arr(&p.limits);
    o.obj_close();
}

fn emit_string_field(o: &mut Json, f: &Field<String>) {
    o.obj_open();
    o.key("value");
    match &f.value {
        Some(v) => o.str(v),
        None => o.null(),
    }
    o.comma();
    o.key("level");
    o.str(f.level.as_str());
    o.comma();
    o.key("state");
    o.str(f.state.as_str());
    o.comma();
    o.key("provenance");
    emit_provenance(o, &f.provenance);
    o.obj_close();
}
fn emit_u64_field(o: &mut Json, f: &Field<u64>) {
    o.obj_open();
    o.key("value");
    match f.value {
        Some(v) => o.u64(v),
        None => o.null(),
    }
    o.comma();
    o.key("level");
    o.str(f.level.as_str());
    o.comma();
    o.key("state");
    o.str(f.state.as_str());
    o.comma();
    o.key("provenance");
    emit_provenance(o, &f.provenance);
    o.obj_close();
}
fn emit_u32_field(o: &mut Json, f: &Field<u32>) {
    o.obj_open();
    o.key("value");
    match f.value {
        Some(v) => o.u64(v as u64),
        None => o.null(),
    }
    o.comma();
    o.key("level");
    o.str(f.level.as_str());
    o.comma();
    o.key("state");
    o.str(f.state.as_str());
    o.comma();
    o.key("provenance");
    emit_provenance(o, &f.provenance);
    o.obj_close();
}

fn emit_envelope(o: &mut Json, e: &Envelope) {
    o.obj_open();
    o.key("megafetch_version");
    o.str(&e.megafetch_version);
    o.comma();
    o.key("schema_version");
    o.u64(e.schema_version as u64);
    o.comma();
    o.key("probes");
    o.arr_open();
    for (i, p) in e.probes.iter().enumerate() {
        if i > 0 {
            o.comma();
        }
        o.obj_open();
        o.key("name");
        o.str(&p.name);
        o.comma();
        o.key("version");
        o.str(&p.version);
        o.comma();
        o.key("state");
        o.str(p.state.as_str());
        o.comma();
        o.key("detail");
        o.str(&p.detail);
        o.obj_close();
    }
    o.arr_close();
    o.comma();
    o.key("measurement_conditions");
    o.str_arr(&e.measurement_conditions);
    o.comma();
    o.key("limitations");
    o.str_arr(&e.limitations);
    o.comma();
    o.key("redaction");
    emit_redaction(o, &e.redaction);
    o.obj_close();
}

fn emit_redaction(o: &mut Json, r: &RedactionState) {
    o.obj_open();
    o.key("active");
    o.bool(r.active);
    o.comma();
    o.key("mode");
    o.str(&r.mode);
    o.comma();
    o.key("allowed_fields");
    o.str_arr(&r.allowed_fields);
    o.obj_close();
}

fn emit_system(o: &mut Json, s: &megafetch_core::report::SystemInfo, allow: Option<&[String]>) {
    let any = [F::SYSTEM_OS_NAME, F::SYSTEM_OS_VERSION, F::SYSTEM_OS_ID]
        .iter()
        .any(|k| is_allowed(allow, k));
    if !any {
        return;
    }
    o.key("system");
    o.obj_open();
    if is_allowed(allow, F::SYSTEM_OS_NAME) {
        o.key("os_name");
        emit_string_field(o, &s.os_name);
        o.comma();
    }
    if is_allowed(allow, F::SYSTEM_OS_VERSION) {
        o.key("os_version");
        emit_string_field(o, &s.os_version);
        o.comma();
    }
    if is_allowed(allow, F::SYSTEM_OS_ID) {
        o.key("os_id");
        emit_string_field(o, &s.os_id);
        o.comma();
    }
    o.obj_close();
    o.comma();
}
fn emit_kernel(o: &mut Json, s: &megafetch_core::report::KernelInfo, allow: Option<&[String]>) {
    let any = [
        F::KERNEL_NAME,
        F::KERNEL_RELEASE,
        F::KERNEL_VERSION,
        F::KERNEL_ARCHITECTURE,
    ]
    .iter()
    .any(|k| is_allowed(allow, k));
    if !any {
        return;
    }
    o.key("kernel");
    o.obj_open();
    if is_allowed(allow, F::KERNEL_NAME) {
        o.key("name");
        emit_string_field(o, &s.name);
        o.comma();
    }
    if is_allowed(allow, F::KERNEL_RELEASE) {
        o.key("release");
        emit_string_field(o, &s.release);
        o.comma();
    }
    if is_allowed(allow, F::KERNEL_VERSION) {
        o.key("version");
        emit_string_field(o, &s.version);
        o.comma();
    }
    if is_allowed(allow, F::KERNEL_ARCHITECTURE) {
        o.key("architecture");
        emit_string_field(o, &s.architecture);
        o.comma();
    }
    o.obj_close();
    o.comma();
}
fn emit_cpu(o: &mut Json, s: &megafetch_core::report::CpuInfo, allow: Option<&[String]>) {
    let any = [F::CPU_MODEL, F::CPU_AFFINITY_ALLOWED_COUNT, F::CPU_AFFINITY]
        .iter()
        .any(|k| is_allowed(allow, k));
    if !any {
        return;
    }
    o.key("cpu");
    o.obj_open();
    if is_allowed(allow, F::CPU_MODEL) {
        o.key("model");
        emit_string_field(o, &s.model);
        o.comma();
    }
    if is_allowed(allow, F::CPU_AFFINITY_ALLOWED_COUNT) {
        o.key("affinity_allowed_count");
        emit_u32_field(o, &s.affinity_allowed_count);
        o.comma();
    }
    if is_allowed(allow, F::CPU_AFFINITY) {
        o.key("affinity");
        emit_string_field(o, &s.affinity);
        o.comma();
    }
    o.obj_close();
    o.comma();
}
fn emit_memory(o: &mut Json, s: &megafetch_core::report::MemoryInfo, allow: Option<&[String]>) {
    let any = [
        F::MEMORY_TOTAL_KIB,
        F::MEMORY_AVAILABLE_KIB,
        F::MEMORY_SCOPE_LIMIT_KIB,
        F::MEMORY_SCOPE_LIMIT_SOURCE,
        F::MEMORY_SOFT_LIMIT_KIB,
        F::MEMORY_SOFT_LIMIT_SOURCE,
    ]
    .iter()
    .any(|k| is_allowed(allow, k));
    if !any {
        return;
    }
    o.key("memory");
    o.obj_open();
    if is_allowed(allow, F::MEMORY_TOTAL_KIB) {
        o.key("total_kib");
        emit_u64_field(o, &s.total_kib);
        o.comma();
    }
    if is_allowed(allow, F::MEMORY_AVAILABLE_KIB) {
        o.key("available_kib");
        emit_u64_field(o, &s.available_kib);
        o.comma();
    }
    if is_allowed(allow, F::MEMORY_SCOPE_LIMIT_KIB) {
        o.key("scope_limit_kib");
        emit_u64_field(o, &s.scope_limit_kib);
        o.comma();
    }
    if is_allowed(allow, F::MEMORY_SCOPE_LIMIT_SOURCE) {
        o.key("scope_limit_source");
        emit_string_field(o, &s.scope_limit_source);
        o.comma();
    }
    if is_allowed(allow, F::MEMORY_SOFT_LIMIT_KIB) {
        o.key("soft_limit_kib");
        emit_u64_field(o, &s.soft_limit_kib);
        o.comma();
    }
    if is_allowed(allow, F::MEMORY_SOFT_LIMIT_SOURCE) {
        o.key("soft_limit_source");
        emit_string_field(o, &s.soft_limit_source);
        o.comma();
    }
    o.obj_close();
    o.comma();
}
fn emit_disk(o: &mut Json, s: &megafetch_core::report::DiskInfo, allow: Option<&[String]>) {
    let any = [
        F::DISK_SCOPE_PATH,
        F::DISK_TOTAL_BYTES,
        F::DISK_FREE_BYTES,
        F::DISK_SOURCE,
    ]
    .iter()
    .any(|k| is_allowed(allow, k));
    if !any {
        return;
    }
    o.key("disk");
    o.obj_open();
    if is_allowed(allow, F::DISK_SCOPE_PATH) {
        o.key("scope_path");
        emit_string_field(o, &s.scope_path);
        o.comma();
    }
    if is_allowed(allow, F::DISK_TOTAL_BYTES) {
        o.key("total_bytes");
        emit_u64_field(o, &s.total_bytes);
        o.comma();
    }
    if is_allowed(allow, F::DISK_FREE_BYTES) {
        o.key("free_bytes");
        emit_u64_field(o, &s.free_bytes);
        o.comma();
    }
    if is_allowed(allow, F::DISK_SOURCE) {
        o.key("source");
        emit_string_field(o, &s.source);
        o.comma();
    }
    o.obj_close();
    o.comma();
}
fn emit_context(o: &mut Json, s: &megafetch_core::report::ContextInfo, allow: Option<&[String]>) {
    let any = [
        F::CONTEXT_USER,
        F::CONTEXT_HOSTNAME,
        F::CONTEXT_SHELL,
        F::CONTEXT_TERMINAL_TYPE,
        F::CONTEXT_TTY_PATH,
    ]
    .iter()
    .any(|k| is_allowed(allow, k));
    if !any {
        return;
    }
    o.key("context");
    o.obj_open();
    if is_allowed(allow, F::CONTEXT_USER) {
        o.key("user");
        emit_string_field(o, &s.user);
        o.comma();
    }
    if is_allowed(allow, F::CONTEXT_HOSTNAME) {
        o.key("hostname");
        emit_string_field(o, &s.hostname);
        o.comma();
    }
    if is_allowed(allow, F::CONTEXT_SHELL) {
        o.key("shell");
        emit_string_field(o, &s.shell);
        o.comma();
    }
    if is_allowed(allow, F::CONTEXT_TERMINAL_TYPE) {
        o.key("terminal_type");
        emit_string_field(o, &s.terminal_type);
        o.comma();
    }
    if is_allowed(allow, F::CONTEXT_TTY_PATH) {
        o.key("tty_path");
        emit_string_field(o, &s.tty_path);
        o.comma();
    }
    o.obj_close();
    o.comma();
}

fn emit_graph(o: &mut Json, g: &Graph) {
    o.obj_open();
    o.key("nodes");
    o.arr_open();
    for (i, n) in g.nodes.iter().enumerate() {
        if i > 0 {
            o.comma();
        }
        o.obj_open();
        o.key("id");
        o.str(&n.id);
        o.comma();
        o.key("kind");
        o.str(n.kind.as_str());
        o.comma();
        o.key("label");
        o.str(&n.label);
        o.comma();
        o.key("level");
        o.str(n.level.as_str());
        o.comma();
        o.key("details");
        o.arr_open();
        for (j, (k, v)) in n.details.iter().enumerate() {
            if j > 0 {
                o.comma();
            }
            o.obj_open();
            o.key("key");
            o.str(k);
            o.comma();
            o.key("value");
            o.str(v);
            o.obj_close();
        }
        o.arr_close();
        o.obj_close();
    }
    o.arr_close();
    o.comma();
    o.key("edges");
    o.arr_open();
    for (i, e) in g.edges.iter().enumerate() {
        if i > 0 {
            o.comma();
        }
        emit_edge(o, e);
    }
    o.arr_close();
    o.obj_close();
}

fn emit_edge(o: &mut Json, e: &Edge) {
    o.obj_open();
    o.key("from");
    o.str(&e.from);
    o.comma();
    o.key("to");
    o.str(&e.to);
    o.comma();
    o.key("kind");
    o.str(e.kind.as_str());
    o.comma();
    o.key("level");
    o.str(e.level.as_str());
    o.comma();
    o.key("provenance");
    emit_provenance(o, &e.provenance);
    o.obj_close();
}

fn emit_conflict(o: &mut Json, c: &Conflict) {
    o.obj_open();
    o.key("field");
    o.str(&c.field);
    o.comma();
    o.key("candidates");
    o.arr_open();
    for (i, cand) in c.candidates.iter().enumerate() {
        if i > 0 {
            o.comma();
        }
        emit_candidate(o, cand);
    }
    o.arr_close();
    o.comma();
    o.key("note");
    o.str(&c.note);
    o.obj_close();
}
fn emit_candidate(o: &mut Json, c: &Candidate) {
    o.obj_open();
    o.key("value");
    o.str(&c.value);
    o.comma();
    o.key("level");
    o.str(c.level.as_str());
    o.comma();
    o.key("source");
    o.str(&c.source);
    o.comma();
    o.key("method");
    o.str(&c.method);
    o.comma();
    o.key("freshness");
    o.str(&c.freshness);
    o.comma();
    o.key("limits");
    o.str_arr(&c.limits);
    o.obj_close();
}

fn emit_boundary(o: &mut Json, b: &VisibilityBoundary) {
    o.obj_open();
    o.key("label");
    o.str(&b.label);
    o.comma();
    o.key("reason");
    o.str(&b.reason);
    o.obj_close();
}

fn emit_sobriety(o: &mut Json, s: &Sobriety) {
    o.obj_open();
    o.key("collect_time_us");
    o.u64(s.collect_time_us);
    o.comma();
    o.key("render_time_us");
    match s.render_time_us {
        Some(v) => o.u64(v),
        None => o.null(),
    }
    o.comma();
    o.key("subprocess_count");
    o.u64(s.subprocess_count as u64);
    o.comma();
    o.key("rss_kib");
    match s.rss_kib {
        Some(v) => o.u64(v),
        None => o.null(),
    }
    o.comma();
    o.key("rss_hwm_kib");
    match s.rss_hwm_kib {
        Some(v) => o.u64(v),
        None => o.null(),
    }
    o.comma();
    o.key("binary_bytes");
    match s.binary_bytes {
        Some(v) => o.u64(v),
        None => o.null(),
    }
    o.comma();
    o.key("notes");
    o.str_arr(&s.notes);
    o.obj_close();
}
