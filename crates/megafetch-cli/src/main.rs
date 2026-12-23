// SPDX-License-Identifier: GPL-3.0-only

use megafetch_core::collect;
use megafetch_core::model::RedactionState;
use megafetch_core::probe::Context;
use std::process::ExitCode;

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = match megafetch_cli::args::parse(argv) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("megafetch: {e}");
            eprintln!("{}", megafetch_cli::args::usage());
            return ExitCode::from(2);
        }
    };
    if args.help {
        print!("{}", megafetch_cli::args::usage());
        return ExitCode::SUCCESS;
    }
    if args.version {
        println!(
            "megafetch {} (schéma {})",
            megafetch_core::VERSION,
            megafetch_core::SCHEMA_VERSION
        );
        return ExitCode::SUCCESS;
    }

    let ctx = Context::system();
    let mut report = collect::collect(&ctx);

    if let Some(ref list) = args.redact {
        report.envelope.redaction = RedactionState::allowlist(list.clone());
    }

    let allowlist = args.redact.as_deref();
    let output = match args.mode {
        megafetch_cli::args::Mode::Terminal => {
            megafetch_cli::render::terminal::render(&report, allowlist)
        }
        megafetch_cli::args::Mode::Json => megafetch_cli::render::json::render(&report, allowlist),
        megafetch_cli::args::Mode::Ai { budget } => {
            megafetch_cli::render::ai::render(&report, allowlist, budget)
        }
    };
    print!("{output}");
    ExitCode::SUCCESS
}
