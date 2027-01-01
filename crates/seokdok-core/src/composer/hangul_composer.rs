use enum_dispatch::enum_dispatch;

use crate::composer::dubeolsik::DubeolsikComposer;
use crate::composer::sebeolsik::{self, KeyAction, KeyboardLayout, SebeolsikComposer};

#[enum_dispatch(Composer)]
#[derive(Clone, Debug)]
pub enum HangulComposer {
    DubeolsikComposer,
    SebeolsikComposer,
}

impl HangulComposer {
    pub fn new(layout: KeyboardLayout) -> Self {
        match layout {
            KeyboardLayout::Dubeolsik => Self::DubeolsikComposer(DubeolsikComposer::new()),
            _ => Self::SebeolsikComposer(SebeolsikComposer::new(layout)),
        }
    }

    pub fn new_dubeolsik() -> Self {
        Self::DubeolsikComposer(DubeolsikComposer::new())
    }

    pub fn dubeolsik_from_text(text: &str) -> Self {
        Self::DubeolsikComposer(DubeolsikComposer::from_text(text))
    }

    pub fn layout(&self) -> KeyboardLayout {
        match self {
            Self::DubeolsikComposer(_) => KeyboardLayout::Dubeolsik,
            Self::SebeolsikComposer(s) => s.layout(),
        }
    }

    /// Switch keyboard layout, preserving buffered text and `old` setting.
    /// Reapplying the same layout preserves standalone-final state.
    pub fn set_layout(&mut self, layout: KeyboardLayout) {
        if self.layout() == layout {
            return;
        }
        let text = self.text().to_string();
        let old = self.old();
        *self = match layout {
            KeyboardLayout::Dubeolsik => {
                let mut c = DubeolsikComposer::from_text(&text);
                c.set_old(old);
                Self::DubeolsikComposer(c)
            }
            _ => {
                let mut c = SebeolsikComposer::from_text(layout, &text);
                c.set_old(old);
                Self::SebeolsikComposer(c)
            }
        };
    }

    /// Classify a printable/letter key under the active keyboard layout.
    pub fn key_action(&self, key: char) -> Option<KeyAction> {
        sebeolsik::key_action(self.layout(), key)
    }
}

#[enum_dispatch]
pub trait Composer {
    /// Let modern letters form old clusters (ㅅ+ㄱ → ᄭ, ㅂ+ㅇ → ㅸ, ㆍ+ㆍ is
    /// always allowed since it holds an old letter).
    fn set_old(&mut self, old: bool);

    fn old(&self) -> bool;

    fn text(&self) -> &str;

    fn set_text(&mut self, text: &str);

    fn is_empty(&self) -> bool;

    fn clear(&mut self);

    fn take(&mut self) -> String;

    /// Append a character that is not a jamo key (space, digit, punctuation).
    fn push_literal(&mut self, c: char);

    /// Feed a key. Returns false when the key is not associated with a Hangul letter.
    fn input(&mut self, key: char) -> bool;

    /// Feed a compatibility jamo as a Hangul keyboard sends it: ㅎ, ㅘ, ㄳ, ㆍ,
    /// ㅸ. A joined letter goes in letter by letter, as typed on the keys. An old
    /// one (ㅸ) stays joined whatever the `old` switch says, since the keyboard
    /// joined it. Returns false for anything else.
    fn input_letter(&mut self, compat: char) -> bool;

    /// Whether a run of letters may form this part of a syllable.
    fn allowed(&self, p: Part, seq: &str) -> bool;

    /// Feed one jamo (as returned by [`key_to_jamo`]).
    fn input_jamo(&mut self, j: char);

    /// Remove one typed letter (or one literal character). Returns false when empty.
    fn backspace(&mut self) -> bool;
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Cho,
    Jung,
    Jong,
}
