// SPDX-License-Identifier: GPL-3.0-only

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Terminal,
    Json,
    Ai { budget: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub mode: Mode,
    pub redact: Option<Vec<String>>, // None = no redaction; Some(vec) = allowlist (fail-closed)
    pub help: bool,
    pub version: bool,
}

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Args, String> {
    let mut mode = Mode::Terminal;
    let mut redact: Option<Vec<String>> = None;
    let mut help = false;
    let mut version = false;
    let mut budget: Option<usize> = None;
    let mut ai = false;
    let mut json = false;
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => {
                json = true;
                mode = Mode::Json;
            }
            "--ai" => {
                ai = true;
            }
            "--budget" => {
                let v = it
                    .next()
                    .ok_or_else(|| "--budget attend un nombre".to_string())?;
                if v.starts_with('-') {
                    return Err(format!("--budget attend un nombre, pas une option: {v}"));
                }
                budget = Some(
                    v.parse::<usize>()
                        .map_err(|_| format!("--budget: nombre invalide: {v}"))?,
                );
            }
            "--redact" => {
                let v = it
                    .next()
                    .ok_or_else(|| "--redact attend une liste de champs (allowlist)".to_string())?;
                if v.starts_with('-') {
                    return Err(format!(
                        "--redact attend une liste de champs, pas une option: {v}"
                    ));
                }
                redact = Some(megafetch_core::redact::parse_allowlist(&v));
            }
            "--help" | "-h" => help = true,
            "--version" | "-V" => version = true,
            _ if a.starts_with("--budget=") => {
                let v = &a["--budget=".len()..];
                budget = Some(
                    v.parse::<usize>()
                        .map_err(|_| format!("--budget: nombre invalide: {v}"))?,
                );
            }
            _ if a.starts_with("--redact=") => {
                let v = &a["--redact=".len()..];
                redact = Some(megafetch_core::redact::parse_allowlist(v));
            }
            _ if a.starts_with('-') => return Err(format!("option inconnue: {a}")),
            _ => return Err(format!("argument inattendu: {a}")),
        }
    }
    if json && ai {
        return Err("modes incompatibles: --json et --ai sont exclusifs".into());
    }
    if ai {
        let b = budget.ok_or_else(|| "--ai requiert --budget N".to_string())?;
        mode = Mode::Ai { budget: b };
    } else if budget.is_some() {
        return Err("--budget ne s'utilise qu'avec --ai".into());
    }
    Ok(Args {
        mode,
        redact,
        help,
        version,
    })
}

pub fn usage() -> &'static str {
    "Usage: megafetch [--json] [--ai --budget N] [--redact CHAMPS]\n\n  --json              sortie JSON (schéma versionné)\n  --ai --budget N     contexte borné pour agent (N octets)\n  --redact CHAMPS     allowlist de champs (séparés par virgules), fail-closed\n  --help              aide\n  --version           version\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Result<Args, String> {
        parse(v.iter().map(|s| s.to_string()))
    }

    #[test]
    fn json_and_ai_are_rejected() {
        let e = args(&["--json", "--ai", "--budget", "200"]).unwrap_err();
        assert!(e.contains("incompatibles"));
        let e = args(&["--ai", "--json", "--budget", "200"]).unwrap_err();
        assert!(e.contains("incompatibles"));
    }

    #[test]
    fn redact_rejects_option_like_value() {
        let e = args(&["--redact", "--json"]).unwrap_err();
        assert!(e.contains("pas une option"));
    }

    #[test]
    fn budget_rejects_option_like_value() {
        let e = args(&["--ai", "--budget", "--json"]).unwrap_err();
        assert!(e.contains("pas une option"));
    }

    #[test]
    fn valid_modes_still_parse() {
        assert!(matches!(args(&["--json"]).unwrap().mode, Mode::Json));
        assert!(matches!(
            args(&["--ai", "--budget", "128"]).unwrap().mode,
            Mode::Ai { budget: 128 }
        ));
    }
}
