// SPDX-License-Identifier: GPL-3.0-only

use megafetch_core::collect;
use megafetch_core::probe::Context;
use megafetch_core::redact::RedactedReport;
use std::io::{self, Write};
use std::process::ExitCode;

fn print_out(s: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(s.as_bytes())?;
    out.flush()
}

fn exit_for_io(err: &io::Error) -> ExitCode {
    if err.kind() == io::ErrorKind::BrokenPipe {
        ExitCode::from(141)
    } else {
        ExitCode::from(1)
    }
}

fn patch_render_time(output: &str, mode: &megafetch_cli::args::Mode, render_us: u64) -> String {
    let candidates: Vec<(String, String)> = match mode {
        megafetch_cli::args::Mode::Terminal => vec![
            (
                "  rendu: INCONNU (non mesuré)".to_string(),
                format!("  rendu: {render_us} us"),
            ),
            (
                "  render: UNKNOWN (not measured)".to_string(),
                format!("  render: {render_us} us"),
            ),
        ],
        megafetch_cli::args::Mode::Json => vec![(
            "\"render_time_us\":null".to_string(),
            format!("\"render_time_us\":{render_us}"),
        )],
        megafetch_cli::args::Mode::Ai { .. } => vec![(
            "sobriety.render_time_us=INCONNU".to_string(),
            format!("sobriety.render_time_us={render_us}"),
        )],
    };
    // Rendu unique émis. On mesure la durée de ce rendu, puis on substitue le
    // placeholder dans la chaîne déjà produite (substitution O(n), hors rendu).
    // En mode --ai, on ne substitue que si le budget reste respecté ; sinon on
    // conserve INCONNU (pas de valeur trompeuse, pas de dépassement de budget).
    for (from, to) in candidates {
        if let Some(pos) = output.find(&from) {
            if let megafetch_cli::args::Mode::Ai { budget } = mode {
                let new_len = output.len() - from.len() + to.len();
                if new_len > *budget {
                    return output.to_string();
                }
            }
            let mut patched = String::with_capacity(output.len() - from.len() + to.len());
            patched.push_str(&output[..pos]);
            patched.push_str(&to);
            patched.push_str(&output[pos + from.len()..]);
            return patched;
        }
    }
    output.to_string()
}

fn main() -> ExitCode {
    // args_os() évite le panic de std::env::args() sur argv non-UTF-8.
    // Conversion lossy explicite: octets invalides remplacés par U+FFFD.
    let argv: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|s| s.to_string_lossy().into_owned())
        .collect();
    let lang_hint = megafetch_cli::args::lang_from_args(&argv);
    let args = match megafetch_cli::args::parse(argv) {
        Ok(a) => a,
        Err(e) => {
            // Conserve la langue effective issue des arguments (--lang) si présente,
            // sinon détection système.
            let texts = megafetch_cli::i18n::Texts::new(lang_hint);
            eprintln!("megafetch: {}", megafetch_cli::render::sanitize_text(&e));
            eprintln!("{}", texts.usage());
            return ExitCode::from(2);
        }
    };
    let lang = args.lang;
    let texts = megafetch_cli::i18n::Texts::new(lang);
    if args.help {
        return match print_out(texts.usage()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => exit_for_io(&e),
        };
    }
    if args.version {
        let v = format!(
            "megafetch {} (schéma {})\n",
            megafetch_core::VERSION,
            megafetch_core::SCHEMA_VERSION
        );
        return match print_out(&v) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => exit_for_io(&e),
        };
    }

    let ctx = Context::system();
    let report = collect::collect(&ctx);

    let redacted = if let Some(ref list) = args.redact {
        // --redact active sans champ connu : allowlist vide = tout masqué (fail-closed),
        // mais on avertit explicitement pour éviter la fausse confiance.
        let unknown: Vec<String> = list
            .iter()
            .filter(|n| !megafetch_core::report::field_names::all().contains(&n.as_str()))
            .cloned()
            .collect();
        if !unknown.is_empty() {
            for name in &unknown {
                eprintln!(
                    "{}",
                    texts.warn_unknown_redact_field(&megafetch_cli::render::sanitize_text(name))
                );
            }
        }
        RedactedReport::scrub(&report, list)
    } else {
        RedactedReport::unredacted(report)
    };

    // Rendu unique (celui émis) : on mesure la durée de cette passe de rendu.
    // La valeur est ensuite substituée dans la chaîne produite (hors rendu) ;
    // en --ai, la substitution n'est appliquée que si le budget reste respecté.
    let for_render = redacted.with_render_time_unknown();
    let render_start = std::time::Instant::now();
    let output = match &args.mode {
        megafetch_cli::args::Mode::Terminal => {
            megafetch_cli::render::terminal::render_with_lang(&for_render, lang)
        }
        megafetch_cli::args::Mode::Json => megafetch_cli::render::json::render(&for_render),
        megafetch_cli::args::Mode::Ai { budget } => {
            megafetch_cli::render::ai::render(&for_render, *budget)
        }
    };
    let render_us = render_start.elapsed().as_micros() as u64;
    let output = patch_render_time(&output, &args.mode, render_us);
    match print_out(&output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => exit_for_io(&e),
    }
}

#[cfg(test)]
mod tests {
    use super::patch_render_time;
    use megafetch_cli::args::Mode;

    #[test]
    fn terminal_replaces_placeholder() {
        let out = "MegaFetch\n  rendu: INCONNU (non mesuré)\n  sous-processus: 0\n";
        let patched = patch_render_time(out, &Mode::Terminal, 1234);
        assert!(patched.contains("  rendu: 1234 us"));
        assert!(!patched.contains("INCONNU"));
    }

    #[test]
    fn terminal_replaces_placeholder_en() {
        let out = "MegaFetch\n  render: UNKNOWN (not measured)\n  subprocesses: 0\n";
        let patched = patch_render_time(out, &Mode::Terminal, 4321);
        assert!(patched.contains("  render: 4321 us"));
        assert!(!patched.contains("UNKNOWN"));
    }

    #[test]
    fn json_replaces_with_numeric_value() {
        let out =
            r#"{"sobriety":{"collect_time_us":10,"render_time_us":null,"subprocess_count":0}}"#;
        let patched = patch_render_time(out, &Mode::Json, 987);
        assert!(patched.contains("\"render_time_us\":987"));
        assert!(!patched.contains("null"));
        // valeur numérique JSON valide (pas de guillemets, pas de placeholder)
        let v: String = patched
            .split("\"render_time_us\":")
            .nth(1)
            .unwrap()
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        assert_eq!(v, "987");
    }

    #[test]
    fn ai_inserts_when_budget_allows() {
        let line = "sobriety.render_time_us=INCONNU\n";
        let out = format!("a=1\n{line}");
        let patched = patch_render_time(&out, &Mode::Ai { budget: 200 }, 42);
        assert!(patched.contains("sobriety.render_time_us=42"));
        assert!(!patched.contains("INCONNU"));
        assert!(patched.len() <= 200);
    }

    #[test]
    fn ai_keeps_unknown_when_insertion_would_exceed_budget() {
        // budget serré : juste la taille de la sortie originale
        let out = "x=1\nsobriety.render_time_us=INCONNU\n".to_string();
        let budget = out.len(); // u64::MAX (20 chars) est plus long que "INCONNU" (7 chars)
        let patched = patch_render_time(&out, &Mode::Ai { budget }, u64::MAX);
        assert!(patched.contains("sobriety.render_time_us=INCONNU"));
        assert!(patched.len() <= budget);
        assert_eq!(patched, out);
    }

    #[test]
    fn absent_placeholder_leaves_output_unchanged() {
        let out = "pas de sobriété ici\n";
        let patched = patch_render_time(out, &Mode::Terminal, 55);
        assert_eq!(patched, out);
    }

    #[test]
    fn ai_final_size_never_exceeds_budget() {
        // Cas limite : remplacement rendrait la sortie plus longue que le budget.
        let base = "sobriety.render_time_us=INCONNU"; // 31 chars
        let budget = base.len();
        for us in [0u64, 1, 9, 10, 999, 1000, u64::MAX] {
            let patched = patch_render_time(base, &Mode::Ai { budget }, us);
            assert!(
                patched.len() <= budget,
                "dépassement budget pour {us}: {}",
                patched.len()
            );
            // soit INCONNU conservé, soit valeur insérée mais taille ok
            let has_num = patched.contains(&format!("sobriety.render_time_us={us}"));
            let has_unknown = patched.contains("sobriety.render_time_us=INCONNU");
            assert!(has_num || has_unknown);
        }
    }
}
