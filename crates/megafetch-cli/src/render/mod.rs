// SPDX-License-Identifier: GPL-3.0-only
pub mod ai;
pub mod json;
pub mod terminal;

/// Neutralise les séquences de contrôle terminal (C0, DEL, ESC) pour éviter
/// l'injection de séquences ANSI dans les sorties texte.
pub fn sanitize_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\t' => out.push(' '),
            '\x1b' => out.push_str("\\x1b"),
            c if c.is_control() || c == '\u{007f}' => {
                out.push_str(&format!("\\x{:02x}", c as u32));
            }
            // Bidi/format controls: neutraliser pour éviter spoofing terminal.
            // Couvre LRE/RLE/PDF/LRO/RLO/LRI/RLI/FSI/PDI/LRM/RLM/ALM + LS/PS.
            '\u{061C}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{2028}'
            | '\u{2029}' => {
                out.push_str(&format!("\\u{{{:04X}}}", ch as u32));
            }
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::sanitize_text;

    #[test]
    fn sanitize_neutralizes_bidi_and_controls() {
        let s = "A\u{200E}B\u{200F}C\u{061C}D\u{202A}E\u{202E}F\x1b[31mG".to_string();
        let out = sanitize_text(&s);
        assert!(!out.contains('\u{200E}'));
        assert!(!out.contains('\u{200F}'));
        assert!(!out.contains('\u{061C}'));
        assert!(!out.contains('\u{202A}'));
        assert!(!out.contains('\u{202E}'));
        assert!(!out.contains('\u{1b}'));
        assert!(out.contains("\\u{200E}"));
        assert!(out.contains("\\u{200F}"));
        assert!(out.contains("\\u{061C}"));
        assert!(out.contains("\\x1b"));
    }
}
