//! 末音添記 strategies: other ways to write the Hangul after a word's Hanja.
//!
//! A 訓讀 entry has one dictionary form (超무, 初음, 近다). The same word is
//! also written with more or less of its reading after the Hanja. The
//! alternatives are made when a segment is rendered, so the dictionaries and
//! the engine's memory do not grow.
//!
//! Nouns, adverbs and pronouns whose Hanja is a single character get, in this
//! order: the last syllable (何게), every syllable but the first (何떻게), the
//! last letter alone (何ㅔ) and the Hanja alone (何). Inflected stems keep
//! their ending and, when the Hanja stand for two syllables or more, write the
//! typed word's own syllables from the last covered one, or from the second,
//! after the Hanja: 近웠다 also reads 近까웠다, 飮ㄴ also reads 飮신. Particles
//! follow whichever form is chosen.
//!
//! A ㅣ standing after Hanja is also written as a syllable (基ㅣ니 as 基이니,
//! 基ㅣㄴ데 as 基인데, 我ㅣ as 我이).
//!
//! The past 았/었 right after Hanja is also written ㅆ, with the Hanja standing
//! for the vowel too (在었다 as 在ㅆ다, 食었어요 as 食ㅆ어요). A word's list has it
//! right after the form it spells; `read` takes such text by its dictionary form.
//!
//! The plural 들 is also written 等, 們 or 達 (人들 as 人等, 人們, 人達). After a word
//! that already ends in one of them (我等 우리), the form without 들 comes first.

use super::{Candidate, Coda, Edge, Engine, Kind};
use crate::conj::ending_surfaces;
use crate::dict::{is_han, Native, Pos, Tail};
use crate::jamo::{compose, is_l, is_syllable, is_t, is_v};
use crate::particles::allowed;

/// Whether `n` has variants: one Hanja character covers the word.
fn eligible(n: &Native) -> bool {
    let mut han = n.hanja.chars();
    let one = han.next().is_some_and(is_han) && han.next().is_none();
    one && (n.pos.inflects() || matches!(n.pos, Pos::Noun | Pos::Adv | Pos::Pron))
}

/// The components of each syllable of `comps`, which starts with an onset.
fn syllables(comps: &[char]) -> Vec<&[char]> {
    let starts: Vec<usize> = (0..comps.len()).filter(|&i| is_l(comps[i])).collect();
    (0..starts.len()).map(|k| &comps[starts[k]..starts.get(k + 1).copied().unwrap_or(comps.len())]).collect()
}

/// The last letter: the final consonant if there is one, else the whole last
/// vowel (the ㅜ of 무, the ㅔ of 게).
fn last_letter(comps: &[char]) -> Vec<char> {
    match comps.last() {
        Some(&c) if is_t(c) => vec![c],
        _ => comps[comps.len() - comps.iter().rev().take_while(|&&c| is_v(c)).count()..].to_vec(),
    }
}

/// `text` with each ㅣ after Hanja written as a syllable, taking a following
/// lone final consonant into it. `None` if it has no such ㅣ.
pub(super) fn i_spelling(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let (mut prev, mut changed) = ('\0', false);
    while let Some(c) = chars.next() {
        if c != 'ㅣ' || !is_han(prev) {
            out.push(c);
            prev = c;
            continue;
        }
        changed = true;
        let merged = chars.peek().and_then(|n| match n {
            'ㄱ' => Some('익'),
            'ㄴ' => Some('인'),
            'ㄹ' => Some('일'),
            'ㅁ' => Some('임'),
            'ㅂ' => Some('입'),
            'ㅅ' => Some('잇'),
            'ㅆ' => Some('있'),
            _ => None,
        });
        if merged.is_some() {
            chars.next();
        }
        out.push(merged.unwrap_or('이'));
        prev = '이';
    }
    changed.then_some(out)
}

/// Rewrite a verb form whose ending begins with 으/은/을/음 or 습 right after
/// `hanja` into its absorbed form (無음 → 無ㅁ, 食으려 → 食려, 食습니다 → 食ㅂ니다).
pub(super) fn absorbed_eu_form(hanja: &str, text: &str) -> Option<String> {
    let rest = text.strip_prefix(hanja)?;
    if let Some(tail) = rest.strip_prefix('으') {
        return (!tail.is_empty()).then(|| format!("{hanja}{tail}"));
    }
    if let Some(tail) = rest.strip_prefix('은') {
        return Some(format!("{hanja}ㄴ{tail}"));
    }
    if let Some(tail) = rest.strip_prefix('을') {
        return Some(format!("{hanja}ㄹ{tail}"));
    }
    if let Some(tail) = rest.strip_prefix('음') {
        return Some(format!("{hanja}ㅁ{tail}"));
    }
    if let Some(tail) = rest.strip_prefix('습') {
        if tail.starts_with("니다") || tail.starts_with("니까") || tail.starts_with("디다") {
            return Some(format!("{hanja}ㅂ{tail}"));
        }
    }
    None
}

/// Follow each candidate that has a ㅣ after Hanja with its [`i_spelling`].
pub(super) fn add_i_spellings(list: &mut Vec<Candidate>) {
    if !list.iter().any(|c| c.text.contains('ㅣ')) {
        return;
    }
    let mut out: Vec<Candidate> = Vec::with_capacity(list.len() + 2);
    for c in list.drain(..) {
        let spelled = i_spelling(&c.text).map(|text| Candidate { text, note: c.note.clone() });
        out.push(c);
        out.extend(spelled);
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|c| seen.insert(c.text.clone()));
    *list = out;
}

impl Engine {
    /// Add the ㅆ spelling of each form of a verb edge `e` with the past 았/었
    /// right after its Hanja.
    pub(super) fn add_past_forms(&self, e: &Edge, forms: &mut Vec<Candidate>) {
        let Kind::Verb { entry, .. } = e.kind else { return };
        let hanja = &self.natives[entry as usize].hanja;
        if hanja.is_empty() {
            return;
        }
        let mut out = Vec::with_capacity(forms.len() + 1);
        for c in forms.drain(..) {
            let past = c.text.strip_prefix(hanja.as_str()).and_then(|r| r.strip_prefix(['았', '었'])).map(|rest| format!("{hanja}ㅆ{rest}"));
            let note = c.note.clone();
            out.push(c);
            if let Some(text) = past {
                out.push(Candidate { text, note });
            }
        }
        *forms = out;
    }

    /// Add `-으-`-absorbed and `-ㅂ니다` spellings right after each verb form
    /// (無음 → 無ㅁ, 食으려 → 食려, 無습니다 → 無ㅂ니다, 食습니다 → 食ㅂ니다).
    pub(super) fn add_absorbed_eu_forms(&self, e: &Edge, forms: &mut Vec<Candidate>) {
        let Kind::Verb { entry, .. } = e.kind else { return };
        let hanja = &self.natives[entry as usize].hanja;
        if hanja.is_empty() {
            return;
        }
        let mut out = Vec::with_capacity(forms.len() + 2);
        for c in forms.drain(..) {
            let extra = absorbed_eu_form(hanja, &c.text);
            let note = c.note.clone();
            out.push(c);
            if let Some(text) = extra {
                if !out.iter().any(|x| x.text == text) {
                    out.push(Candidate { text, note });
                }
            }
        }
        *forms = out;
    }

    /// Add the 等, 們 and 達 spellings of a plural 들 to the forms of edge `e`. A
    /// word that is already plural (我等 우리) puts the form without 들 first.
    pub(super) fn add_plural_forms(&self, e: &Edge, forms: &mut Vec<Candidate>) {
        let (particle, native) = match e.kind {
            Kind::Nominal { particle: Some(p), .. } => (p, true),
            Kind::Sino { particle: Some(p), .. } => (p, false),
            _ => return,
        };
        let particle = compose(&self.particles[particle as usize].comps);
        let Some(rest) = particle.strip_prefix('들') else { return };
        let mut out = Vec::with_capacity(forms.len() + 2);
        for c in forms.drain(..) {
            let head = c.text.strip_suffix(particle.as_str()).filter(|h| h.chars().next_back().is_some_and(is_han)).map(str::to_string);
            let with = |text: String| Candidate { text, note: c.note.clone() };
            match head {
                Some(h) if native && h.ends_with(['等', '們', '達']) => {
                    out.push(with(format!("{h}{rest}")));
                    out.push(c);
                }
                Some(h) => {
                    let more = ['等', '們', '達'].map(|m| with(format!("{h}{m}{rest}")));
                    out.push(c);
                    out.extend(more);
                }
                None => out.push(c),
            }
        }
        *forms = out;
    }

    /// Whether edge `e` is a word with the plural 들.
    pub(super) fn is_plural(&self, e: &Edge) -> bool {
        let (Kind::Nominal { particle: Some(p), .. } | Kind::Sino { particle: Some(p), .. }) = e.kind else { return false };
        self.particles[p as usize].comps.starts_with(&crate::jamo::decompose("들"))
    }

    /// The 末音添記 variants of an edge whose dictionary forms are `dict`, new
    /// texts only, in the order of the module docs. `comps` is the whole
    /// input the edge lies in. `hanja_only` adds the form with the Hanja
    /// alone (nouns); [`Engine::read`] leaves it out and keeps reading such
    /// forms as 音讀. The result does not depend on the style options.
    pub(super) fn okurigana(&self, comps: &[char], e: &Edge, dict: &[Candidate], hanja_only: bool) -> Vec<Candidate> {
        let (n, tails): (&Native, Vec<String>) = match &e.kind {
            Kind::Nominal { entry, particle } => {
                let n = &self.natives[*entry as usize];
                if !eligible(n) {
                    return Vec::new();
                }
                let p: &[char] = particle.map_or(&[], |p| &self.particles[p as usize].comps);
                let syl = syllables(&n.stem);
                let mut ks: Vec<&[char]> = Vec::new();
                if syl.len() >= 2 {
                    ks.push(syl[syl.len() - 1]);
                    ks.push(&n.stem[syl[0].len()..]);
                }
                let letter = last_letter(&n.stem);
                ks.push(&letter);
                if hanja_only {
                    ks.push(&[]);
                }
                (n, ks.into_iter().map(|k| compose(&[k, p].concat())).collect())
            }
            Kind::Verb { entry, allo, .. } => {
                let n = &self.natives[*entry as usize];
                if !eligible(n) {
                    return Vec::new();
                }
                let al = &n.allos[*allo as usize];
                // The stem as pronounced here, as far as the Hanja cover it.
                let covered: &[char] = match n.tail {
                    Tail::None => &al.comps,
                    Tail::Partial if al.comps.starts_with(&n.stem[..n.cover]) => &n.stem[..n.cover],
                    _ => return Vec::new(),
                };
                // The Hanja stand for the first `m` syllables of the word. What
                // follows them is a tail of the typed word's own syllables, so
                // the variant reads back as the word: the syllables from the
                // last covered one on (飮셔라), or from the second on.
                let m = covered.iter().filter(|&&c| is_l(c)).count();
                let word: Vec<char> = compose(&comps[e.start..e.end]).chars().collect();
                if m < 2 || word.len() < m || !word.iter().all(|&c| is_syllable(c)) {
                    return Vec::new();
                }
                (n, [m - 1, 1].iter().map(|&from| word[from..].iter().collect()).collect())
            }
            _ => return Vec::new(),
        };
        let note = dict.first().map(|c| c.note.clone()).unwrap_or_default();
        let mut out: Vec<Candidate> = Vec::new();
        for t in tails {
            let text = format!("{}{t}", n.hanja);
            if !dict.iter().chain(&out).any(|c| c.text == text) {
                out.push(Candidate { text, note: note.clone() });
            }
        }
        out
    }

    /// Every variant of native entry `i` with the Hangul it reads as, the way
    /// [`Engine::forms_of`] lists the dictionary's forms, for [`Engine::read`].
    pub(super) fn variant_forms(&self, i: usize) -> Vec<(String, String)> {
        let n = &self.natives[i];
        let mut out: Vec<(String, String)> =
            self.forms_of(i).into_iter().filter_map(|(w, s)| Some((i_spelling(&w)?, s))).collect();
        // Simplified nominal carry (셋이 → 三시, 무엇이 → 何物시, 사람이 → 人미)
        // applies to every non-inflecting 訓讀 entry, including numerals, bound
        // nouns, and multi-Hanja entries that `eligible` excludes from okurigana.
        if !n.pos.inflects() && !n.hanja.is_empty() {
            let pron = matches!(n.pos, Pos::Pron | Pos::Bound);
            let last = *n.stem.last().unwrap();
            for p in &self.particles {
                if allowed(p.cond, last, pron) {
                    let simplified = self.nominal_written(n, &p.comps, Coda::Simplified);
                    if simplified != self.nominal_written(n, &p.comps, Coda::Entry) {
                        let surface = compose(&[n.stem.clone(), p.comps.clone()].concat());
                        out.push((simplified, surface));
                    }
                }
            }
        }
        if !eligible(n) {
            return out;
        }
        let mut add = |comps: Vec<char>, kind: Kind| {
            let edge = Edge { start: 0, end: comps.len(), cost: 0.0, kind };
            let surface = compose(&comps);
            for c in self.okurigana(&comps, &edge, &[], false) {
                out.push((c.text, surface.clone()));
            }
        };
        if n.pos.inflects() {
            for (a, al) in n.allos.iter().enumerate() {
                for (e, idx) in ending_surfaces(al.ctx) {
                    add([al.comps.clone(), e].concat(), Kind::Verb { entry: i as u32, allo: a as u16, ending: idx as u16 });
                }
            }
        } else {
            add(n.stem.clone(), Kind::Nominal { entry: i as u32, particle: None });
            let pron = matches!(n.pos, Pos::Pron | Pos::Bound);
            let last = *n.stem.last().unwrap();
            for (pi, p) in self.particles.iter().enumerate() {
                if allowed(p.cond, last, pron) {
                    add([n.stem.clone(), p.comps.clone()].concat(), Kind::Nominal { entry: i as u32, particle: Some(pi as u16) });
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Coda, Fragment, Options, Style};
    use std::collections::HashSet;

    /// Inflecting words from the dictionaries, regular and irregular; a file
    /// named by `SEOKDOK_SWEEP_LEMMAS` (one lemma per line) adds more.
    const LEMMAS: &str = "가깝다 마시다 바쁘다 쓰다 크다 아름답다 돕다 걷다 듣다 알다 살다 모르다 다르다 부르다 \
        그렇다 가르치다 기다리다 어울리다 어렵다 쉽다 춥다 덥다 배우다 가지다 만나다 생각하다 먹다 읽다 \
        보다 오다 주다 지내다 느끼다 사랑하다 고맙다 맛있다 필요하다 예쁘다 슬프다 아프다 기쁘다 나쁘다";

    /// Call `f(written, typed word, dictionary forms)` for every variant of
    /// every entry of `lemmas`.
    fn variants(e: &Engine, lemmas: &HashSet<&str>, full: bool, f: &mut dyn FnMut(&str, &str, &[Candidate])) {
        for (i, n) in e.natives.iter().enumerate() {
            if !lemmas.contains(n.lemma.as_str()) || !n.pos.inflects() || !eligible(n) {
                continue;
            }
            // Unless `full`: the hand-made entries, and every seventh ending.
            if !full && n.source.rank() > 2 {
                continue;
            }
            for (a, al) in n.allos.iter().enumerate() {
                for (end, idx) in ending_surfaces(al.ctx).into_iter().step_by(if full { 1 } else { 7 }) {
                    let comps = [al.comps.clone(), end].concat();
                    let kind = Kind::Verb { entry: i as u32, allo: a as u16, ending: idx as u16 };
                    let edge = Edge { start: 0, end: comps.len(), cost: 0.0, kind };
                    let dict = e.render_dict(&comps, &edge, e.options.coda, true);
                    let word = compose(&comps);
                    for c in e.okurigana(&comps, &edge, &dict, true) {
                        f(&c.text, &word, &dict);
                    }
                }
            }
        }
    }

    #[test]
    fn verb_variants_read_back_as_the_typed_word() {
        use std::hash::{Hash, Hasher};
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../dict");
        let (mut e, _) = Engine::from_dir(&dir, Options::default()).expect("dict");
        let mut lemmas: Vec<String> = LEMMAS.split_whitespace().map(String::from).collect();
        if let Some(extra) = std::env::var_os("SEOKDOK_SWEEP_LEMMAS") {
            lemmas.extend(std::fs::read_to_string(extra).expect("lemma list").split_whitespace().map(String::from));
        }
        let set: HashSet<&str> = lemmas.iter().map(String::as_str).collect();
        let full = std::env::var_os("SEOKDOK_SWEEP_FULL").is_some();
        let sets = [
            Options::default(),
            Options { style: Style::Morpheme, ..Options::default() },
            Options { fragment: Fragment::Letter, ..Options::default() },
            Options { coda: Coda::Always, ..Options::default() },
            Options { coda: Coda::Carry, ..Options::default() },
            Options { coda: Coda::Simplified, ..Options::default() },
        ];
        let mut first: Option<u64> = None;
        let (mut checked, mut bad) = (0usize, Vec::new());
        for o in sets {
            e.options = o.clone();
            let mut hash = std::collections::hash_map::DefaultHasher::new();
            variants(&e, &set, full, &mut |written, word, dict| {
                (written, word).hash(&mut hash);
                checked += 1;
                let part: String = written.chars().skip(1).collect();
                // Syllables only, and the end of the typed word.
                let ok = !part.is_empty()
                    && part.chars().all(is_syllable)
                    && word.ends_with(&part)
                    && part.chars().count() < word.chars().count()
                    && !dict.iter().any(|d| d.text == written);
                if !ok && bad.len() < 20 {
                    bad.push(format!("{written} for {word} ({o:?})"));
                }
            });
            // The variants do not change with the display options.
            match first {
                None => first = Some(hash.finish()),
                Some(f) => assert_eq!(f, hash.finish(), "variants differ with {o:?}"),
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
        assert!(checked > 500, "only {checked} variants checked");
        eprintln!("checked {checked} variants of {} lemmas in 5 option sets", set.len());
    }
}
