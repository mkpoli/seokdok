//! 세벌식 (Sebeolsik) keyboard layouts: 3-90, 3-91 (최종), and 3-93 (옛글).
//!
//! Keymaps follow the canonical `libhangul` definitions:
//! - `hangul-keyboard-39.xml.template` (Sebeolsik 3-90)
//! - `hangul-keyboard-3f.xml.template` (Sebeolsik Final / 3-91)
//! - `hangul-keyboard-3y.xml.template` (Sebeolsik Yetgeul / 3-93)
//!
//! Every mapped key yields an explicit conjoining jamo (`Cho`, `Jung`, `Jong`)
//! or a remapped literal character (digits and punctuation). Identity literals
//! (where a key produces itself) return `None` so callers can pass them through
//! like unmapped punctuation.

use crate::composer::dubeolsik::{self, jamo, letters, modern, open_syllable_with, Syl, MODERN_LETTERS};
use crate::composer::hangul_composer::{Composer, Part};
use crate::old_jamo;

/// Korean keyboard layout supported by [`crate::dubeolsik::Composer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum KeyboardLayout {
    /// 두벌식 (KS X 5002), with Microsoft Old Hangul Shift layer.
    #[default]
    Dubeolsik,
    /// 세벌식 3-90.
    Sebeolsik390,
    /// 세벌식 최종 (3-91).
    SebeolsikFinal,
    /// 세벌식 옛글 (3-93).
    SebeolsikYetgeul,
}

impl KeyboardLayout {
    /// Canonical config / API key for this layout.
    pub fn key(self) -> &'static str {
        match self {
            KeyboardLayout::Dubeolsik => "dubeolsik",
            KeyboardLayout::Sebeolsik390 => "sebeolsik-390",
            KeyboardLayout::SebeolsikFinal => "sebeolsik-final",
            KeyboardLayout::SebeolsikYetgeul => "sebeolsik-yetgeul",
        }
    }

    /// Parse a layout name (canonical keys and common aliases).
    pub fn from_key(s: &str) -> Option<KeyboardLayout> {
        match s.trim().to_ascii_lowercase().as_str() {
            "dubeolsik" | "2" | "2beolsik" => Some(KeyboardLayout::Dubeolsik),
            "sebeolsik-390" | "sebeolsik_390" | "390" | "3-90" | "39" => Some(KeyboardLayout::Sebeolsik390),
            "sebeolsik-final" | "sebeolsik_final" | "sebeolsik-391" | "391" | "3-91" | "3f" | "final" => {
                Some(KeyboardLayout::SebeolsikFinal)
            }
            "sebeolsik-yetgeul" | "sebeolsik_yetgeul" | "sebeolsik-393" | "393" | "3-93" | "3y" | "yetgeul" => {
                Some(KeyboardLayout::SebeolsikYetgeul)
            }
            _ => None,
        }
    }

    pub fn is_sebeolsik(self) -> bool {
        self != KeyboardLayout::Dubeolsik
    }

    pub fn is_yetgeul(self) -> bool {
        self == KeyboardLayout::SebeolsikYetgeul
    }
}

/// What a single ASCII key produces in a Sebeolsik layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MappedKey {
    /// Conjoining initial consonant (U+1100..=U+115F).
    Cho(char),
    /// Conjoining medial vowel (U+1161..=U+11A2).
    Jung(char),
    /// Conjoining final consonant (U+11A8..=U+11F9).
    Jong(char),
    /// Remapped digit or punctuation character (differs from the physical key).
    Literal(char),
}

/// High-level classification of a key for input sessions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyAction {
    /// Produces a Hangul jamo (stays in composition).
    Jamo,
    /// Produces a remapped literal character (differs from the raw ASCII key).
    Literal(char),
}

/// Look up what `c` produces in a Sebeolsik layout (or `None` for Dubeolsik /
/// unmapped / identity keys).
pub fn map_key(layout: KeyboardLayout, c: char) -> Option<MappedKey> {
    match layout {
        KeyboardLayout::Dubeolsik => None,
        KeyboardLayout::Sebeolsik390 => map_390(c),
        KeyboardLayout::SebeolsikFinal => map_final(c),
        KeyboardLayout::SebeolsikYetgeul => map_yetgeul(c),
    }
}

/// Classify `c` under `layout`: `Jamo` when it enters Hangul composition,
/// `Literal(ch)` when the layout remaps it to a different literal character,
/// or `None` when it passes through as itself.
pub fn key_action(layout: KeyboardLayout, c: char) -> Option<KeyAction> {
    match layout {
        KeyboardLayout::Dubeolsik => dubeolsik::key_to_jamo(c).map(|_| KeyAction::Jamo),
        _ => map_key(layout, c).map(|m| match m {
            MappedKey::Cho(_) | MappedKey::Jung(_) | MappedKey::Jong(_) => KeyAction::Jamo,
            MappedKey::Literal(lit) => KeyAction::Literal(lit),
        }),
    }
}

/// Compatibility (or displayable conjoining) character for a single conjoining
/// jamo, used for on-screen keycaps and lone jamo display.
pub fn display_jamo(c: char) -> char {
    if let Some(&(_, compat)) = old_jamo::COMPAT.iter().find(|r| r.0 == c) {
        return compat;
    }
    match c {
        '\u{11A8}' => 'ㄱ',
        '\u{11A9}' => 'ㄲ',
        '\u{11AA}' => 'ㄳ',
        '\u{11AB}' => 'ㄴ',
        '\u{11AC}' => 'ㄵ',
        '\u{11AD}' => 'ㄶ',
        '\u{11AE}' => 'ㄷ',
        '\u{11AF}' => 'ㄹ',
        '\u{11B0}' => 'ㄺ',
        '\u{11B1}' => 'ㄻ',
        '\u{11B2}' => 'ㄼ',
        '\u{11B3}' => 'ㄽ',
        '\u{11B4}' => 'ㄾ',
        '\u{11B5}' => 'ㄿ',
        '\u{11B6}' => 'ㅀ',
        '\u{11B7}' => 'ㅁ',
        '\u{11B8}' => 'ㅂ',
        '\u{11B9}' => 'ㅄ',
        '\u{11BA}' => 'ㅅ',
        '\u{11BB}' => 'ㅆ',
        '\u{11BC}' => 'ㅇ',
        '\u{11BD}' => 'ㅈ',
        '\u{11BE}' => 'ㅊ',
        '\u{11BF}' => 'ㅋ',
        '\u{11C0}' => 'ㅌ',
        '\u{11C1}' => 'ㅍ',
        '\u{11C2}' => 'ㅎ',
        '\u{11EB}' => 'ㅿ',
        '\u{11F0}' => 'ㆁ',
        '\u{11F9}' => 'ㆆ',
        _ => c,
    }
}

/// The label to draw on an on-screen keycap for `key` in `layout`, or `None`
/// if the key produces itself unchanged.
pub fn key_display(layout: KeyboardLayout, key: char) -> Option<char> {
    match layout {
        KeyboardLayout::Dubeolsik => dubeolsik::key_to_jamo(key),
        _ => map_key(layout, key).map(|m| match m {
            MappedKey::Cho(c) | MappedKey::Jung(c) | MappedKey::Jong(c) => display_jamo(c),
            MappedKey::Literal(c) => c,
        }),
    }
}

/// Canonical Sebeolsik 3-90 (`hangul-keyboard-39.xml.template`).
fn map_390(c: char) -> Option<MappedKey> {
    Some(match c {
        '!' => MappedKey::Jong('\u{11BD}'),  // ᆽ
        '\'' => MappedKey::Cho('\u{1110}'),  // ᄐ
        '/' => MappedKey::Jung('\u{1169}'),  // ᅩ
        '0' => MappedKey::Cho('\u{110F}'),   // ᄏ
        '1' => MappedKey::Jong('\u{11C2}'),  // ᇂ
        '2' => MappedKey::Jong('\u{11BB}'),  // ᆻ
        '3' => MappedKey::Jong('\u{11B8}'),  // ᆸ
        '4' => MappedKey::Jung('\u{116D}'),  // ᅭ
        '5' => MappedKey::Jung('\u{1172}'),  // ᅲ
        '6' => MappedKey::Jung('\u{1163}'),  // ᅣ
        '7' => MappedKey::Jung('\u{1168}'),  // ᅨ
        '8' => MappedKey::Jung('\u{1174}'),  // ᅴ
        '9' => MappedKey::Jung('\u{116E}'),  // ᅮ
        ';' => MappedKey::Cho('\u{1107}'),   // ᄇ
        '<' => MappedKey::Literal('2'),
        '>' => MappedKey::Literal('3'),
        'A' => MappedKey::Jong('\u{11AE}'),  // ᆮ
        'B' => MappedKey::Literal('!'),
        'C' => MappedKey::Jong('\u{11B1}'),  // ᆱ
        'D' => MappedKey::Jong('\u{11B0}'),  // ᆰ
        'E' => MappedKey::Jong('\u{11BF}'),  // ᆿ
        'F' => MappedKey::Jong('\u{11A9}'),  // ᆩ
        'G' => MappedKey::Literal('/'),
        'H' => MappedKey::Literal('\''),
        'I' => MappedKey::Literal('8'),
        'J' => MappedKey::Literal('4'),
        'K' => MappedKey::Literal('5'),
        'L' => MappedKey::Literal('6'),
        'M' => MappedKey::Literal('1'),
        'N' => MappedKey::Literal('0'),
        'O' => MappedKey::Literal('9'),
        'P' => MappedKey::Literal('>'),
        'Q' => MappedKey::Jong('\u{11C1}'),  // ᇁ
        'R' => MappedKey::Jung('\u{1164}'),  // ᅤ
        'S' => MappedKey::Jong('\u{11AD}'),  // ᆭ
        'T' => MappedKey::Literal(';'),
        'U' => MappedKey::Literal('7'),
        'V' => MappedKey::Jong('\u{11B6}'),  // ᆶ
        'W' => MappedKey::Jong('\u{11C0}'),  // ᇀ
        'X' => MappedKey::Jong('\u{11B9}'),  // ᆹ
        'Y' => MappedKey::Literal('<'),
        'Z' => MappedKey::Jong('\u{11BE}'),  // ᆾ
        'a' => MappedKey::Jong('\u{11BC}'),  // ᆼ
        'b' => MappedKey::Jung('\u{116E}'),  // ᅮ
        'c' => MappedKey::Jung('\u{1166}'),  // ᅦ
        'd' => MappedKey::Jung('\u{1175}'),  // ᅵ
        'e' => MappedKey::Jung('\u{1167}'),  // ᅧ
        'f' => MappedKey::Jung('\u{1161}'),  // ᅡ
        'g' => MappedKey::Jung('\u{1173}'),  // ᅳ
        'h' => MappedKey::Cho('\u{1102}'),   // ᄂ
        'i' => MappedKey::Cho('\u{1106}'),   // ᄆ
        'j' => MappedKey::Cho('\u{110B}'),   // ᄋ
        'k' => MappedKey::Cho('\u{1100}'),   // ᄀ
        'l' => MappedKey::Cho('\u{110C}'),   // ᄌ
        'm' => MappedKey::Cho('\u{1112}'),   // ᄒ
        'n' => MappedKey::Cho('\u{1109}'),   // ᄉ
        'o' => MappedKey::Cho('\u{110E}'),   // ᄎ
        'p' => MappedKey::Cho('\u{1111}'),   // ᄑ
        'q' => MappedKey::Jong('\u{11BA}'),  // ᆺ
        'r' => MappedKey::Jung('\u{1162}'),  // ᅢ
        's' => MappedKey::Jong('\u{11AB}'),  // ᆫ
        't' => MappedKey::Jung('\u{1165}'),  // ᅥ
        'u' => MappedKey::Cho('\u{1103}'),   // ᄃ
        'v' => MappedKey::Jung('\u{1169}'),  // ᅩ
        'w' => MappedKey::Jong('\u{11AF}'),  // ᆯ
        'x' => MappedKey::Jong('\u{11A8}'),  // ᆨ
        'y' => MappedKey::Cho('\u{1105}'),   // ᄅ
        'z' => MappedKey::Jong('\u{11B7}'),  // ᆷ
        _ => return None,
    })
}

/// Canonical Sebeolsik 3-91 / Final (`hangul-keyboard-3f.xml.template`).
fn map_final(c: char) -> Option<MappedKey> {
    Some(match c {
        '!' => MappedKey::Jong('\u{11A9}'),     // ᆩ
        '"' => MappedKey::Literal('\u{00B7}'),  // ·
        '#' => MappedKey::Jong('\u{11BD}'),     // ᆽ
        '$' => MappedKey::Jong('\u{11B5}'),     // ᆵ
        '%' => MappedKey::Jong('\u{11B4}'),     // ᆴ
        '&' => MappedKey::Literal('\u{201C}'),  // “
        '\'' => MappedKey::Cho('\u{1110}'),     // ᄐ
        '(' => MappedKey::Literal('\''),
        ')' => MappedKey::Literal('~'),
        '*' => MappedKey::Literal('\u{201D}'),  // ”
        '+' => MappedKey::Literal('+'),
        ',' => MappedKey::Literal(','),
        '-' => MappedKey::Literal(')'),
        '.' => MappedKey::Literal('.'),
        '/' => MappedKey::Jung('\u{1169}'),     // ᅩ
        '0' => MappedKey::Cho('\u{110F}'),      // ᄏ
        '1' => MappedKey::Jong('\u{11C2}'),     // ᇂ
        '2' => MappedKey::Jong('\u{11BB}'),     // ᆻ
        '3' => MappedKey::Jong('\u{11B8}'),     // ᆸ
        '4' => MappedKey::Jung('\u{116D}'),     // ᅭ
        '5' => MappedKey::Jung('\u{1172}'),     // ᅲ
        '6' => MappedKey::Jung('\u{1163}'),     // ᅣ
        '7' => MappedKey::Jung('\u{1168}'),     // ᅨ
        '8' => MappedKey::Jung('\u{1174}'),     // ᅴ
        '9' => MappedKey::Jung('\u{116E}'),     // ᅮ
        ':' => MappedKey::Literal('4'),
        ';' => MappedKey::Cho('\u{1107}'),      // ᄇ
        '<' => MappedKey::Literal(','),
        '=' => MappedKey::Literal('>'),
        '>' => MappedKey::Literal('.'),
        '?' => MappedKey::Literal('!'),
        '@' => MappedKey::Jong('\u{11B0}'),     // ᆰ
        'A' => MappedKey::Jong('\u{11AE}'),     // ᆮ
        'B' => MappedKey::Literal('?'),
        'C' => MappedKey::Jong('\u{11BF}'),     // ᆿ
        'D' => MappedKey::Jong('\u{11B2}'),     // ᆲ
        'E' => MappedKey::Jong('\u{11AC}'),     // ᆬ
        'F' => MappedKey::Jong('\u{11B1}'),     // ᆱ
        'G' => MappedKey::Jung('\u{1164}'),     // ᅤ
        'H' => MappedKey::Literal('0'),
        'I' => MappedKey::Literal('7'),
        'J' => MappedKey::Literal('1'),
        'K' => MappedKey::Literal('2'),
        'L' => MappedKey::Literal('3'),
        'M' => MappedKey::Literal('"'),
        'N' => MappedKey::Literal('-'),
        'O' => MappedKey::Literal('8'),
        'P' => MappedKey::Literal('9'),
        'Q' => MappedKey::Jong('\u{11C1}'),     // ᇁ
        'R' => MappedKey::Jong('\u{11B6}'),     // ᆶ
        'S' => MappedKey::Jong('\u{11AD}'),     // ᆭ
        'T' => MappedKey::Jong('\u{11B3}'),     // ᆳ
        'U' => MappedKey::Literal('6'),
        'V' => MappedKey::Jong('\u{11AA}'),     // ᆪ
        'W' => MappedKey::Jong('\u{11C0}'),     // ᇀ
        'X' => MappedKey::Jong('\u{11B9}'),     // ᆹ
        'Y' => MappedKey::Literal('5'),
        'Z' => MappedKey::Jong('\u{11BE}'),     // ᆾ
        '[' => MappedKey::Literal('('),
        '\\' => MappedKey::Literal(':'),
        ']' => MappedKey::Literal('<'),
        '^' => MappedKey::Literal('='),
        '_' => MappedKey::Literal(';'),
        '`' => MappedKey::Literal('*'),
        'a' => MappedKey::Jong('\u{11BC}'),     // ᆼ
        'b' => MappedKey::Jung('\u{116E}'),     // ᅮ
        'c' => MappedKey::Jung('\u{1166}'),     // ᅦ
        'd' => MappedKey::Jung('\u{1175}'),     // ᅵ
        'e' => MappedKey::Jung('\u{1167}'),     // ᅧ
        'f' => MappedKey::Jung('\u{1161}'),     // ᅡ
        'g' => MappedKey::Jung('\u{1173}'),     // ᅳ
        'h' => MappedKey::Cho('\u{1102}'),      // ᄂ
        'i' => MappedKey::Cho('\u{1106}'),      // ᄆ
        'j' => MappedKey::Cho('\u{110B}'),      // ᄋ
        'k' => MappedKey::Cho('\u{1100}'),      // ᄀ
        'l' => MappedKey::Cho('\u{110C}'),      // ᄌ
        'm' => MappedKey::Cho('\u{1112}'),      // ᄒ
        'n' => MappedKey::Cho('\u{1109}'),      // ᄉ
        'o' => MappedKey::Cho('\u{110E}'),      // ᄎ
        'p' => MappedKey::Cho('\u{1111}'),      // ᄑ
        'q' => MappedKey::Jong('\u{11BA}'),     // ᆺ
        'r' => MappedKey::Jung('\u{1162}'),     // ᅢ
        's' => MappedKey::Jong('\u{11AB}'),     // ᆫ
        't' => MappedKey::Jung('\u{1165}'),     // ᅥ
        'u' => MappedKey::Cho('\u{1103}'),      // ᄃ
        'v' => MappedKey::Jung('\u{1169}'),     // ᅩ
        'w' => MappedKey::Jong('\u{11AF}'),     // ᆯ
        'x' => MappedKey::Jong('\u{11A8}'),     // ᆨ
        'y' => MappedKey::Cho('\u{1105}'),      // ᄅ
        'z' => MappedKey::Jong('\u{11B7}'),     // ᆷ
        '{' => MappedKey::Literal('%'),
        '|' => MappedKey::Literal('\\'),
        '}' => MappedKey::Literal('/'),
        '~' => MappedKey::Literal('\u{203B}'),  // ※
        _ => return None,
    })
}

/// Canonical Sebeolsik 3-93 / Yetgeul (`hangul-keyboard-3y.xml.template`).
fn map_yetgeul(c: char) -> Option<MappedKey> {
    Some(match c {
        '!' => MappedKey::Jong('\u{11BD}'),     // ᆽ
        '\'' => MappedKey::Cho('\u{1110}'),     // ᄐ
        '/' => MappedKey::Jung('\u{1169}'),     // ᅩ
        '0' => MappedKey::Cho('\u{110F}'),      // ᄏ
        '1' => MappedKey::Jong('\u{11C2}'),     // ᇂ
        '2' => MappedKey::Jong('\u{11BB}'),     // ᆻ
        '3' => MappedKey::Jong('\u{11B8}'),     // ᆸ
        '4' => MappedKey::Jung('\u{116D}'),     // ᅭ
        '5' => MappedKey::Jung('\u{1172}'),     // ᅲ
        '6' => MappedKey::Jung('\u{1163}'),     // ᅣ
        '7' => MappedKey::Jung('\u{1168}'),     // ᅨ
        '8' => MappedKey::Jung('\u{1174}'),     // ᅴ
        '9' => MappedKey::Jung('\u{116E}'),     // ᅮ
        ';' => MappedKey::Cho('\u{1107}'),      // ᄇ
        '<' => MappedKey::Cho('\u{113C}'),      // ᄼ
        '>' => MappedKey::Cho('\u{113E}'),      // ᄾ
        '@' => MappedKey::Jong('\u{11EB}'),     // ᇫ (ㅿ)
        'A' => MappedKey::Jong('\u{11AE}'),     // ᆮ
        'B' => MappedKey::Literal('!'),
        'C' => MappedKey::Jong('\u{11B1}'),     // ᆱ
        'D' => MappedKey::Jong('\u{11B0}'),     // ᆰ
        'E' => MappedKey::Jong('\u{11BF}'),     // ᆿ
        'F' => MappedKey::Jong('\u{11A9}'),     // ᆩ
        'G' => MappedKey::Jung('\u{119E}'),     // ᆞ
        'H' => MappedKey::Literal('\''),
        'I' => MappedKey::Cho('\u{1154}'),      // ᅔ
        'J' => MappedKey::Cho('\u{114C}'),      // ᅌ (ㆁ)
        'K' => MappedKey::Cho('\u{114E}'),      // ᅎ
        'L' => MappedKey::Cho('\u{1150}'),      // ᅐ
        'M' => MappedKey::Cho('\u{1159}'),      // ᅙ (ㆆ)
        'N' => MappedKey::Cho('\u{1140}'),      // ᅀ (ㅿ)
        'O' => MappedKey::Cho('\u{1155}'),      // ᅕ
        'P' => MappedKey::Literal('>'),
        'Q' => MappedKey::Jong('\u{11C1}'),     // ᇁ
        'R' => MappedKey::Jung('\u{1164}'),     // ᅤ
        'S' => MappedKey::Jong('\u{11AD}'),     // ᆭ
        'T' => MappedKey::Literal(';'),
        'U' => MappedKey::Literal('\u{00B7}'),  // ·
        'V' => MappedKey::Jong('\u{11B6}'),     // ᆶ
        'W' => MappedKey::Jong('\u{11C0}'),     // ᇀ
        'X' => MappedKey::Jong('\u{11B9}'),     // ᆹ
        'Y' => MappedKey::Literal('<'),
        'Z' => MappedKey::Jong('\u{11BE}'),     // ᆾ
        '^' => MappedKey::Cho('\u{114C}'),      // ᅌ (ㆁ)
        '`' => MappedKey::Jong('\u{11F9}'),     // ᇹ (ㆆ)
        'a' => MappedKey::Jong('\u{11BC}'),     // ᆼ
        'b' => MappedKey::Jung('\u{116E}'),     // ᅮ
        'c' => MappedKey::Jung('\u{1166}'),     // ᅦ
        'd' => MappedKey::Jung('\u{1175}'),     // ᅵ
        'e' => MappedKey::Jung('\u{1167}'),     // ᅧ
        'f' => MappedKey::Jung('\u{1161}'),     // ᅡ
        'g' => MappedKey::Jung('\u{1173}'),     // ᅳ
        'h' => MappedKey::Cho('\u{1102}'),      // ᄂ
        'i' => MappedKey::Cho('\u{1106}'),      // ᄆ
        'j' => MappedKey::Cho('\u{110B}'),      // ᄋ
        'k' => MappedKey::Cho('\u{1100}'),      // ᄀ
        'l' => MappedKey::Cho('\u{110C}'),      // ᄌ
        'm' => MappedKey::Cho('\u{1112}'),      // ᄒ
        'n' => MappedKey::Cho('\u{1109}'),      // ᄉ
        'o' => MappedKey::Cho('\u{110E}'),      // ᄎ
        'p' => MappedKey::Cho('\u{1111}'),      // ᄑ
        'q' => MappedKey::Jong('\u{11BA}'),     // ᆺ
        'r' => MappedKey::Jung('\u{1162}'),     // ᅢ
        's' => MappedKey::Jong('\u{11AB}'),     // ᆫ
        't' => MappedKey::Jung('\u{1165}'),     // ᅥ
        'u' => MappedKey::Cho('\u{1103}'),      // ᄃ
        'v' => MappedKey::Jung('\u{1169}'),     // ᅩ
        'w' => MappedKey::Jong('\u{11AF}'),     // ᆯ
        'x' => MappedKey::Jong('\u{11A8}'),     // ᆨ
        'y' => MappedKey::Cho('\u{1105}'),      // ᄅ
        'z' => MappedKey::Jong('\u{11B7}'),     // ᆷ
        '~' => MappedKey::Jong('\u{11F0}'),     // ᇰ (ㆁ)
        _ => return None,
    })
}

/// Canonical `libhangul` full combination table (`hangul-combination-full.xml`),
/// sorted by `(first, second)` for binary search.
const COMBINATIONS_FULL: &[(char, char, char)] = &[
    ('\u{1100}', '\u{1100}', '\u{1101}'),
    ('\u{1100}', '\u{1103}', '\u{115A}'),
    ('\u{1102}', '\u{1100}', '\u{1113}'),
    ('\u{1102}', '\u{1102}', '\u{1114}'),
    ('\u{1102}', '\u{1103}', '\u{1115}'),
    ('\u{1102}', '\u{1107}', '\u{1116}'),
    ('\u{1102}', '\u{1109}', '\u{115B}'),
    ('\u{1102}', '\u{110C}', '\u{115C}'),
    ('\u{1102}', '\u{1112}', '\u{115D}'),
    ('\u{1103}', '\u{1100}', '\u{1117}'),
    ('\u{1103}', '\u{1103}', '\u{1104}'),
    ('\u{1103}', '\u{1105}', '\u{115E}'),
    ('\u{1103}', '\u{1106}', '\u{A960}'),
    ('\u{1103}', '\u{1107}', '\u{A961}'),
    ('\u{1103}', '\u{1109}', '\u{A962}'),
    ('\u{1103}', '\u{110C}', '\u{A963}'),
    ('\u{1105}', '\u{1100}', '\u{A964}'),
    ('\u{1105}', '\u{1101}', '\u{A965}'),
    ('\u{1105}', '\u{1102}', '\u{1118}'),
    ('\u{1105}', '\u{1103}', '\u{A966}'),
    ('\u{1105}', '\u{1104}', '\u{A967}'),
    ('\u{1105}', '\u{1105}', '\u{1119}'),
    ('\u{1105}', '\u{1106}', '\u{A968}'),
    ('\u{1105}', '\u{1107}', '\u{A969}'),
    ('\u{1105}', '\u{1108}', '\u{A96A}'),
    ('\u{1105}', '\u{1109}', '\u{A96C}'),
    ('\u{1105}', '\u{110B}', '\u{111B}'),
    ('\u{1105}', '\u{110C}', '\u{A96D}'),
    ('\u{1105}', '\u{110F}', '\u{A96E}'),
    ('\u{1105}', '\u{1112}', '\u{111A}'),
    ('\u{1105}', '\u{112B}', '\u{A96B}'),
    ('\u{1106}', '\u{1100}', '\u{A96F}'),
    ('\u{1106}', '\u{1103}', '\u{A970}'),
    ('\u{1106}', '\u{1107}', '\u{111C}'),
    ('\u{1106}', '\u{1109}', '\u{A971}'),
    ('\u{1106}', '\u{110B}', '\u{111D}'),
    ('\u{1107}', '\u{1100}', '\u{111E}'),
    ('\u{1107}', '\u{1102}', '\u{111F}'),
    ('\u{1107}', '\u{1103}', '\u{1120}'),
    ('\u{1107}', '\u{1107}', '\u{1108}'),
    ('\u{1107}', '\u{1109}', '\u{1121}'),
    ('\u{1107}', '\u{110A}', '\u{1125}'),
    ('\u{1107}', '\u{110B}', '\u{112B}'),
    ('\u{1107}', '\u{110C}', '\u{1127}'),
    ('\u{1107}', '\u{110E}', '\u{1128}'),
    ('\u{1107}', '\u{110F}', '\u{A973}'),
    ('\u{1107}', '\u{1110}', '\u{1129}'),
    ('\u{1107}', '\u{1111}', '\u{112A}'),
    ('\u{1107}', '\u{1112}', '\u{A974}'),
    ('\u{1107}', '\u{112B}', '\u{112C}'),
    ('\u{1107}', '\u{112D}', '\u{1122}'),
    ('\u{1107}', '\u{112F}', '\u{1123}'),
    ('\u{1107}', '\u{1132}', '\u{1124}'),
    ('\u{1107}', '\u{1136}', '\u{1126}'),
    ('\u{1107}', '\u{1139}', '\u{A972}'),
    ('\u{1108}', '\u{110B}', '\u{112C}'),
    ('\u{1109}', '\u{1100}', '\u{112D}'),
    ('\u{1109}', '\u{1102}', '\u{112E}'),
    ('\u{1109}', '\u{1103}', '\u{112F}'),
    ('\u{1109}', '\u{1105}', '\u{1130}'),
    ('\u{1109}', '\u{1106}', '\u{1131}'),
    ('\u{1109}', '\u{1107}', '\u{1132}'),
    ('\u{1109}', '\u{1109}', '\u{110A}'),
    ('\u{1109}', '\u{110A}', '\u{1134}'),
    ('\u{1109}', '\u{110B}', '\u{1135}'),
    ('\u{1109}', '\u{110C}', '\u{1136}'),
    ('\u{1109}', '\u{110E}', '\u{1137}'),
    ('\u{1109}', '\u{110F}', '\u{1138}'),
    ('\u{1109}', '\u{1110}', '\u{1139}'),
    ('\u{1109}', '\u{1111}', '\u{113A}'),
    ('\u{1109}', '\u{1112}', '\u{113B}'),
    ('\u{1109}', '\u{111E}', '\u{1133}'),
    ('\u{1109}', '\u{1132}', '\u{A975}'),
    ('\u{110A}', '\u{1107}', '\u{A975}'),
    ('\u{110A}', '\u{1109}', '\u{1134}'),
    ('\u{110B}', '\u{1100}', '\u{1141}'),
    ('\u{110B}', '\u{1103}', '\u{1142}'),
    ('\u{110B}', '\u{1105}', '\u{A976}'),
    ('\u{110B}', '\u{1106}', '\u{1143}'),
    ('\u{110B}', '\u{1107}', '\u{1144}'),
    ('\u{110B}', '\u{1109}', '\u{1145}'),
    ('\u{110B}', '\u{110B}', '\u{1147}'),
    ('\u{110B}', '\u{110C}', '\u{1148}'),
    ('\u{110B}', '\u{110E}', '\u{1149}'),
    ('\u{110B}', '\u{1110}', '\u{114A}'),
    ('\u{110B}', '\u{1111}', '\u{114B}'),
    ('\u{110B}', '\u{1112}', '\u{A977}'),
    ('\u{110B}', '\u{1140}', '\u{1146}'),
    ('\u{110C}', '\u{110B}', '\u{114D}'),
    ('\u{110C}', '\u{110C}', '\u{110D}'),
    ('\u{110D}', '\u{1112}', '\u{A978}'),
    ('\u{110E}', '\u{110F}', '\u{1152}'),
    ('\u{110E}', '\u{1112}', '\u{1153}'),
    ('\u{1110}', '\u{1110}', '\u{A979}'),
    ('\u{1111}', '\u{1107}', '\u{1156}'),
    ('\u{1111}', '\u{110B}', '\u{1157}'),
    ('\u{1111}', '\u{1112}', '\u{A97A}'),
    ('\u{1112}', '\u{1109}', '\u{A97B}'),
    ('\u{1112}', '\u{1112}', '\u{1158}'),
    ('\u{1121}', '\u{1100}', '\u{1122}'),
    ('\u{1121}', '\u{1103}', '\u{1123}'),
    ('\u{1121}', '\u{1107}', '\u{1124}'),
    ('\u{1121}', '\u{1109}', '\u{1125}'),
    ('\u{1121}', '\u{110C}', '\u{1126}'),
    ('\u{1121}', '\u{1110}', '\u{A972}'),
    ('\u{1132}', '\u{1100}', '\u{1133}'),
    ('\u{113C}', '\u{113C}', '\u{113D}'),
    ('\u{113E}', '\u{113E}', '\u{113F}'),
    ('\u{114E}', '\u{114E}', '\u{114F}'),
    ('\u{1150}', '\u{1150}', '\u{1151}'),
    ('\u{1159}', '\u{1159}', '\u{A97C}'),
    ('\u{1161}', '\u{1161}', '\u{119E}'),
    ('\u{1161}', '\u{1169}', '\u{1176}'),
    ('\u{1161}', '\u{116E}', '\u{1177}'),
    ('\u{1161}', '\u{1173}', '\u{11A3}'),
    ('\u{1161}', '\u{1175}', '\u{1162}'),
    ('\u{1163}', '\u{1169}', '\u{1178}'),
    ('\u{1163}', '\u{116D}', '\u{1179}'),
    ('\u{1163}', '\u{116E}', '\u{11A4}'),
    ('\u{1163}', '\u{1175}', '\u{1164}'),
    ('\u{1165}', '\u{1169}', '\u{117A}'),
    ('\u{1165}', '\u{116E}', '\u{117B}'),
    ('\u{1165}', '\u{1173}', '\u{117C}'),
    ('\u{1165}', '\u{1175}', '\u{1166}'),
    ('\u{1167}', '\u{1163}', '\u{11A5}'),
    ('\u{1167}', '\u{1169}', '\u{117D}'),
    ('\u{1167}', '\u{116E}', '\u{117E}'),
    ('\u{1167}', '\u{1175}', '\u{1168}'),
    ('\u{1169}', '\u{1161}', '\u{116A}'),
    ('\u{1169}', '\u{1162}', '\u{116B}'),
    ('\u{1169}', '\u{1163}', '\u{11A6}'),
    ('\u{1169}', '\u{1164}', '\u{11A7}'),
    ('\u{1169}', '\u{1165}', '\u{117F}'),
    ('\u{1169}', '\u{1166}', '\u{1180}'),
    ('\u{1169}', '\u{1167}', '\u{D7B0}'),
    ('\u{1169}', '\u{1168}', '\u{1181}'),
    ('\u{1169}', '\u{1169}', '\u{1182}'),
    ('\u{1169}', '\u{116E}', '\u{1183}'),
    ('\u{1169}', '\u{1175}', '\u{116C}'),
    ('\u{116A}', '\u{1175}', '\u{116B}'),
    ('\u{116D}', '\u{1161}', '\u{D7B2}'),
    ('\u{116D}', '\u{1162}', '\u{D7B3}'),
    ('\u{116D}', '\u{1163}', '\u{1184}'),
    ('\u{116D}', '\u{1164}', '\u{1185}'),
    ('\u{116D}', '\u{1165}', '\u{D7B4}'),
    ('\u{116D}', '\u{1167}', '\u{1186}'),
    ('\u{116D}', '\u{1169}', '\u{1187}'),
    ('\u{116D}', '\u{1175}', '\u{1188}'),
    ('\u{116E}', '\u{1161}', '\u{1189}'),
    ('\u{116E}', '\u{1162}', '\u{118A}'),
    ('\u{116E}', '\u{1165}', '\u{116F}'),
    ('\u{116E}', '\u{1166}', '\u{1170}'),
    ('\u{116E}', '\u{1167}', '\u{D7B5}'),
    ('\u{116E}', '\u{1168}', '\u{118C}'),
    ('\u{116E}', '\u{116E}', '\u{118D}'),
    ('\u{116E}', '\u{1175}', '\u{1171}'),
    ('\u{116E}', '\u{117C}', '\u{118B}'),
    ('\u{116E}', '\u{D7C4}', '\u{D7B6}'),
    ('\u{116F}', '\u{1173}', '\u{118B}'),
    ('\u{116F}', '\u{1175}', '\u{1170}'),
    ('\u{1171}', '\u{1175}', '\u{D7B6}'),
    ('\u{1172}', '\u{1161}', '\u{118E}'),
    ('\u{1172}', '\u{1162}', '\u{D7B7}'),
    ('\u{1172}', '\u{1165}', '\u{118F}'),
    ('\u{1172}', '\u{1166}', '\u{1190}'),
    ('\u{1172}', '\u{1167}', '\u{1191}'),
    ('\u{1172}', '\u{1168}', '\u{1192}'),
    ('\u{1172}', '\u{1169}', '\u{D7B8}'),
    ('\u{1172}', '\u{116E}', '\u{1193}'),
    ('\u{1172}', '\u{1175}', '\u{1194}'),
    ('\u{1173}', '\u{1161}', '\u{D7B9}'),
    ('\u{1173}', '\u{1165}', '\u{D7BA}'),
    ('\u{1173}', '\u{1166}', '\u{D7BB}'),
    ('\u{1173}', '\u{1169}', '\u{D7BC}'),
    ('\u{1173}', '\u{116E}', '\u{1195}'),
    ('\u{1173}', '\u{1173}', '\u{1196}'),
    ('\u{1173}', '\u{1175}', '\u{1174}'),
    ('\u{1174}', '\u{116E}', '\u{1197}'),
    ('\u{1175}', '\u{1161}', '\u{1198}'),
    ('\u{1175}', '\u{1163}', '\u{1199}'),
    ('\u{1175}', '\u{1164}', '\u{D7BE}'),
    ('\u{1175}', '\u{1167}', '\u{D7BF}'),
    ('\u{1175}', '\u{1168}', '\u{D7C0}'),
    ('\u{1175}', '\u{1169}', '\u{119A}'),
    ('\u{1175}', '\u{116D}', '\u{D7C2}'),
    ('\u{1175}', '\u{116E}', '\u{119B}'),
    ('\u{1175}', '\u{1172}', '\u{D7C3}'),
    ('\u{1175}', '\u{1173}', '\u{119C}'),
    ('\u{1175}', '\u{1175}', '\u{D7C4}'),
    ('\u{1175}', '\u{1178}', '\u{D7BD}'),
    ('\u{1175}', '\u{119E}', '\u{119D}'),
    ('\u{1182}', '\u{1175}', '\u{D7B1}'),
    ('\u{1199}', '\u{1169}', '\u{D7BD}'),
    ('\u{119A}', '\u{1175}', '\u{D7C1}'),
    ('\u{119E}', '\u{1161}', '\u{D7C5}'),
    ('\u{119E}', '\u{1165}', '\u{119F}'),
    ('\u{119E}', '\u{1166}', '\u{D7C6}'),
    ('\u{119E}', '\u{116E}', '\u{11A0}'),
    ('\u{119E}', '\u{1175}', '\u{11A1}'),
    ('\u{119E}', '\u{119E}', '\u{11A2}'),
    ('\u{11A8}', '\u{11A8}', '\u{11A9}'),
    ('\u{11A8}', '\u{11AB}', '\u{11FA}'),
    ('\u{11A8}', '\u{11AF}', '\u{11C3}'),
    ('\u{11A8}', '\u{11B8}', '\u{11FB}'),
    ('\u{11A8}', '\u{11BA}', '\u{11AA}'),
    ('\u{11A8}', '\u{11BE}', '\u{11FC}'),
    ('\u{11A8}', '\u{11BF}', '\u{11FD}'),
    ('\u{11A8}', '\u{11C2}', '\u{11FE}'),
    ('\u{11A8}', '\u{11E7}', '\u{11C4}'),
    ('\u{11AA}', '\u{11A8}', '\u{11C4}'),
    ('\u{11AB}', '\u{11A8}', '\u{11C5}'),
    ('\u{11AB}', '\u{11AB}', '\u{11FF}'),
    ('\u{11AB}', '\u{11AE}', '\u{11C6}'),
    ('\u{11AB}', '\u{11AF}', '\u{D7CB}'),
    ('\u{11AB}', '\u{11BA}', '\u{11C7}'),
    ('\u{11AB}', '\u{11BD}', '\u{11AC}'),
    ('\u{11AB}', '\u{11BE}', '\u{D7CC}'),
    ('\u{11AB}', '\u{11C0}', '\u{11C9}'),
    ('\u{11AB}', '\u{11C2}', '\u{11AD}'),
    ('\u{11AB}', '\u{11EB}', '\u{11C8}'),
    ('\u{11AE}', '\u{11A8}', '\u{11CA}'),
    ('\u{11AE}', '\u{11AE}', '\u{D7CD}'),
    ('\u{11AE}', '\u{11AF}', '\u{11CB}'),
    ('\u{11AE}', '\u{11B8}', '\u{D7CF}'),
    ('\u{11AE}', '\u{11BA}', '\u{D7D0}'),
    ('\u{11AE}', '\u{11BD}', '\u{D7D2}'),
    ('\u{11AE}', '\u{11BE}', '\u{D7D3}'),
    ('\u{11AE}', '\u{11C0}', '\u{D7D4}'),
    ('\u{11AE}', '\u{11E7}', '\u{D7D1}'),
    ('\u{11AE}', '\u{D7CF}', '\u{D7CE}'),
    ('\u{11AF}', '\u{11A8}', '\u{11B0}'),
    ('\u{11AF}', '\u{11A9}', '\u{D7D5}'),
    ('\u{11AF}', '\u{11AA}', '\u{11CC}'),
    ('\u{11AF}', '\u{11AB}', '\u{11CD}'),
    ('\u{11AF}', '\u{11AE}', '\u{11CE}'),
    ('\u{11AF}', '\u{11AF}', '\u{11D0}'),
    ('\u{11AF}', '\u{11B7}', '\u{11B1}'),
    ('\u{11AF}', '\u{11B8}', '\u{11B2}'),
    ('\u{11AF}', '\u{11B9}', '\u{11D3}'),
    ('\u{11AF}', '\u{11BA}', '\u{11B3}'),
    ('\u{11AF}', '\u{11BB}', '\u{11D6}'),
    ('\u{11AF}', '\u{11BC}', '\u{D7DD}'),
    ('\u{11AF}', '\u{11BF}', '\u{11D8}'),
    ('\u{11AF}', '\u{11C0}', '\u{11B4}'),
    ('\u{11AF}', '\u{11C1}', '\u{11B5}'),
    ('\u{11AF}', '\u{11C2}', '\u{11B6}'),
    ('\u{11AF}', '\u{11D8}', '\u{D7D7}'),
    ('\u{11AF}', '\u{11DA}', '\u{11D1}'),
    ('\u{11AF}', '\u{11DD}', '\u{11D2}'),
    ('\u{11AF}', '\u{11E1}', '\u{D7D8}'),
    ('\u{11AF}', '\u{11E4}', '\u{D7DA}'),
    ('\u{11AF}', '\u{11E5}', '\u{11D4}'),
    ('\u{11AF}', '\u{11E6}', '\u{11D5}'),
    ('\u{11AF}', '\u{11EB}', '\u{11D7}'),
    ('\u{11AF}', '\u{11F0}', '\u{D7DB}'),
    ('\u{11AF}', '\u{11F9}', '\u{11D9}'),
    ('\u{11AF}', '\u{11FE}', '\u{D7D6}'),
    ('\u{11AF}', '\u{D7E3}', '\u{D7D9}'),
    ('\u{11B0}', '\u{11A8}', '\u{D7D5}'),
    ('\u{11B0}', '\u{11BA}', '\u{11CC}'),
    ('\u{11B0}', '\u{11C2}', '\u{D7D6}'),
    ('\u{11B1}', '\u{11A8}', '\u{11D1}'),
    ('\u{11B1}', '\u{11BA}', '\u{11D2}'),
    ('\u{11B1}', '\u{11C2}', '\u{D7D8}'),
    ('\u{11B2}', '\u{11AE}', '\u{D7D9}'),
    ('\u{11B2}', '\u{11BA}', '\u{11D3}'),
    ('\u{11B2}', '\u{11BC}', '\u{11D5}'),
    ('\u{11B2}', '\u{11C1}', '\u{D7DA}'),
    ('\u{11B2}', '\u{11C2}', '\u{11D4}'),
    ('\u{11B3}', '\u{11BA}', '\u{11D6}'),
    ('\u{11B7}', '\u{11A8}', '\u{11DA}'),
    ('\u{11B7}', '\u{11AB}', '\u{D7DE}'),
    ('\u{11B7}', '\u{11AF}', '\u{11DB}'),
    ('\u{11B7}', '\u{11B7}', '\u{D7E0}'),
    ('\u{11B7}', '\u{11B8}', '\u{11DC}'),
    ('\u{11B7}', '\u{11B9}', '\u{D7E1}'),
    ('\u{11B7}', '\u{11BA}', '\u{11DD}'),
    ('\u{11B7}', '\u{11BB}', '\u{11DE}'),
    ('\u{11B7}', '\u{11BC}', '\u{11E2}'),
    ('\u{11B7}', '\u{11BD}', '\u{D7E2}'),
    ('\u{11B7}', '\u{11BE}', '\u{11E0}'),
    ('\u{11B7}', '\u{11C2}', '\u{11E1}'),
    ('\u{11B7}', '\u{11EB}', '\u{11DF}'),
    ('\u{11B7}', '\u{11FF}', '\u{D7DF}'),
    ('\u{11B8}', '\u{11AE}', '\u{D7E3}'),
    ('\u{11B8}', '\u{11AF}', '\u{11E3}'),
    ('\u{11B8}', '\u{11B5}', '\u{D7E4}'),
    ('\u{11B8}', '\u{11B7}', '\u{D7E5}'),
    ('\u{11B8}', '\u{11B8}', '\u{D7E6}'),
    ('\u{11B8}', '\u{11BA}', '\u{11B9}'),
    ('\u{11B8}', '\u{11BC}', '\u{11E6}'),
    ('\u{11B8}', '\u{11BD}', '\u{D7E8}'),
    ('\u{11B8}', '\u{11BE}', '\u{D7E9}'),
    ('\u{11B8}', '\u{11C1}', '\u{11E4}'),
    ('\u{11B8}', '\u{11C2}', '\u{11E5}'),
    ('\u{11B8}', '\u{11E8}', '\u{D7E7}'),
    ('\u{11B9}', '\u{11AE}', '\u{D7E7}'),
    ('\u{11BA}', '\u{11A8}', '\u{11E7}'),
    ('\u{11BA}', '\u{11AE}', '\u{11E8}'),
    ('\u{11BA}', '\u{11AF}', '\u{11E9}'),
    ('\u{11BA}', '\u{11B7}', '\u{D7EA}'),
    ('\u{11BA}', '\u{11B8}', '\u{11EA}'),
    ('\u{11BA}', '\u{11BA}', '\u{11BB}'),
    ('\u{11BA}', '\u{11BD}', '\u{D7EF}'),
    ('\u{11BA}', '\u{11BE}', '\u{D7F0}'),
    ('\u{11BA}', '\u{11C0}', '\u{D7F1}'),
    ('\u{11BA}', '\u{11C2}', '\u{D7F2}'),
    ('\u{11BA}', '\u{11E6}', '\u{D7EB}'),
    ('\u{11BA}', '\u{11E7}', '\u{D7EC}'),
    ('\u{11BA}', '\u{11E8}', '\u{D7ED}'),
    ('\u{11BA}', '\u{11EB}', '\u{D7EE}'),
    ('\u{11BB}', '\u{11A8}', '\u{D7EC}'),
    ('\u{11BB}', '\u{11AE}', '\u{D7ED}'),
    ('\u{11BD}', '\u{11B8}', '\u{D7F7}'),
    ('\u{11BD}', '\u{11BD}', '\u{D7F9}'),
    ('\u{11BD}', '\u{D7E6}', '\u{D7F8}'),
    ('\u{11C1}', '\u{11B8}', '\u{11F3}'),
    ('\u{11C1}', '\u{11BA}', '\u{D7FA}'),
    ('\u{11C1}', '\u{11BC}', '\u{11F4}'),
    ('\u{11C1}', '\u{11C0}', '\u{D7FB}'),
    ('\u{11C2}', '\u{11AB}', '\u{11F5}'),
    ('\u{11C2}', '\u{11AF}', '\u{11F6}'),
    ('\u{11C2}', '\u{11B7}', '\u{11F7}'),
    ('\u{11C2}', '\u{11B8}', '\u{11F8}'),
    ('\u{11CE}', '\u{11C2}', '\u{11CF}'),
    ('\u{11D0}', '\u{11BF}', '\u{D7D7}'),
    ('\u{11D9}', '\u{11C2}', '\u{D7DC}'),
    ('\u{11DC}', '\u{11BA}', '\u{D7E1}'),
    ('\u{11DD}', '\u{11BA}', '\u{11DE}'),
    ('\u{11E3}', '\u{11C1}', '\u{D7E4}'),
    ('\u{11EA}', '\u{11BC}', '\u{D7EB}'),
    ('\u{11EB}', '\u{11B8}', '\u{D7F3}'),
    ('\u{11EB}', '\u{11E6}', '\u{D7F4}'),
    ('\u{11EC}', '\u{11A8}', '\u{11ED}'),
    ('\u{11F0}', '\u{11A8}', '\u{11EC}'),
    ('\u{11F0}', '\u{11A9}', '\u{11ED}'),
    ('\u{11F0}', '\u{11B7}', '\u{D7F5}'),
    ('\u{11F0}', '\u{11BA}', '\u{11F1}'),
    ('\u{11F0}', '\u{11BF}', '\u{11EF}'),
    ('\u{11F0}', '\u{11C2}', '\u{D7F6}'),
    ('\u{11F0}', '\u{11EB}', '\u{11F2}'),
    ('\u{11F0}', '\u{11F0}', '\u{11EE}'),
    ('\u{A964}', '\u{1100}', '\u{A965}'),
    ('\u{A966}', '\u{1103}', '\u{A967}'),
    ('\u{A969}', '\u{1107}', '\u{A96A}'),
    ('\u{A969}', '\u{110B}', '\u{A96B}'),
    ('\u{D7C5}', '\u{1161}', '\u{11A2}'),
    ('\u{D7CD}', '\u{11B8}', '\u{D7CE}'),
    ('\u{D7D0}', '\u{11A8}', '\u{D7D1}'),
    ('\u{D7DE}', '\u{11AB}', '\u{D7DF}'),
    ('\u{D7F3}', '\u{11BC}', '\u{D7F4}'),
    ('\u{D7F7}', '\u{11B8}', '\u{D7F8}'),
];

/// Look up `(first, second)` in the canonical `libhangul` full combination table.
pub fn combine_yetgeul(first: char, second: char) -> Option<char> {
    COMBINATIONS_FULL
        .binary_search_by_key(&(first, second), |&(a, b, _)| (a, b))
        .ok()
        .map(|i| COMBINATIONS_FULL[i].2)
}

/// Sebeolsik (3-90, 3-91 Final, 3-93 Yetgeul) composition buffer implementing [`Composer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SebeolsikComposer {
    buf: String,
    old: bool,
    layout: KeyboardLayout,
    /// Byte end-offsets in `buf` of standalone Jongseong characters (so a
    /// following vowel does not merge with them, even after backspacing a later char).
    lone_jong_ends: Vec<usize>,
}

impl SebeolsikComposer {
    pub fn new(layout: KeyboardLayout) -> Self {
        SebeolsikComposer { buf: String::new(), old: false, layout, lone_jong_ends: Vec::new() }
    }

    pub fn from_text(layout: KeyboardLayout, text: &str) -> Self {
        SebeolsikComposer { buf: text.to_string(), old: false, layout, lone_jong_ends: Vec::new() }
    }

    pub fn layout(&self) -> KeyboardLayout {
        self.layout
    }

    fn is_lone_jong(&self) -> bool {
        !self.buf.is_empty() && self.lone_jong_ends.last() == Some(&self.buf.len())
    }

    fn prune_lone_jong(&mut self) {
        let len = self.buf.len();
        while self.lone_jong_ends.last().is_some_and(|&end| end > len) {
            self.lone_jong_ends.pop();
        }
    }

    fn set_tail_lone_jong(&mut self, is_lone: bool) {
        self.prune_lone_jong();
        let len = self.buf.len();
        if is_lone && len > 0 {
            if self.lone_jong_ends.last() != Some(&len) {
                self.lone_jong_ends.push(len);
            }
        } else if self.lone_jong_ends.last() == Some(&len) {
            self.lone_jong_ends.pop();
        }
    }

    fn combine_sebeolsik(&self, p: Part, cur: &str, next: &str) -> Option<String> {
        if self.layout.is_yetgeul() {
            if let (Some(a), Some(b)) = (jamo(p, cur), jamo(p, next)) {
                if let Some(res) = combine_yetgeul(a, b) {
                    if let Some(seq) = letters(p, res) {
                        return Some(seq.to_string());
                    }
                }
            }
        }
        let direct = format!("{cur}{next}");
        if self.allowed(p, &direct) {
            return Some(direct);
        }
        if matches!(p, Part::Cho | Part::Jong) {
            let doubled = match direct.as_str() {
                "ㄱㄱ" => Some("ㄲ"),
                "ㄷㄷ" => Some("ㄸ"),
                "ㅂㅂ" => Some("ㅃ"),
                "ㅅㅅ" => Some("ㅆ"),
                "ㅈㅈ" => Some("ㅉ"),
                "ㅂㅅㅅ" => Some("ㅂㅆ"),
                "ㅆㅅ" => Some("ㅅㅆ"),
                "ㅂㅂㅇ" => Some("ㅃㅇ"),
                _ => None,
            };
            if let Some(d) = doubled {
                if self.allowed(p, d) {
                    return Some(d.to_string());
                }
            }
        }
        if p == Part::Jung {
            let vowel = match (cur, next) {
                ("ㅗㅏ", "ㅣ") => Some("ㅗㅐ"),
                ("ㅜㅓ", "ㅣ") => Some("ㅜㅔ"),
                ("ㅏ", "ㅣ") if self.layout.is_yetgeul() => Some("ㅐ"),
                ("ㅓ", "ㅣ") if self.layout.is_yetgeul() => Some("ㅔ"),
                ("ㅑ", "ㅣ") if self.layout.is_yetgeul() => Some("ㅒ"),
                ("ㅕ", "ㅣ") if self.layout.is_yetgeul() => Some("ㅖ"),
                ("ㅏ", "ㅏ") if self.layout.is_yetgeul() => Some("ㆍ"),
                _ => None,
            };
            if let Some(v) = vowel {
                if self.allowed(p, v) {
                    return Some(v.to_string());
                }
            }
        }
        None
    }

    fn input_slot(&mut self, slot: Part, conjoining: char) {
        let Some(seq) = letters(slot, conjoining) else { return };
        let lone_of = |slot: Part, seq: &str| match slot {
            Part::Cho => Syl { l: seq.to_string(), ..Syl::default() },
            Part::Jung => Syl { v: seq.to_string(), ..Syl::default() },
            Part::Jong => Syl { t: seq.to_string(), ..Syl::default() },
        };
        let prev_was_lone_jong = self.is_lone_jong();
        let Some((at, mut s)) = open_syllable_with(&self.buf, prev_was_lone_jong) else {
            self.buf.push_str(&lone_of(slot, seq).render());
            self.set_tail_lone_jong(slot == Part::Jong);
            return;
        };
        self.buf.truncate(at);
        self.prune_lone_jong();
        let lone = lone_of(slot, seq);
        match slot {
            Part::Cho => {
                if !s.l.is_empty() && s.v.is_empty() && s.t.is_empty() {
                    if let Some(combined) = self.combine_sebeolsik(Part::Cho, &s.l, seq) {
                        s.l = combined;
                        self.buf.push_str(&s.render());
                        self.set_tail_lone_jong(false);
                        return;
                    }
                }
                self.buf.push_str(&s.render());
                if prev_was_lone_jong {
                    self.set_tail_lone_jong(true);
                }
                self.buf.push_str(&lone.render());
                self.set_tail_lone_jong(false);
            }
            Part::Jung => {
                if s.t.is_empty() {
                    if s.v.is_empty() && !s.l.is_empty() {
                        s.v = seq.to_string();
                        self.buf.push_str(&s.render());
                        self.set_tail_lone_jong(false);
                        return;
                    }
                    if !s.v.is_empty() {
                        if let Some(combined) = self.combine_sebeolsik(Part::Jung, &s.v, seq) {
                            s.v = combined;
                            self.buf.push_str(&s.render());
                            self.set_tail_lone_jong(false);
                            return;
                        }
                    }
                }
                self.buf.push_str(&s.render());
                if prev_was_lone_jong {
                    self.set_tail_lone_jong(true);
                }
                self.buf.push_str(&lone.render());
                self.set_tail_lone_jong(false);
            }
            Part::Jong => {
                if !s.l.is_empty() && !s.v.is_empty() {
                    if s.t.is_empty() {
                        s.t = seq.to_string();
                        self.buf.push_str(&s.render());
                        self.set_tail_lone_jong(false);
                        return;
                    }
                    if let Some(combined) = self.combine_sebeolsik(Part::Jong, &s.t, seq) {
                        s.t = combined;
                        self.buf.push_str(&s.render());
                        self.set_tail_lone_jong(false);
                        return;
                    }
                } else if s.l.is_empty() && s.v.is_empty() && !s.t.is_empty() {
                    if let Some(combined) = self.combine_sebeolsik(Part::Jong, &s.t, seq) {
                        s.t = combined;
                        self.buf.push_str(&s.render());
                        self.set_tail_lone_jong(true);
                        return;
                    }
                }
                self.buf.push_str(&s.render());
                if prev_was_lone_jong {
                    self.set_tail_lone_jong(true);
                }
                self.buf.push_str(&lone.render());
                self.set_tail_lone_jong(true);
            }
        }
    }
}

impl Composer for SebeolsikComposer {
    fn set_old(&mut self, old: bool) {
        self.old = old;
    }

    fn old(&self) -> bool {
        self.old
    }

    fn text(&self) -> &str {
        &self.buf
    }

    fn set_text(&mut self, text: &str) {
        self.buf = text.to_string();
        self.lone_jong_ends.clear();
    }

    fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    fn clear(&mut self) {
        self.buf.clear();
        self.lone_jong_ends.clear();
    }

    fn take(&mut self) -> String {
        self.lone_jong_ends.clear();
        std::mem::take(&mut self.buf)
    }

    fn push_literal(&mut self, c: char) {
        self.buf.push(c);
    }

    fn input(&mut self, key: char) -> bool {
        match map_key(self.layout, key) {
            Some(MappedKey::Cho(c)) => {
                self.input_slot(Part::Cho, c);
                true
            }
            Some(MappedKey::Jung(c)) => {
                self.input_slot(Part::Jung, c);
                true
            }
            Some(MappedKey::Jong(c)) => {
                self.input_slot(Part::Jong, c);
                true
            }
            _ => false,
        }
    }

    fn input_letter(&mut self, compat: char) -> bool {
        let Some(c) = old_jamo::COMPAT.iter().find(|r| r.1 == compat).map(|r| r.0) else {
            return false;
        };
        if letters(Part::Cho, c).is_some() {
            self.input_slot(Part::Cho, c);
            return true;
        }
        if letters(Part::Jung, c).is_some() {
            self.input_slot(Part::Jung, c);
            return true;
        }
        if letters(Part::Jong, c).is_some() {
            self.input_slot(Part::Jong, c);
            return true;
        }
        false
    }

    fn allowed(&self, p: Part, seq: &str) -> bool {
        let allow_old = self.old || self.layout.is_yetgeul();
        jamo(p, seq).is_some()
            && (allow_old || modern(p, seq).is_some() || seq.chars().any(|c| !MODERN_LETTERS.contains(c)))
    }

    fn input_jamo(&mut self, j: char) {
        if letters(Part::Cho, j).is_some() {
            self.input_slot(Part::Cho, j);
        } else if letters(Part::Jung, j).is_some() {
            self.input_slot(Part::Jung, j);
        } else if letters(Part::Jong, j).is_some() {
            self.input_slot(Part::Jong, j);
        }
    }

    fn backspace(&mut self) -> bool {
        let Some((at, mut s)) = open_syllable_with(&self.buf, self.is_lone_jong()) else {
            let popped = self.buf.pop().is_some();
            self.prune_lone_jong();
            return popped;
        };
        self.buf.truncate(at);
        self.prune_lone_jong();
        let (is_cho, part) = if !s.t.is_empty() {
            (false, &mut s.t)
        } else if !s.v.is_empty() {
            (false, &mut s.v)
        } else {
            (true, &mut s.l)
        };
        let split = match part.chars().last() {
            Some('ㄲ') => Some('ㄱ'),
            Some('ㄸ') if is_cho => Some('ㄷ'),
            Some('ㅃ') if is_cho => Some('ㅂ'),
            Some('ㅆ') => Some('ㅅ'),
            Some('ㅉ') if is_cho => Some('ㅈ'),
            _ => None,
        };
        part.pop();
        if let Some(base) = split {
            part.push(base);
        }
        if !s.l.is_empty() || !s.v.is_empty() {
            self.buf.push_str(&s.render());
            self.set_tail_lone_jong(false);
        } else if !s.t.is_empty() {
            self.buf.push_str(&s.render());
            self.set_tail_lone_jong(true);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::composer::{Composer, HangulComposer};

    fn type_layout(layout: KeyboardLayout, keys: &str, old: bool) -> String {
        let mut c = HangulComposer::new(layout);
        c.set_old(old);
        for k in keys.chars() {
            match c.key_action(k) {
                Some(KeyAction::Jamo) => assert!(c.input(k), "expected jamo for {k:?}"),
                Some(KeyAction::Literal(lit)) => c.push_literal(lit),
                None => c.push_literal(k),
            }
        }
        c.text().to_string()
    }

    #[test]
    fn layout_keys_and_aliases() {
        for (l, k) in [
            (KeyboardLayout::Dubeolsik, "dubeolsik"),
            (KeyboardLayout::Sebeolsik390, "sebeolsik-390"),
            (KeyboardLayout::SebeolsikFinal, "sebeolsik-final"),
            (KeyboardLayout::SebeolsikYetgeul, "sebeolsik-yetgeul"),
        ] {
            assert_eq!(l.key(), k);
            assert_eq!(KeyboardLayout::from_key(k), Some(l));
        }
        assert_eq!(KeyboardLayout::from_key("3-90"), Some(KeyboardLayout::Sebeolsik390));
        assert_eq!(KeyboardLayout::from_key("3-91"), Some(KeyboardLayout::SebeolsikFinal));
        assert_eq!(KeyboardLayout::from_key("3-93"), Some(KeyboardLayout::SebeolsikYetgeul));
        assert_eq!(KeyboardLayout::from_key("unknown"), None);
    }

    #[test]
    fn modern_syllables_across_all_three_sebeolsik_layouts() {
        for layout in [
            KeyboardLayout::Sebeolsik390,
            KeyboardLayout::SebeolsikFinal,
            KeyboardLayout::SebeolsikYetgeul,
        ] {
            assert_eq!(type_layout(layout, "mfskgw", false), "한글");
            assert_eq!(type_layout(layout, ";f'f0f", false), "바타카");
            assert_eq!(type_layout(layout, "k/fkvf", false), "과과");
            assert_eq!(type_layout(layout, "k9tkbt", false), "궈궈");
            assert_eq!(type_layout(layout, "k8", false), "긔");
            assert_eq!(type_layout(layout, "jfshe", false), "안녀");
            assert_eq!(type_layout(layout, "jfshea", false), "안녕");
            // Double initials and double finals
            assert_eq!(type_layout(layout, "kkfuuf;;fnnfllf", false), "까따빠싸짜");
            assert_eq!(type_layout(layout, "kfxxkfqqkf2", false), "갂갔갔");
            // Compound codas by sequence and by Shift key
            assert_eq!(type_layout(layout, "kf3qkfX", false), "값값");
            assert_eq!(type_layout(layout, "kfwx", false), "갉");
            // No coda migration (도깨비불 없음)
            assert_eq!(type_layout(layout, "kfxf", false), "각ㅏ");
        }
    }

    #[test]
    fn lone_jongseong_does_not_merge_with_following_vowel() {
        for layout in [
            KeyboardLayout::Sebeolsik390,
            KeyboardLayout::SebeolsikFinal,
            KeyboardLayout::SebeolsikYetgeul,
        ] {
            assert_eq!(type_layout(layout, "x", false), "ㄱ");
            assert_eq!(type_layout(layout, "xq", false), "ㄳ");
            assert_eq!(type_layout(layout, "xf", false), "ㄱㅏ");
            assert_eq!(type_layout(layout, "xkf", false), "ㄱ가");
        }
    }

    #[test]
    fn layout_390_specific_finals_digits_and_punctuation() {
        assert_eq!(type_layout(KeyboardLayout::Sebeolsik390, "NM<>JKLUIO", false), "0123456789");
        assert_eq!(type_layout(KeyboardLayout::Sebeolsik390, "BGHTYP", false), "!/';<>");
        assert_eq!(type_layout(KeyboardLayout::Sebeolsik390, "kfFkfDkfCkfVkf!kR", false), "갂갉갊갏갖걔");
    }

    #[test]
    fn layout_391_final_specific_finals_digits_and_punctuation() {
        assert_eq!(type_layout(KeyboardLayout::SebeolsikFinal, "HJKL:YUIOP", false), "0123456789");
        assert_eq!(type_layout(KeyboardLayout::SebeolsikFinal, "~&*\"[-]=", false), "※“”·()<>");
        assert_eq!(type_layout(KeyboardLayout::SebeolsikFinal, "kf!kf@kf#kf$kf%kfEkfDkfTkfVkG", false), "갂갉갖갎갍갅갋갌갃걔");
    }

    #[test]
    fn layout_393_yetgeul_old_hangul_and_clusters() {
        let y = KeyboardLayout::SebeolsikYetgeul;
        assert_eq!(type_layout(y, "mG", false), "\u{1112}\u{119E}"); // ᄒᆞ
        assert_eq!(type_layout(y, "mGs", false), "\u{1112}\u{119E}\u{11AB}"); // ᄒᆞᆫ
        assert_eq!(type_layout(y, "mGd", false), "\u{1112}\u{11A1}"); // ᄒᆡ
        assert_eq!(type_layout(y, "kGG", false), "\u{1100}\u{11A2}"); // ᄀᆢ
        assert_eq!(type_layout(y, "Nf", false), "\u{1140}\u{1161}"); // ᅀᅡ
        assert_eq!(type_layout(y, "Jf", false), "\u{114C}\u{1161}"); // ᅌᅡ
        assert_eq!(type_layout(y, "Mf", false), "\u{1159}\u{1161}"); // ᅙᅡ
        assert_eq!(type_layout(y, "kf~", false), "\u{1100}\u{1161}\u{11F0}"); // 가ᇰ
        assert_eq!(type_layout(y, "kf@", false), "\u{1100}\u{1161}\u{11EB}"); // 가ᇫ
        assert_eq!(type_layout(y, "kf`", false), "\u{1100}\u{1161}\u{11F9}"); // 가ᇹ
        assert_eq!(type_layout(y, "<f>fKfLfIfOf", false), "\u{113C}\u{1161}\u{113E}\u{1161}\u{114E}\u{1161}\u{1150}\u{1161}\u{1154}\u{1161}\u{1155}\u{1161}");
        // Old clusters are always active in 3-93 without needing set_old(true).
        assert_eq!(type_layout(y, "nk9z", false), "\u{112D}\u{116E}\u{11B7}"); // ᄭᅮᆷ
        assert_eq!(type_layout(y, ";jf", false), "\u{112B}\u{1161}"); // ᄫᅡ
        assert_eq!(type_layout(y, "mm", false), "ㆅ");
        assert_eq!(type_layout(y, "U", false), "·");
    }

    #[test]
    fn old_clusters_toggle_in_390_and_391() {
        for layout in [KeyboardLayout::Sebeolsik390, KeyboardLayout::SebeolsikFinal] {
            assert_eq!(type_layout(layout, "nkf", false), "ㅅ가");
            assert_eq!(type_layout(layout, "nkf", true), "\u{112D}\u{1161}");
            assert_eq!(type_layout(layout, ";jf", true), "\u{112B}\u{1161}");
        }
    }

    #[test]
    fn sebeolsik_jamo_level_backspace() {
        let mut c = HangulComposer::new(KeyboardLayout::Sebeolsik390);
        for k in "kkfxx".chars() {
            assert!(c.input(k));
        }
        assert_eq!(c.text(), "깎");
        assert!(c.backspace());
        assert_eq!(c.text(), "깍");
        assert!(c.backspace());
        assert_eq!(c.text(), "까");
        assert!(c.backspace());
        assert_eq!(c.text(), "ㄲ");
        assert!(c.backspace());
        assert_eq!(c.text(), "ㄱ");
        assert!(c.backspace());
        assert_eq!(c.text(), "");
        assert!(!c.backspace());

        // Compound coda and lone jongseong backspace
        for k in "kfX".chars() {
            assert!(c.input(k));
        }
        assert_eq!(c.text(), "값");
        assert!(c.backspace());
        assert_eq!(c.text(), "갑");
        assert!(c.backspace());
        assert_eq!(c.text(), "가");

        c.clear();
        for k in "xq".chars() {
            assert!(c.input(k));
        }
        assert_eq!(c.text(), "ㄳ");
        assert!(c.backspace());
        assert_eq!(c.text(), "ㄱ");
        // Still tracked as lone jongseong, so a vowel does not merge into 가
        assert!(c.input('f'));
        assert_eq!(c.text(), "ㄱㅏ");
    }

    #[test]
    fn codex_regressions_lone_jong_reapply_backspace_and_yetgeul_combos() {
        // 1. Reapplying the same layout preserves lone_jong state.
        let mut c = HangulComposer::new(KeyboardLayout::Sebeolsik390);
        assert!(c.input('x'));
        c.set_layout(KeyboardLayout::Sebeolsik390);
        assert!(c.input('f'));
        assert_eq!(c.text(), "ㄱㅏ");

        // 2. Backspace after lone_jong + vowel or lone_jong + cho restores lone_jong role.
        c.clear();
        assert!(c.input('x'));
        assert!(c.input('f'));
        assert_eq!(c.text(), "ㄱㅏ");
        assert!(c.backspace());
        assert_eq!(c.text(), "ㄱ");
        assert!(c.input('f'));
        assert_eq!(c.text(), "ㄱㅏ");

        c.clear();
        assert!(c.input('x'));
        assert!(c.input('k'));
        assert_eq!(c.text(), "ㄱㄱ");
        assert!(c.backspace());
        assert_eq!(c.text(), "ㄱ");
        assert!(c.input('f'));
        assert_eq!(c.text(), "ㄱㅏ");

        // 3. Canonical libhangul Yetgeul combinations: kf~x -> 가ᇬ, kfDx -> 가ퟕ, kfwF -> 가ퟕ.
        let y = KeyboardLayout::SebeolsikYetgeul;
        assert_eq!(type_layout(y, "kf~x", false), "\u{1100}\u{1161}\u{11EC}");
        assert_eq!(type_layout(y, "kfDx", false), "\u{1100}\u{1161}\u{D7D5}");
        assert_eq!(type_layout(y, "kfwF", false), "\u{1100}\u{1161}\u{D7D5}");

        // 4. Backspace inside old cluster splits trailing doubled consonant (ㄹㄲ -> ㄹㄱ -> ㄹ).
        let mut c = HangulComposer::new(y);
        for k in "kfwF".chars() {
            assert!(c.input(k));
        }
        assert_eq!(c.text(), "\u{1100}\u{1161}\u{D7D5}");
        assert!(c.backspace());
        assert_eq!(c.text(), "갉");
        assert!(c.backspace());
        assert_eq!(c.text(), "갈");
    }
}
