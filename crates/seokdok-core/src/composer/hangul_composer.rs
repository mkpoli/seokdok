use enum_dispatch::enum_dispatch;

use crate::composer::dubeolsik::DubeolsikComposer;

#[enum_dispatch(Composer)]
#[derive(Clone, Debug)]
pub enum HangulComposer {
    DubeolsikComposer,
}

impl HangulComposer {    
    pub fn new_dubeolsik() -> Self {
        Self::DubeolsikComposer(DubeolsikComposer::new())
    }

    pub fn dubeolsik_from_text(text: &str) -> Self {
        Self::DubeolsikComposer(DubeolsikComposer::from_text(text))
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
