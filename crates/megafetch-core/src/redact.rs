// SPDX-License-Identifier: GPL-3.0-only

/// Vérifie si un champ nommé est autorisé par la liste d'autorisation.
/// Fail-closed : si l'allowlist est active, seul un nom explicitement listé passe.
/// Un champ nouveau ou inconnu est exclu par défaut.
pub fn is_allowed(allowlist: Option<&[String]>, field_name: &str) -> bool {
    match allowlist {
        None => true, // pas de rédaction active
        Some(list) => list.iter().any(|a| a == field_name),
    }
}

/// Parse une liste "a,b,c" en noms triés/dédupliqués. Vide = rien n'est autorisé.
pub fn parse_allowlist(spec: &str) -> Vec<String> {
    let mut v: Vec<String> = spec
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();
    v.sort();
    v.dedup();
    v
}
