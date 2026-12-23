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
            // Bidi/format controls (F-29): neutraliser pour éviter spoofing terminal.
            '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{2028}' | '\u{2029}' => {
                out.push_str(&format!("\\u{{{:04X}}}", ch as u32));
            }
            c => out.push(c),
        }
    }
    out
}
