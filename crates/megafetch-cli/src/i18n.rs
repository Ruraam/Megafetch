// SPDX-License-Identifier: GPL-3.0-only

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
}

impl Lang {
    pub fn detect_from_values(
        lc_all: Option<&str>,
        lc_messages: Option<&str>,
        lang: Option<&str>,
    ) -> Self {
        // precedence: LC_ALL, LC_MESSAGES, LANG (standard)
        let raw = lc_all
            .filter(|v| !v.is_empty())
            .or_else(|| lc_messages.filter(|v| !v.is_empty()))
            .or_else(|| lang.filter(|v| !v.is_empty()));
        let Some(v) = raw else {
            return Lang::En;
        };
        let lower = v.to_ascii_lowercase();
        if lower == "c" || lower == "posix" {
            return Lang::En;
        }
        if lower.starts_with("fr") {
            Lang::Fr
        } else {
            Lang::En
        }
    }

    pub fn detect() -> Self {
        let lc_all = std::env::var("LC_ALL").ok();
        let lc_messages = std::env::var("LC_MESSAGES").ok();
        let lang = std::env::var("LANG").ok();
        Self::detect_from_values(lc_all.as_deref(), lc_messages.as_deref(), lang.as_deref())
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Texts {
    pub lang: Lang,
}

impl Texts {
    pub fn new(lang: Lang) -> Self {
        Self { lang }
    }

    pub fn usage(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Usage: megafetch [--json] [--ai --budget N] [--redact CHAMPS] [--lang fr|en]\n\n  --json              sortie JSON (schéma versionné)\n  --ai --budget N     contexte borné pour agent (N octets)\n  --redact CHAMPS     allowlist de champs (séparés par virgules), fail-closed\n  --lang fr|en        langue de sortie (défaut: détection système)\n  --help              aide\n  --version           version\n",
            Lang::En => "Usage: megafetch [--json] [--ai --budget N] [--redact FIELDS] [--lang fr|en]\n\n  --json              JSON output (versioned schema)\n  --ai --budget N     bounded context for agents (N bytes)\n  --redact FIELDS     field allowlist (comma-separated), fail-closed\n  --lang fr|en        output language (default: system detection)\n  --help              help\n  --version           version\n",
        }
    }

    pub fn err_lang_expects_value(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "--lang attend une valeur (fr|en)",
            Lang::En => "--lang expects a value (fr|en)",
        }
    }

    pub fn err_budget_expects_number(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "--budget attend un nombre",
            Lang::En => "--budget expects a number",
        }
    }
    pub fn err_budget_expects_number_not_option(&self, v: &str) -> String {
        match self.lang {
            Lang::Fr => format!("--budget attend un nombre, pas une option: {v}"),
            Lang::En => format!("--budget expects a number, not an option: {v}"),
        }
    }
    pub fn err_budget_invalid_number(&self, v: &str) -> String {
        match self.lang {
            Lang::Fr => format!("--budget: nombre invalide: {v}"),
            Lang::En => format!("--budget: invalid number: {v}"),
        }
    }
    pub fn err_redact_expects_list(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "--redact attend une liste de champs (allowlist)",
            Lang::En => "--redact expects a field list (allowlist)",
        }
    }
    pub fn err_redact_expects_list_not_option(&self, v: &str) -> String {
        match self.lang {
            Lang::Fr => format!("--redact attend une liste de champs, pas une option: {v}"),
            Lang::En => format!("--redact expects a field list, not an option: {v}"),
        }
    }
    pub fn err_unknown_option(&self, a: &str) -> String {
        match self.lang {
            Lang::Fr => format!("option inconnue: {a}"),
            Lang::En => format!("unknown option: {a}"),
        }
    }
    pub fn err_unexpected_arg(&self, a: &str) -> String {
        match self.lang {
            Lang::Fr => format!("argument inattendu: {a}"),
            Lang::En => format!("unexpected argument: {a}"),
        }
    }
    pub fn err_modes_incompatible(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "modes incompatibles: --json et --ai sont exclusifs",
            Lang::En => "incompatible modes: --json and --ai are exclusive",
        }
    }
    pub fn err_ai_requires_budget(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "--ai requiert --budget N",
            Lang::En => "--ai requires --budget N",
        }
    }
    pub fn err_budget_only_with_ai(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "--budget ne s'utilise qu'avec --ai",
            Lang::En => "--budget can only be used with --ai",
        }
    }
    pub fn warn_unknown_redact_field(&self, name: &str) -> String {
        match self.lang {
            Lang::Fr => format!(
                "megafetch: avertissement: champ --redact inconnu ignoré par l'allowlist: {name}"
            ),
            Lang::En => {
                format!("megafetch: warning: unknown --redact field ignored by allowlist: {name}")
            }
        }
    }

    // Terminal labels
    pub fn t_tagline(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Mesuré · Empilé · Garanti · Agent-ready",
            Lang::En => "Measured · Stacked · Guaranteed · Agent-ready",
        }
    }
    pub fn t_stratigraphy(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Stratigraphie (parcours explicite)",
            Lang::En => "Stratigraphy (explicit traversal)",
        }
    }
    pub fn t_detections(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Détections (toutes, sans élection)",
            Lang::En => "Detections (all, no election)",
        }
    }
    pub fn t_conflicts(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Conflits (non arbitrés)",
            Lang::En => "Conflicts (not arbitrated)",
        }
    }
    pub fn t_boundary(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Frontière",
            Lang::En => "Boundary",
        }
    }
    pub fn t_sobriety(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Autosobriété",
            Lang::En => "Self-sobriety",
        }
    }
    pub fn t_redaction(&self, count: usize) -> String {
        match self.lang {
            Lang::Fr => {
                format!("rédaction : active (allowlist fail-closed, {count} champs autorisés)")
            }
            Lang::En => {
                format!("redaction: active (fail-closed allowlist, {count} allowed fields)")
            }
        }
    }
    pub fn t_unknown(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "INCONNU",
            Lang::En => "UNKNOWN",
        }
    }
    pub fn t_conflict(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "CONFLIT",
            Lang::En => "CONFLICT",
        }
    }
    pub fn t_not_measured(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "INCONNU (non mesuré)",
            Lang::En => "UNKNOWN (not measured)",
        }
    }
    pub fn t_collect(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "  collecte",
            Lang::En => "  collect",
        }
    }
    pub fn t_render(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "  rendu",
            Lang::En => "  render",
        }
    }
    pub fn t_subprocesses(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "  sous-processus",
            Lang::En => "  subprocesses",
        }
    }
    pub fn t_binary(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "  binaire",
            Lang::En => "  binary",
        }
    }
    pub fn t_bytes(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "octets",
            Lang::En => "bytes",
        }
    }

    pub fn level(&self, raw: &str) -> &'static str {
        match (self.lang, raw) {
            (Lang::En, "MESURÉ") => "MEASURED",
            (Lang::En, "LU") => "READ",
            (Lang::En, "DÉCLARÉ") => "DECLARED",
            (Lang::En, "INCONNU") => "UNKNOWN",
            (_, "MESURÉ") => "MESURÉ",
            (_, "LU") => "LU",
            (_, "DÉCLARÉ") => "DÉCLARÉ",
            (_, "INCONNU") => "INCONNU",
            _ => "INCONNU",
        }
    }

    pub fn node_kind<'a>(&self, raw: &'a str) -> &'a str {
        match (self.lang, raw) {
            (Lang::En, "hôte") => "host",
            (Lang::En, "noyau") => "kernel",
            (Lang::En, "frontière") => "boundary",
            (Lang::En, "environnement") => "environment",
            (Lang::En, "service") => "service",
            (Lang::En, "shell") => "shell",
            (Lang::En, "terminal") => "terminal",
            _ => raw,
        }
    }

    pub fn node_label(&self, raw: &str) -> String {
        if matches!(self.lang, Lang::Fr) {
            return raw.to_string();
        }
        // exacts
        match raw {
            "hôte" => return "host".to_string(),
            "hôte (machine)" => return "host (machine)".to_string(),
            "noyau" => return "kernel".to_string(),
            "noyau Linux (release INCONNU)" => return "Linux kernel (release UNKNOWN)".to_string(),
            "noyau hôte (sous UML, non observable)" => {
                return "host kernel (under UML, not observable)".to_string()
            }
            "au-delà : non observable depuis ce processus" => {
                return "beyond: not observable from this process".to_string()
            }
            "frontière" => return "boundary".to_string(),
            "PRoot (interception syscall)" => return "PRoot (syscall interception)".to_string(),
            "Termux (Android)" => return "Termux (Android)".to_string(),
            "session SSH" => return "SSH session".to_string(),
            "contexte conteneur (heuristique)" => {
                return "container context (heuristic)".to_string()
            }
            "shell" | "terminal" | "CI" => return raw.to_string(),
            _ => {}
        }
        if let Some(rest) = raw.strip_prefix("noyau Linux ") {
            if let Some(rest2) = rest.strip_suffix(" (UML)") {
                return format!("Linux kernel {rest2} (UML)");
            }
            return format!("Linux kernel {rest}");
        }
        if let Some(rest) =
            raw.strip_prefix("noyau UML possible (hostfs seul, faux positif possible)")
        {
            let rest = rest.trim_start();
            let tail = if rest.is_empty() {
                String::new()
            } else {
                format!(" {}", self.node_label(rest))
            };
            return format!("possible UML kernel (hostfs only, possible false positive){tail}");
        }
        raw.to_string()
    }

    pub fn boundary_label(&self, raw: &str) -> String {
        if matches!(self.lang, Lang::Fr) {
            return raw.to_string();
        }
        if raw == "au-delà : non observable depuis ce processus" {
            return "beyond: not observable from this process".to_string();
        }
        raw.to_string()
    }

    pub fn boundary_reason(&self, raw: &str) -> String {
        if matches!(self.lang, Lang::Fr) {
            return raw.to_string();
        }
        if raw == "MegaFetch n'observe que ce qui est lisible depuis le périmètre courant; aucune couche non observée n'est affirmée" {
            return "MegaFetch only observes what is readable from the current scope; no unobserved layer is asserted".to_string();
        }
        raw.to_string()
    }

    // field labels
    pub fn l_system(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Système",
            Lang::En => "System",
        }
    }
    pub fn l_version(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Version",
            Lang::En => "Version",
        }
    }
    pub fn l_id(&self) -> &'static str {
        "ID"
    }
    pub fn l_kernel(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Noyau",
            Lang::En => "Kernel",
        }
    }
    pub fn l_release(&self) -> &'static str {
        "Release"
    }
    pub fn l_kernel_version(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Version noyau",
            Lang::En => "Kernel version",
        }
    }
    pub fn l_arch(&self) -> &'static str {
        "Arch"
    }
    pub fn l_cpu(&self) -> &'static str {
        "CPU"
    }
    pub fn l_cpu_affinity_allowed(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Cœurs autorisés (affinité)",
            Lang::En => "Allowed cores (affinity)",
        }
    }
    pub fn l_cpu_affinity(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Affinité CPU",
            Lang::En => "CPU affinity",
        }
    }
    pub fn l_ram_total(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "RAM totale",
            Lang::En => "Total RAM",
        }
    }
    pub fn l_ram_available(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "RAM dispo",
            Lang::En => "Available RAM",
        }
    }
    pub fn l_hard_limit(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Limite dure",
            Lang::En => "Hard limit",
        }
    }
    pub fn l_hard_limit_source(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Source lim. dure",
            Lang::En => "Hard limit src",
        }
    }
    pub fn l_soft_limit(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Limite souple",
            Lang::En => "Soft limit",
        }
    }
    pub fn l_soft_limit_source(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Source lim. souple",
            Lang::En => "Soft limit src",
        }
    }
    pub fn l_disk_total(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Disque total",
            Lang::En => "Disk total",
        }
    }
    pub fn l_disk_free(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Disque libre",
            Lang::En => "Disk free",
        }
    }
    pub fn l_disk_scope(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Périmètre disque",
            Lang::En => "Disk scope",
        }
    }
    pub fn l_disk_source(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Source disque",
            Lang::En => "Disk source",
        }
    }
    pub fn l_uptime(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Uptime (s)",
            Lang::En => "Uptime (s)",
        }
    }
    pub fn l_user(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Utilisateur",
            Lang::En => "User",
        }
    }
    pub fn l_hostname(&self) -> &'static str {
        "Hostname"
    }
    pub fn l_shell(&self) -> &'static str {
        "Shell"
    }
    pub fn l_terminal_type(&self) -> &'static str {
        match self.lang {
            Lang::Fr => "Terminal (type)",
            Lang::En => "Terminal (type)",
        }
    }
    pub fn l_tty(&self) -> &'static str {
        "TTY"
    }
}

#[cfg(test)]
mod tests {
    use super::Lang;

    #[test]
    fn detect_fr() {
        assert_eq!(
            Lang::detect_from_values(Some("fr_FR.UTF-8"), None, None),
            Lang::Fr
        );
        assert_eq!(
            Lang::detect_from_values(Some("fr_FR"), None, None),
            Lang::Fr
        );
        assert_eq!(Lang::detect_from_values(Some("fr"), None, None), Lang::Fr);
        assert_eq!(
            Lang::detect_from_values(Some("fr_BE@euro"), None, None),
            Lang::Fr
        );
        assert_eq!(
            Lang::detect_from_values(None, Some("fr_CA.UTF-8"), Some("en_US")),
            Lang::Fr
        );
    }
    #[test]
    fn detect_en_fallback() {
        assert_eq!(Lang::detect_from_values(None, None, None), Lang::En);
        assert_eq!(Lang::detect_from_values(Some("C"), None, None), Lang::En);
        assert_eq!(
            Lang::detect_from_values(Some("POSIX"), None, None),
            Lang::En
        );
        assert_eq!(
            Lang::detect_from_values(Some("en_US.UTF-8"), None, None),
            Lang::En
        );
        assert_eq!(
            Lang::detect_from_values(Some(""), Some(""), Some("de_DE")),
            Lang::En
        );
    }
    #[test]
    fn detect_priority_lc_all_over_lc_messages_over_lang() {
        assert_eq!(
            Lang::detect_from_values(
                Some("fr_FR.UTF-8"),
                Some("en_US.UTF-8"),
                Some("en_US.UTF-8")
            ),
            Lang::Fr
        );
        assert_eq!(
            Lang::detect_from_values(
                Some("en_US.UTF-8"),
                Some("fr_FR.UTF-8"),
                Some("fr_FR.UTF-8")
            ),
            Lang::En
        );
        assert_eq!(
            Lang::detect_from_values(None, Some("fr_FR.UTF-8"), Some("en_US.UTF-8")),
            Lang::Fr
        );
        assert_eq!(
            Lang::detect_from_values(None, None, Some("fr_FR.UTF-8")),
            Lang::Fr
        );
        // empty LC_ALL falls through
        assert_eq!(
            Lang::detect_from_values(Some(""), Some("fr_FR.UTF-8"), Some("en_US.UTF-8")),
            Lang::Fr
        );
    }

    #[test]
    fn en_translates_non_exact_node_labels_and_boundary_reason() {
        let t = super::Texts::new(Lang::En);
        let fr = super::Texts::new(Lang::Fr);

        // variantes noyau exactes / préfixées
        assert_eq!(t.node_label("noyau"), "kernel");
        assert_eq!(
            t.node_label("noyau Linux 6.8.0-test"),
            "Linux kernel 6.8.0-test"
        );
        assert_eq!(
            t.node_label("noyau Linux 6.8.0-test (UML)"),
            "Linux kernel 6.8.0-test (UML)"
        );
        assert_eq!(
            t.node_label("noyau Linux (release INCONNU)"),
            "Linux kernel (release UNKNOWN)"
        );

        // UML possible (non exact / heuristique) + variante noyau imbriquée
        assert_eq!(
            t.node_label(
                "noyau UML possible (hostfs seul, faux positif possible) noyau Linux 6.8.0"
            ),
            "possible UML kernel (hostfs only, possible false positive) Linux kernel 6.8.0"
        );

        // frontière / raison
        assert_eq!(
            t.boundary_label("au-delà : non observable depuis ce processus"),
            "beyond: not observable from this process"
        );
        assert_eq!(
            t.boundary_reason("MegaFetch n'observe que ce qui est lisible depuis le périmètre courant; aucune couche non observée n'est affirmée"),
            "MegaFetch only observes what is readable from the current scope; no unobserved layer is asserted"
        );
        // raison inconnue: passthrough (pas d'invention)
        assert_eq!(t.boundary_reason("raison inconnue X"), "raison inconnue X");

        // FR ne modifie pas
        assert_eq!(
            fr.node_label("noyau Linux 6.8.0-test (UML)"),
            "noyau Linux 6.8.0-test (UML)"
        );
        assert_eq!(
            fr.boundary_label("au-delà : non observable depuis ce processus"),
            "au-delà : non observable depuis ce processus"
        );
    }
}
