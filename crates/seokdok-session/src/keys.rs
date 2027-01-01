//! Platform-independent key vocabulary of the input method. The Windows key
//! event sink translates virtual-key codes into [`Key`]; the session state
//! machine only sees this type.

/// Virtual-key codes the key event sink cares about (winuser.h values).
pub mod vk {
    pub const BACK: u16 = 0x08;
    pub const TAB: u16 = 0x09;
    pub const RETURN: u16 = 0x0D;
    pub const HANGUL: u16 = 0x15;
    pub const HANJA: u16 = 0x19;
    pub const ESCAPE: u16 = 0x1B;
    pub const SPACE: u16 = 0x20;
    pub const PRIOR: u16 = 0x21;
    pub const NEXT: u16 = 0x22;
    pub const END: u16 = 0x23;
    pub const HOME: u16 = 0x24;
    pub const LEFT: u16 = 0x25;
    pub const UP: u16 = 0x26;
    pub const RIGHT: u16 = 0x27;
    pub const DOWN: u16 = 0x28;
    pub const DELETE: u16 = 0x2E;
    pub const F1: u16 = 0x70;
    pub const F7: u16 = 0x76;
    pub const F24: u16 = 0x87;
    pub const LWIN: u16 = 0x5B;
    pub const RWIN: u16 = 0x5C;
    pub const SHIFT: u16 = 0x10;
    pub const CONTROL: u16 = 0x11;
    pub const MENU: u16 = 0x12;
    pub const IME_ON: u16 = 0x16;
    pub const IME_OFF: u16 = 0x1A;
    pub const CONVERT: u16 = 0x1C;
    pub const NONCONVERT: u16 = 0x1D;
    pub const LSHIFT: u16 = 0xA0;
    pub const RSHIFT: u16 = 0xA1;
    pub const LCONTROL: u16 = 0xA2;
    pub const RCONTROL: u16 = 0xA3;
    pub const LMENU: u16 = 0xA4;
    pub const RMENU: u16 = 0xA5;
    /// カタカナ/ひらがな on a Japanese layout.
    pub const OEM_COPY: u16 = 0xF2;
    /// 半角/全角 on a Japanese layout, one code for each state.
    pub const OEM_AUTO: u16 = 0xF3;
    pub const OEM_ENLW: u16 = 0xF4;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// A letter key. `ch` is the lowercase ASCII letter; Caps Lock is ignored.
    Letter { ch: char, shift: bool },
    /// Any other printable ASCII character except space (digits, punctuation)
    /// whose logical character matches its physical US-ANSI position (or when
    /// physical scan information is unavailable).
    Printable(char),
    /// A non-letter key on the main typing block whose physical US-ANSI
    /// position (`physical`) differs from the active OS layout's character
    /// (`logical`, which is `None` when the OS layout assigns no character,
    /// such as Shift+0 on JIS).
    ///
    /// Positional layouts (Sebeolsik) look up `physical`; Dubeolsik, unmapped
    /// pass-through literals, and candidate selection (`1`–`9`) use `logical`.
    Physical { logical: Option<char>, physical: char },
    Space { shift: bool },
    Enter,
    Esc,
    Backspace,
    Tab { shift: bool },
    Left { shift: bool },
    Right { shift: bool },
    Up,
    Down,
    PageUp,
    PageDown,
    /// Convert the composition: a key from `convert` in `[input.keys]`.
    Convert,
    /// Korean ↔ Latin.
    HangulToggle,
    /// To Latin; quiet when already there.
    ToLatin,
    /// From Latin back to Korean; quiet when already Korean.
    ToKorean,
    /// To 釋讀 mode at the next script: 釋讀 → 國漢文混用 → 韓㐎 專用 → 釋讀.
    /// [`crate::script_cycle`] writes the setting and hands this to the session.
    CycleScript,
    /// To 釋讀.
    ToSeokdok,
    /// To 한글.
    ToHangul,
    /// Another editing or navigation key (Home, End, Delete, ...).
    Other,
}

impl Key {
    /// Does this key switch modes?
    pub fn switches_mode(self) -> bool {
        matches!(self, Key::HangulToggle | Key::ToLatin | Key::ToKorean | Key::CycleScript | Key::ToSeokdok | Key::ToHangul)
    }

    /// Whether this key carries character input (letter, printable, or physical symbol/digit).
    pub fn is_char_input(self) -> bool {
        matches!(self, Key::Letter { .. } | Key::Printable(_) | Key::Physical { .. })
    }

    /// The character that selects a jamo in the 두벌식 layout.
    pub fn jamo_key(self) -> Option<char> {
        match self {
            Key::Letter { ch, shift } => Some(if shift { ch.to_ascii_uppercase() } else { ch }),
            _ => None,
        }
    }

    /// The logical ASCII character produced by the active OS keyboard layout
    /// (letter with Shift, or printable symbol/digit).
    pub fn logical_char(self) -> Option<char> {
        match self {
            Key::Letter { ch, shift } => Some(if shift { ch.to_ascii_uppercase() } else { ch }),
            Key::Printable(c) => Some(c),
            Key::Physical { logical, .. } => logical,
            _ => None,
        }
    }

    /// The ASCII character at this key's physical US-ANSI position (used by
    /// positional layouts such as Sebeolsik).
    pub fn positional_char(self) -> Option<char> {
        match self {
            Key::Letter { ch, shift } => Some(if shift { ch.to_ascii_uppercase() } else { ch }),
            Key::Printable(c) => Some(c),
            Key::Physical { physical, .. } => Some(physical),
            _ => None,
        }
    }

    /// The ASCII character this key types (letter with Shift, or printable symbol/digit).
    pub fn char_key(self) -> Option<char> {
        self.logical_char()
    }

    /// Candidate-selection digit (`'1'..='9'`) from the logical character.
    pub fn digit_pick(self) -> Option<char> {
        match self {
            Key::Printable(c @ '1'..='9') | Key::Physical { logical: Some(c @ '1'..='9'), .. } => Some(c),
            _ => None,
        }
    }

    /// Map a PC AT Set 1 hardware scan code (main typing block, non-extended)
    /// and Shift state to its physical US-ANSI non-letter character.
    ///
    /// Covers all 21 main-block digit and punctuation keys used by Sebeolsik
    /// layouts without touching letters, numpad, or JIS-only extra keys.
    pub fn us_ansi_from_scan(scan: u8, shift: bool) -> Option<char> {
        let (unshifted, shifted) = match scan {
            0x29 => ('`', '~'),
            0x02 => ('1', '!'),
            0x03 => ('2', '@'),
            0x04 => ('3', '#'),
            0x05 => ('4', '$'),
            0x06 => ('5', '%'),
            0x07 => ('6', '^'),
            0x08 => ('7', '&'),
            0x09 => ('8', '*'),
            0x0A => ('9', '('),
            0x0B => ('0', ')'),
            0x0C => ('-', '_'),
            0x0D => ('=', '+'),
            0x1A => ('[', '{'),
            0x1B => (']', '}'),
            0x2B => ('\\', '|'),
            0x27 => (';', ':'),
            0x28 => ('\'', '"'),
            0x33 => (',', '<'),
            0x34 => ('.', '>'),
            0x35 => ('/', '?'),
            _ => return None,
        };
        Some(if shift { shifted } else { unshifted })
    }

    /// Classify a virtual key that is not a letter. `printable` is the
    /// character the keyboard layout produces for it, if any.
    pub fn from_vk(vk: u16, shift: bool, printable: Option<char>) -> Option<Key> {
        Self::from_vk_with_scan(vk, 0, false, shift, printable)
    }

    /// Classify a Windows virtual key together with its Set 1 hardware scan
    /// code and extended-key flag.
    ///
    /// When the physical US-ANSI position differs from `printable` (for
    /// example on a JIS 106/109 keyboard), returns [`Key::Physical`] carrying
    /// both the OS logical character and the US-ANSI positional character so
    /// Sebeolsik maps by physical position while Dubeolsik and unmapped
    /// pass-through literals preserve the OS layout.
    pub fn from_vk_with_scan(
        vk: u16,
        scan: u8,
        extended: bool,
        shift: bool,
        printable: Option<char>,
    ) -> Option<Key> {
        Some(match vk {
            0x41..=0x5A => Key::Letter { ch: (b'a' + (vk - 0x41) as u8) as char, shift },
            vk::SPACE => Key::Space { shift },
            vk::RETURN => Key::Enter,
            vk::ESCAPE => Key::Esc,
            vk::BACK => Key::Backspace,
            vk::TAB => Key::Tab { shift },
            vk::LEFT => Key::Left { shift },
            vk::RIGHT => Key::Right { shift },
            vk::UP => Key::Up,
            vk::DOWN => Key::Down,
            vk::PRIOR => Key::PageUp,
            vk::NEXT => Key::PageDown,
            vk::END | vk::HOME | vk::DELETE => Key::Other,
            vk::HANGUL
            | vk::HANJA
            | vk::IME_ON
            | vk::IME_OFF
            | vk::CONVERT
            | vk::NONCONVERT
            | vk::OEM_COPY
            | vk::OEM_AUTO
            | vk::OEM_ENLW => return None,
            _ => {
                let logical = printable.filter(|c| c.is_ascii_graphic());
                let main_block_vk = matches!(vk, 0x30..=0x39 | 0xBA..=0xC0 | 0xDB..=0xDF | 0xE2);
                if main_block_vk && !extended && scan != 0 {
                    if let Some(physical) = Self::us_ansi_from_scan(scan, shift) {
                        return Some(if logical == Some(physical) {
                            Key::Printable(physical)
                        } else {
                            Key::Physical { logical, physical }
                        });
                    }
                }
                match logical {
                    Some(c) => Key::Printable(c),
                    None => return None,
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_and_shift() {
        let k = Key::from_vk(0x52, true, Some('R')).unwrap();
        assert_eq!(k, Key::Letter { ch: 'r', shift: true });
        assert_eq!(k.jamo_key(), Some('R'));
        assert_eq!(Key::from_vk(0x52, false, Some('r')).unwrap().jamo_key(), Some('r'));
    }

    #[test]
    fn named_keys() {
        assert_eq!(Key::from_vk(vk::RETURN, false, None), Some(Key::Enter));
        assert_eq!(Key::from_vk(vk::SPACE, true, Some(' ')), Some(Key::Space { shift: true }));
        // Mode keys go by the lists in `mode_keys`.
        assert_eq!(Key::from_vk(vk::F7, false, None), None);
        assert_eq!(Key::from_vk(vk::HANJA, false, None), None);
        assert_eq!(Key::from_vk(vk::HANGUL, false, None), None);
    }

    #[test]
    fn printable_and_unknown() {
        assert_eq!(Key::from_vk(0x31, false, Some('1')), Some(Key::Printable('1')));
        assert_eq!(Key::from_vk(0xBC, false, Some(',')), Some(Key::Printable(',')));
        assert_eq!(Key::from_vk(0x70, false, None), None);
    }

    #[test]
    fn scan_normalization_us_and_jis_pairs() {
        // US Shift+2 (scan 0x03) produces '@' logically and physically -> plain Printable('@').
        assert_eq!(Key::from_vk_with_scan(0x32, 0x03, false, true, Some('@')), Some(Key::Printable('@')));
        // JIS Shift+2 (scan 0x03) produces '"' logically, '@' physically -> Physical.
        assert_eq!(
            Key::from_vk_with_scan(0x32, 0x03, false, true, Some('"')),
            Some(Key::Physical { logical: Some('"'), physical: '@' })
        );
        // JIS ':' key (VK_OEM_1=0xBA, scan 0x28) sits at US '\'' position (Sebeolsik ㅌ).
        assert_eq!(
            Key::from_vk_with_scan(0xBA, 0x28, false, false, Some(':')),
            Some(Key::Physical { logical: Some(':'), physical: '\'' })
        );
        // JIS Shift+';' (VK_OEM_PLUS=0xBB, scan 0x27) produces '+', physical US ':'.
        assert_eq!(
            Key::from_vk_with_scan(0xBB, 0x27, false, true, Some('+')),
            Some(Key::Physical { logical: Some('+'), physical: ':' })
        );
        // JIS '@' key (VK_OEM_3=0xC0, scan 0x1A) produces '@', physical US '['.
        assert_eq!(
            Key::from_vk_with_scan(0xC0, 0x1A, false, false, Some('@')),
            Some(Key::Physical { logical: Some('@'), physical: '[' })
        );
        // JIS Shift+0 (vk 0x30, scan 0x0B) produces no logical char, physical US ')'.
        assert_eq!(
            Key::from_vk_with_scan(0x30, 0x0B, false, true, None),
            Some(Key::Physical { logical: None, physical: ')' })
        );
        // JIS-only keys (0x7D Yen/|, 0x73 \/ _) have no US-ANSI counterpart -> logical Printable.
        assert_eq!(Key::from_vk_with_scan(0xDC, 0x7D, false, false, Some('\\')), Some(Key::Printable('\\')));
        assert_eq!(Key::from_vk_with_scan(0xE2, 0x73, false, true, Some('_')), Some(Key::Printable('_')));
        // Numpad '/' has scan 0x35 with extended=true -> stays logical Printable('/'), not main-block.
        assert_eq!(Key::from_vk_with_scan(0x6F, 0x35, true, false, Some('/')), Some(Key::Printable('/')));
        // IME/Zenkaku keys never become '`'/'~'.
        assert_eq!(Key::from_vk_with_scan(vk::OEM_AUTO, 0x29, false, false, None), None);
        assert_eq!(Key::from_vk_with_scan(vk::OEM_ENLW, 0x29, false, false, None), None);
        // Missing scan code (scan == 0) falls back to printable.
        assert_eq!(Key::from_vk_with_scan(0x32, 0, false, true, Some('"')), Some(Key::Printable('"')));
    }
}
