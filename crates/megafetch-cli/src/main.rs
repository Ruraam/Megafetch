// SPDX-License-Identifier: GPL-3.0-only

use megafetch_core::collect;
use megafetch_core::model::RedactionState;
use megafetch_core::probe::Context;
use std::io::{self, Write};
use std::process::ExitCode;

fn print_out(s: &str) {
    let mut out = io::stdout().lock();
    let _ = out.write_all(s.as_bytes());
    let _ = out.flush();
}

fn main() -> ExitCode {
    // args_os() évite le panic de std::env::args() sur argv non-UTF-8.
    // Conversion lossy explicite: octets invalides remplacés par U+FFFD.
    let argv: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|s| s.to_string_lossy().into_owned())
        .collect();
    let args = match megafetch_cli::args::parse(argv) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("megafetch: {e}");
            eprintln!("{}", megafetch_cli::args::usage());
            return ExitCode::from(2);
        }
    };
    if args.help {
        print_out(megafetch_cli::args::usage());
        return ExitCode::SUCCESS;
    }
    if args.version {
        print_out(&format!(
            "megafetch {} (schéma {})\n",
            megafetch_core::VERSION,
            megafetch_core::SCHEMA_VERSION
        ));
        return ExitCode::SUCCESS;
    }

    let ctx = Context::system();
    let mut report = collect::collect(&ctx);

    if let Some(ref list) = args.redact {
        let known = megafetch_core::report::field_names::all();
        for name in list {
            if !known.iter().any(|k| k == name) {
                eprintln!("megafetch: avertissement: champ --redact inconnu ignoré par l'allowlist: {name}");
            }
        }
        report = megafetch_core::redact::scrub_report(&report, list);
        report.envelope.redaction = RedactionState::allowlist(list.clone());
    }

    let allowlist = args.redact.as_deref();
    let render_start = std::time::Instant::now();
    let _output = match args.mode {
        megafetch_cli::args::Mode::Terminal => {
            megafetch_cli::render::terminal::render(&report, allowlist)
        }
        megafetch_cli::args::Mode::Json => megafetch_cli::render::json::render(&report, allowlist),
        megafetch_cli::args::Mode::Ai { budget } => {
            megafetch_cli::render::ai::render(&report, allowlist, budget)
        }
    };
    let render_us = render_start.elapsed().as_micros() as u64;
    // Deuxième passe pour inclure render_time_us dans la sortie (coût négligeable, mesure honnête du rendu).
    report.sobriety.render_time_us = Some(render_us);
    let output = match args.mode {
        megafetch_cli::args::Mode::Terminal => {
            megafetch_cli::render::terminal::render(&report, allowlist)
        }
        megafetch_cli::args::Mode::Json => megafetch_cli::render::json::render(&report, allowlist),
        megafetch_cli::args::Mode::Ai { budget } => {
            megafetch_cli::render::ai::render(&report, allowlist, budget)
        }
    };
    print_out(&output);
    ExitCode::SUCCESS
}
