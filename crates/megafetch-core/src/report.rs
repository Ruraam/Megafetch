// SPDX-License-Identifier: GPL-3.0-only

use crate::graph::Graph;
use crate::model::{Conflict, Envelope, Field, Sobriety, VisibilityBoundary};

/// Rapport complet lot 1. Le rendu ne lit que ce modèle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub envelope: Envelope,
    pub system: SystemInfo,
    pub kernel: KernelInfo,
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub disk: DiskInfo,
    pub uptime: UptimeInfo,
    pub context: ContextInfo,
    pub graph: Graph,
    /// Toutes les détections de couches retenues (aucune élection exclusive).
    pub detections: Vec<crate::probe::strat::Detection>,
    pub conflicts: Vec<Conflict>,
    pub visibility_boundary: VisibilityBoundary,
    pub sobriety: Sobriety,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemInfo {
    pub os_name: Field<String>, // distribution / system name
    pub os_version: Field<String>,
    pub os_id: Field<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelInfo {
    pub name: Field<String>,         // uname -s / ostype
    pub release: Field<String>,      // uname -r
    pub version: Field<String>,      // uname -v
    pub architecture: Field<String>, // uname -m / elf
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpuInfo {
    pub model: Field<String>,
    pub affinity_allowed_count: Field<u32>,
    pub affinity: Field<String>, // cpus allowed list
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryInfo {
    pub total_kib: Field<u64>,
    pub available_kib: Field<u64>,
    pub scope_limit_kib: Field<u64>, // cgroup/perimeter hard limit if present
    pub scope_limit_source: Field<String>,
    /// Limite souple memory.high, séparée de la limite dure.
    pub soft_limit_kib: Field<u64>,
    pub soft_limit_source: Field<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskInfo {
    pub scope_path: Field<String>,
    pub total_bytes: Field<u64>,
    pub free_bytes: Field<u64>,
    pub source: Field<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UptimeInfo {
    pub seconds: Field<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextInfo {
    pub user: Field<String>,
    pub hostname: Field<String>,
    pub shell: Field<String>,
    /// Type de terminal déclaré (TERM/TERM_PROGRAM), DÉCLARÉ.
    pub terminal_type: Field<String>,
    /// Chemin du tty réel (fd 0/1/2), LU. Séparé du type déclaré.
    pub tty_path: Field<String>,
}

/// Noms de champs stables pour --redact (allowlist). Tout nom absent = exclu.
pub mod field_names {
    pub const SYSTEM_OS_NAME: &str = "system.os_name";
    pub const SYSTEM_OS_VERSION: &str = "system.os_version";
    pub const SYSTEM_OS_ID: &str = "system.os_id";
    pub const KERNEL_NAME: &str = "kernel.name";
    pub const KERNEL_RELEASE: &str = "kernel.release";
    pub const KERNEL_VERSION: &str = "kernel.version";
    pub const KERNEL_ARCHITECTURE: &str = "kernel.architecture";
    pub const CPU_MODEL: &str = "cpu.model";
    pub const CPU_AFFINITY_ALLOWED_COUNT: &str = "cpu.affinity_allowed_count";
    pub const CPU_AFFINITY: &str = "cpu.affinity";
    pub const MEMORY_TOTAL_KIB: &str = "memory.total_kib";
    pub const MEMORY_AVAILABLE_KIB: &str = "memory.available_kib";
    pub const MEMORY_SCOPE_LIMIT_KIB: &str = "memory.scope_limit_kib";
    pub const MEMORY_SCOPE_LIMIT_SOURCE: &str = "memory.scope_limit_source";
    pub const MEMORY_SOFT_LIMIT_KIB: &str = "memory.soft_limit_kib";
    pub const MEMORY_SOFT_LIMIT_SOURCE: &str = "memory.soft_limit_source";
    pub const DISK_SCOPE_PATH: &str = "disk.scope_path";
    pub const DISK_TOTAL_BYTES: &str = "disk.total_bytes";
    pub const DISK_FREE_BYTES: &str = "disk.free_bytes";
    pub const DISK_SOURCE: &str = "disk.source";
    pub const UPTIME_SECONDS: &str = "uptime.seconds";
    pub const CONTEXT_USER: &str = "context.user";
    pub const CONTEXT_HOSTNAME: &str = "context.hostname";
    pub const CONTEXT_SHELL: &str = "context.shell";
    pub const CONTEXT_TERMINAL_TYPE: &str = "context.terminal_type";
    pub const CONTEXT_TTY_PATH: &str = "context.tty_path";
    pub const GRAPH: &str = "graph";
    pub const DETECTIONS: &str = "detections";
    pub const CONFLICTS: &str = "conflicts";
    pub const VISIBILITY_BOUNDARY: &str = "visibility_boundary";
    pub const SOBRIETY: &str = "sobriety";
    pub const ENVELOPE: &str = "envelope";

    pub fn all() -> Vec<&'static str> {
        vec![
            SYSTEM_OS_NAME,
            SYSTEM_OS_VERSION,
            SYSTEM_OS_ID,
            KERNEL_NAME,
            KERNEL_RELEASE,
            KERNEL_VERSION,
            KERNEL_ARCHITECTURE,
            CPU_MODEL,
            CPU_AFFINITY_ALLOWED_COUNT,
            CPU_AFFINITY,
            MEMORY_TOTAL_KIB,
            MEMORY_AVAILABLE_KIB,
            MEMORY_SCOPE_LIMIT_KIB,
            MEMORY_SCOPE_LIMIT_SOURCE,
            MEMORY_SOFT_LIMIT_KIB,
            MEMORY_SOFT_LIMIT_SOURCE,
            DISK_SCOPE_PATH,
            DISK_TOTAL_BYTES,
            DISK_FREE_BYTES,
            DISK_SOURCE,
            UPTIME_SECONDS,
            CONTEXT_USER,
            CONTEXT_HOSTNAME,
            CONTEXT_SHELL,
            CONTEXT_TERMINAL_TYPE,
            CONTEXT_TTY_PATH,
            GRAPH,
            DETECTIONS,
            CONFLICTS,
            VISIBILITY_BOUNDARY,
            SOBRIETY,
            ENVELOPE,
        ]
    }
}
