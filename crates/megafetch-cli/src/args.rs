// SPDX-License-Identifier: GPL-3.0-only

use crate::i18n::{Lang, Texts};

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
    pub lang: Lang,
}

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Args, String> {
    let v: Vec<String> = args.into_iter().collect();
    // Dernière langue valide explicite (--lang) gouverne l'erreur et l'aide.
    let lang = lang_from_args(&v);
    parse_with_lang(lang, v)
}

fn parse_lang_value(v: &str) -> Result<Lang, String> {
    match v.to_ascii_lowercase().as_str() {
        "fr" => Ok(Lang::Fr),
        "en" => Ok(Lang::En),
        _ => Err(format!("--lang: valeur invalide: {v} (attendu: fr|en)")),
    }
}

/// Best-effort: conserve la dernière langue `--lang` valide présente dans les args,
/// sinon détection système. N'échoue pas (utilisé pour le chemin d'erreur).
pub fn lang_from_args(args: &[String]) -> Lang {
    let mut lang = Lang::detect();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--lang" => {
                if let Some(v) = it.next() {
                    if let Ok(l) = parse_lang_value(v) {
                        lang = l;
                    }
                }
            }
            _ if a.starts_with("--lang=") => {
                if let Ok(l) = parse_lang_value(&a["--lang=".len()..]) {
                    lang = l;
                }
            }
            _ => {}
        }
    }
    lang
}

pub fn parse_with_lang<I: IntoIterator<Item = String>>(
    lang: Lang,
    args: I,
) -> Result<Args, String> {
    let t = Texts::new(lang);
    let mut mode = Mode::Terminal;
    let mut redact: Option<Vec<String>> = None;
    let mut help = false;
    let mut version = false;
    let mut budget: Option<usize> = None;
    let mut ai = false;
    let mut json = false;
    let mut chosen_lang = lang;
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
                    .ok_or_else(|| t.err_budget_expects_number().to_string())?;
                if v.starts_with('-') {
                    return Err(t.err_budget_expects_number_not_option(&v));
                }
                budget = Some(
                    v.parse::<usize>()
                        .map_err(|_| t.err_budget_invalid_number(&v))?,
                );
            }
            "--redact" => {
                let v = it
                    .next()
                    .ok_or_else(|| t.err_redact_expects_list().to_string())?;
                if v.starts_with('-') {
                    return Err(t.err_redact_expects_list_not_option(&v));
                }
                redact = Some(megafetch_core::redact::parse_allowlist(&v));
            }
            "--lang" => {
                let v = it
                    .next()
                    .ok_or_else(|| t.err_lang_expects_value().to_string())?;
                chosen_lang = parse_lang_value(&v).map_err(|e| match chosen_lang {
                    Lang::Fr => e,
                    Lang::En => format!("--lang: invalid value: {v} (expected: fr|en)"),
                })?;
            }
            "--help" | "-h" => help = true,
            "--version" | "-V" => version = true,
            _ if a.starts_with("--budget=") => {
                let v = &a["--budget=".len()..];
                budget = Some(
                    v.parse::<usize>()
                        .map_err(|_| t.err_budget_invalid_number(v))?,
                );
            }
            _ if a.starts_with("--redact=") => {
                let v = &a["--redact=".len()..];
                redact = Some(megafetch_core::redact::parse_allowlist(v));
            }
            _ if a.starts_with("--lang=") => {
                let v = &a["--lang=".len()..];
                chosen_lang = parse_lang_value(v).map_err(|_| match chosen_lang {
                    Lang::Fr => format!("--lang: valeur invalide: {v} (attendu: fr|en)"),
                    Lang::En => format!("--lang: invalid value: {v} (expected: fr|en)"),
                })?;
            }
            _ if a.starts_with('-') => return Err(t.err_unknown_option(&a)),
            _ => return Err(t.err_unexpected_arg(&a)),
        }
    }
    if json && ai {
        return Err(t.err_modes_incompatible().into());
    }
    if ai {
        let b = budget.ok_or_else(|| t.err_ai_requires_budget().to_string())?;
        mode = Mode::Ai { budget: b };
    } else if budget.is_some() {
        return Err(t.err_budget_only_with_ai().into());
    }
    Ok(Args {
        mode,
        redact,
        help,
        version,
        lang: chosen_lang,
    })
}

pub fn usage() -> &'static str {
    usage_for_lang(Lang::detect())
}

pub fn usage_for_lang(lang: Lang) -> &'static str {
    Texts::new(lang).usage()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;

    fn args(v: &[&str]) -> Result<Args, String> {
        parse_with_lang(Lang::Fr, v.iter().map(|s| s.to_string()))
    }
    fn args_en(v: &[&str]) -> Result<Args, String> {
        parse_with_lang(Lang::En, v.iter().map(|s| s.to_string()))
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

    #[test]
    fn errors_are_translated_en() {
        let e = args_en(&["--json", "--ai", "--budget", "200"]).unwrap_err();
        assert!(e.contains("incompatible"));
        let e = args_en(&["--budget"]).unwrap_err();
        assert!(e.contains("expects a number"));
        let e = args_en(&["--redact", "--json"]).unwrap_err();
        assert!(e.contains("not an option"));
        let e = args_en(&["--wat"]).unwrap_err();
        assert!(e.contains("unknown option"));
        let e = args_en(&["oops"]).unwrap_err();
        assert!(e.contains("unexpected argument"));
    }

    #[test]
    fn help_text_translated() {
        let fr = usage_for_lang(Lang::Fr);
        let en = usage_for_lang(Lang::En);
        assert!(fr.contains("aide"));
        assert!(en.contains("help"));
        assert!(en.contains("JSON output"));
        assert!(fr.contains("sortie JSON"));
        assert!(fr.contains("--lang"));
        assert!(en.contains("--lang"));
    }

    #[test]
    fn lang_option_parses() {
        assert_eq!(args(&["--lang", "en"]).unwrap().lang, Lang::En);
        assert_eq!(args(&["--lang", "fr"]).unwrap().lang, Lang::Fr);
        assert_eq!(args(&["--lang=en"]).unwrap().lang, Lang::En);
        assert!(args_en(&["--lang", "de"])
            .unwrap_err()
            .contains("invalid value"));
    }
}
