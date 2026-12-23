// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Rom
// MegaFetch — explorateur stratigraphique de systèmes.
// Lot 1 : cœur stratigraphique. Aucune API publique promise.

pub mod collect;
pub mod graph;
pub mod model;
pub mod probe;
pub mod redact;
pub mod report;

pub const NAME: &str = "MegaFetch";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const SCHEMA_VERSION: u32 = 1;
