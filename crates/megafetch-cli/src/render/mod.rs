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

    #[test]
    fn sanitize_ansi_malformed_incomplete_nested_controls() {
        let cases = vec![
            ("\x1b[31mRED", "normal CSI SGR"),
            ("\x1b[", "incomplete CSI"),
            ("\x1b[31", "incomplete CSI params"),
            ("\x1b[31;", "malformed CSI"),
            ("\x1b[31m\x1b[32mX\x1b[0m", "nested/repeated SGR"),
            ("\x1b]0;title\x07", "OSC with BEL"),
            ("\x1b", "bare ESC at end"),
            ("\x1b(", "incomplete charset"),
            ("\u{009B}31m", "C1 CSI"),
            ("A\x00B\x07C\x7fD", "C0 controls + DEL"),
        ];
        for (input, label) in cases {
            let out = sanitize_text(input);
            assert!(!out.contains('\x1b'), "ESC leaked ({label}): {out:?}");
            assert!(
                !out.contains('\u{009B}'),
                "C1 CSI leaked ({label}): {out:?}"
            );
            assert!(
                !out.chars().any(|c| c.is_control()),
                "control leaked ({label}): {out:?}"
            );
            // visible payload preserved where safe
            if label == "normal CSI SGR" {
                assert!(out.contains("RED"));
            }
            if label == "nested/repeated SGR" {
                assert!(out.contains('X'));
            }
        }
    }
}
