// SPDX-License-Identifier: GPL-3.0-only

use std::fmt;

/// Niveau de preuve d'un champ. Jamais inventé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Mesuré par MegaFetch (exercice direct, mesure active).
    Mesure,
    /// Lu/observé directement (fichier, appel système) sans interprétation forte.
    Lu,
    /// Déclaré par l'environnement/outillage, non vérifié.
    Declare,
    /// Inconnu : absent, illisible ou hors de portée. Raison portée par la provenance.
    Inconnu,
}

impl Level {
    /// Ordre explicite de confiance (plus haut = plus fort). Pas de dérivation Ord implicite.
    pub fn rank(self) -> u8 {
        match self {
            Level::Mesure => 3,
            Level::Lu => 2,
            Level::Declare => 1,
            Level::Inconnu => 0,
        }
    }
    /// Niveau le plus faible des deux (pour les arêtes : minimum des niveaux reliés).
    pub fn min(self, other: Level) -> Level {
        if self.rank() <= other.rank() {
            self
        } else {
            other
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Mesure => "MESURÉ",
            Level::Lu => "LU",
            Level::Declare => "DÉCLARÉ",
            Level::Inconnu => "INCONNU",
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// État d'un champ : connu, inconnu (absent/illisible), ou en conflit explicite.
/// Un conflit n'est jamais représenté comme INCONNU : les valeurs restent connues
/// mais divergentes, et l'état le dit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldState {
    Known,
    Unknown,
    Conflict,
}

impl FieldState {
    pub fn as_str(self) -> &'static str {
        match self {
            FieldState::Known => "connu",
            FieldState::Unknown => "inconnu",
            FieldState::Conflict => "conflit",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provenance {
    pub source: String,
    pub method: String,
    pub freshness: String,
    pub limits: Vec<String>,
}

impl Provenance {
    pub fn new(source: impl Into<String>, method: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            method: method.into(),
            freshness: "collecte".into(),
            limits: Vec::new(),
        }
    }
    pub fn with_limit(mut self, limit: impl Into<String>) -> Self {
        self.limits.push(limit.into());
        self
    }
    pub fn with_freshness(mut self, freshness: impl Into<String>) -> Self {
        self.freshness = freshness.into();
        self
    }
}

/// Un champ observé.
/// - `Known` : `value` présente.
/// - `Unknown` : `value` absente, `level` INCONNU, raison dans la provenance.
/// - `Conflict` : `value` absente (aucun arbitrage), `level` = minimum des niveaux
///   candidats (preuve la plus faible), détails dans `Conflict` du rapport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field<T> {
    pub value: Option<T>,
    pub level: Level,
    pub state: FieldState,
    pub provenance: Provenance,
}

impl<T> Field<T> {
    pub fn known(value: T, level: Level, provenance: Provenance) -> Self {
        Self {
            value: Some(value),
            level,
            state: FieldState::Known,
            provenance,
        }
    }
    pub fn unknown(provenance: Provenance) -> Self {
        Self {
            value: None,
            level: Level::Inconnu,
            state: FieldState::Unknown,
            provenance,
        }
    }
    /// Champ en conflit : deux valeurs connues divergent, aucun arbitrage silencieux.
    pub fn conflict(best_level: Level, provenance: Provenance) -> Self {
        Self {
            value: None,
            level: best_level,
            state: FieldState::Conflict,
            provenance,
        }
    }
    pub fn is_known(&self) -> bool {
        self.state == FieldState::Known && self.value.is_some()
    }
}

/// Valeur candidate dans un conflit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub value: String,
    pub level: Level,
    pub source: String,
    pub method: String,
    pub freshness: String,
    pub limits: Vec<String>,
}

/// Conflit réel : même champ, même périmètre, valeurs différentes. Jamais arbitré.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    pub field: String,
    pub candidates: Vec<Candidate>,
    pub note: String,
}

/// Frontière de visibilité explicite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibilityBoundary {
    pub label: String,
    pub reason: String,
}

/// Enveloppe de reproductibilité. Aucun identifiant de machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub megafetch_version: String,
    pub schema_version: u32,
    pub probes: Vec<ProbeInfo>,
    pub measurement_conditions: Vec<String>,
    pub limitations: Vec<String>,
    pub redaction: RedactionState,
}

/// État d'une sonde dans l'enveloppe :
/// - `Used` : réellement tentée avec au moins une source exploitable/exécutée ;
/// - `Partial` : tentée avec au moins une source exploitable, mais une capacité
///   gardée ABI de la sonde est désactivée (ex. procfs noyau lisible alors que
///   le repli `uname(2)` est désactivé) ;
/// - `Disabled` : non tentée car désactivée par une garde ABI ;
/// - `Unreadable` : tentée mais lecture/appel en échec ou aucune source exploitable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeState {
    Used,
    Partial,
    Disabled,
    Unreadable,
}

impl ProbeState {
    pub fn as_str(self) -> &'static str {
        match self {
            ProbeState::Used => "utilisée",
            ProbeState::Partial => "partielle",
            ProbeState::Disabled => "désactivée",
            ProbeState::Unreadable => "illisible",
        }
    }
}

impl fmt::Display for ProbeState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeInfo {
    pub name: String,
    pub version: String,
    /// État réel de la sonde (jamais déclarée exécutée sans preuve).
    pub state: ProbeState,
    /// Détail factuel : source lue, repli effectif, garde ABI ou erreur.
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedactionState {
    pub active: bool,
    pub mode: String,
    pub allowed_fields: Vec<String>,
}

impl RedactionState {
    pub fn inactive() -> Self {
        Self {
            active: false,
            mode: "none".into(),
            allowed_fields: Vec::new(),
        }
    }
    pub fn allowlist(mut fields: Vec<String>) -> Self {
        fields.sort();
        fields.dedup();
        Self {
            active: true,
            mode: "allowlist-fail-closed".into(),
            allowed_fields: fields,
        }
    }
}

/// Mesure d'autosobriété, affichée dans chaque rendu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sobriety {
    pub collect_time_us: u64,
    pub render_time_us: Option<u64>,
    pub subprocess_count: u32,
    pub rss_kib: Option<u64>,
    pub rss_hwm_kib: Option<u64>,
    pub binary_bytes: Option<u64>,
    pub notes: Vec<String>,
}
