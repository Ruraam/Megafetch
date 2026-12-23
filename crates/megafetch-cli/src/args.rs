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
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => mode = Mode::Json,
            "--ai" => {
                ai = true;
            }
            "--budget" => {
                let v = it
                    .next()
                    .ok_or_else(|| "--budget attend un nombre".to_string())?;
                budget = Some(
                    v.parse::<usize>()
                        .map_err(|_| format!("--budget: nombre invalide: {v}"))?,
                );
            }
            "--redact" => {
                let v = it
                    .next()
                    .ok_or_else(|| "--redact attend une liste de champs (allowlist)".to_string())?;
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
