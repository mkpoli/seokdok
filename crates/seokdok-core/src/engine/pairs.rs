//! Word pairs: the verb next door decides between homophones (눈이 내린다 is
//! 雪, 눈이 아프다 is 目), which a run alone cannot.

use super::{Candidate, Segment};

const SUBJECT: &[&str] = &["", "이", "가", "은", "는", "도"];
const OBJECT: &[&str] = &["", "을", "를", "은", "는", "도"];
/// 을/를 only: 밤에 먹었다 is at night, and 손에 든 is in the hand.
const MARKED: &[&str] = &["을", "를"];

struct Pair {
    noun: &'static str,
    particles: &'static [&'static str],
    /// The next word's verb, as its first candidate's note names it.
    verb: &'static str,
    /// The noun's Hanja, or "" to leave the noun alone.
    hanja: &'static str,
    /// What the verb's spelling opens with, or "" to leave it alone.
    verb_opens: &'static str,
}

const fn pair(noun: &'static str, particles: &'static [&'static str], verb: &'static str, hanja: &'static str) -> Pair {
    Pair { noun, particles, verb, hanja, verb_opens: "" }
}

const PAIRS: &[Pair] = &[
    pair("눈", SUBJECT, "내리다", "雪"),
    pair("눈", SUBJECT, "오다", "雪"),
    pair("눈", SUBJECT, "쌓이다", "雪"),
    pair("눈", SUBJECT, "녹다", "雪"),
    pair("배", SUBJECT, "고프다", "腹"),
    pair("배", SUBJECT, "아프다", "腹"),
    pair("배", SUBJECT, "부르다", "腹"),
    pair("배", OBJECT, "타다", "舟"),
    pair("말", MARKED, "타다", "馬"),
    pair("말", SUBJECT, "달리다", "馬"),
    pair("다리", SUBJECT, "아프다", "脚"),
    pair("길", SUBJECT, "멀다", "道"),
    pair("길", SUBJECT, "막히다", "道"),
    pair("길", MARKED, "잃다", "道"),
    pair("길", MARKED, "걷다", "道"),
    pair("길", MARKED, "찾다", "道"),
    pair("해", MARKED, "끼치다", "害"),
    pair("해", MARKED, "입다", "害"),
    pair("사과", OBJECT, "먹다", "沙果"),
    pair("밤", MARKED, "먹다", "栗"),
    pair("밤", MARKED, "까다", "栗"),
    pair("차", OBJECT, "마시다", "茶"),
    pair("차", OBJECT, "타다", "車"),
    pair("차", MARKED, "몰다", "車"),
    pair("벌", &["에"], "쏘이다", "蜂"),
    pair("벌", SUBJECT, "날다", "蜂"),
    pair("벌", OBJECT, "받다", "罰"),
    pair("벌", OBJECT, "주다", "罰"),
    Pair { noun: "예", particles: &["를"], verb: "들다", hanja: "例", verb_opens: "들" },
    Pair { noun: "손", particles: MARKED, verb: "들다", hanja: "", verb_opens: "擧" },
];

/// Numerals typed as a word of their own: (reading, Hanja, place in the list).
/// Those with a commoner meaning alone come second (이 此, 사 買, 오 來, 네 汝ㅣ).
const NUMERALS: &[(&str, &str, usize)] = &[
    ("일", "一", 1), ("이", "二", 1), ("삼", "三", 0), ("사", "四", 1), ("오", "五", 1), ("육", "六", 0), ("칠", "七", 0), ("팔", "八", 0), ("구", "九", 0),
    ("십", "十", 0), ("백", "百", 0), ("천", "千", 0), ("만", "萬", 1), ("억", "億", 0), ("한", "一", 1), ("두", "二", 1), ("세", "三", 0), ("네", "四", 1),
    ("열", "十", 0), ("셋", "三", 0), ("넷", "四", 0), ("둘", "二", 0),
];
/// What native numerals count, with its spelling after a numeral ("" keeps Hangul).
const COUNTED: &[(&str, &str)] = &[
    ("사람", "人"), ("명", "名"), ("분", ""), ("개", "個"), ("번", "番"), ("가지", ""), ("살", "歲"), ("권", "卷"), ("마리", ""), ("달", "月"), ("해", "年"),
    ("장", "張"), ("병", "甁"), ("잔", "盞"), ("채", ""), ("대", "臺"), ("곳", "處"), ("시간", "時間"), ("배", "倍"),
    ("벌", "套"), ("켤레", "雙"), ("쌍", "雙"), ("짝", "匹"), ("그루", "株"), ("송이", "朵"), ("포기", "株"), ("모금", "口"),
    ("군데", "處"), ("데", "處"), ("자루", "袋"), ("알", "粒"), ("톨", "粒"), ("올", "條"), ("줄", "行"), ("줌", "握"),
    ("편", "篇"), ("겹", "重"), ("층", "層"), ("폭", "幅"), ("뼘", "坼"), ("걸음", "步"), ("덩이", "塊"), ("조각", "片"),
    ("토막", "段"), ("다발", "束"), ("묶음", "束"), ("무더기", "堆"), ("가닥", "絲"), ("잎", "葉"), ("무리", "群"),
    ("차례", "次例"), ("쪽", "頁"), ("술", "匙"),
];
/// What Sino-Korean numerals count: 오 년, 이 월, 사 층.
const SINO_COUNTED: &[(&str, &str)] = &[
    ("년", "年"), ("월", "月"), ("일", "日"), ("시", "時"), ("분", "分"), ("초", "秒"), ("원", "圓"), ("층", "層"), ("회", "回"), ("개월", "個月"), ("주", "週"),
    ("학년", "學年"), ("등", "等"), ("위", "位"), ("번", "番"),
];
const AFTER_COUNTED: &[&str] = &["", "이", "가", "은", "는", "도", "을", "를", "의", "에", "만", "에서", "으로", "로", "과", "와"];

/// The numeral's Hanja and the counted word's spelling, when `next` is a word it counts.
fn counted(word: &str, next: &str) -> Option<(&'static str, String)> {
    let hanja = NUMERALS.iter().find(|n| n.0 == word)?.1;
    let list = if matches!(word, "한" | "두" | "세" | "네" | "열") { COUNTED } else { SINO_COUNTED };
    list.iter().find_map(|(c, spelled)| {
        let rest = next.strip_prefix(c)?;
        AFTER_COUNTED.contains(&rest).then(|| (hanja, if spelled.is_empty() { next.to_string() } else { format!("{spelled}{rest}") }))
    })
}

/// Places a numeral typed on its own where [`NUMERALS`] says.
fn place_numeral(word: &str, list: &mut Vec<Candidate>) {
    let Some(&(_, hanja, place)) = NUMERALS.iter().find(|n| n.0 == word) else { return };
    let at = list.iter().position(|c| c.text == hanja).unwrap_or_else(|| {
        list.push(Candidate { text: hanja.to_string(), note: format!("{hanja} {word}") });
        list.len() - 1
    });
    let item = list.remove(at);
    list.insert(place.min(list.len()), item);
}

/// Whether a note names `verb`: "降 내리다 +(으)ㄴ다 · 訓讀".
fn names_verb(note: &str, verb: &str) -> bool {
    note.split(' ').any(|word| word == verb)
}

/// The pairs that `word` and a next word with this first note make.
fn rows<'a>(word: &'a str, note: &str) -> Vec<(&'a str, &'static Pair)> {
    PAIRS
        .iter()
        .filter_map(|p| {
            let rest = word.strip_prefix(p.noun)?;
            (p.particles.contains(&rest) && names_verb(note, p.verb)).then_some((rest, p))
        })
        .collect()
}

fn to_front(list: &mut [Candidate], fits: impl Fn(&str) -> bool) {
    if let Some(i) = list.iter().position(|c| fits(&c.text)) {
        list[..=i].rotate_right(1);
    }
}

/// Puts the spelling a pair asks for first on both sides. The noun's reading
/// may lie past the end of a short list, so it joins the list if it is missing.
/// Returns `true` when `next` was promoted as a numeral-counted classifier.
fn apply(word: &str, next: &str, left: &mut Vec<Candidate>, right: &mut Vec<Candidate>, left_counted: bool) -> bool {
    let mut next_counted = false;
    if let Some((hanja, spelled)) = counted(word, next) {
        next_counted = true;
        for (list, text, reading) in [(&mut *left, hanja.to_string(), word), (&mut *right, spelled, next)] {
            if !list.iter().any(|c| c.text == text) {
                let note = format!("{text} {reading}");
                list.push(Candidate { text: text.clone(), note });
            }
            to_front(list, |t| t == text);
        }
    }
    if left_counted {
        return next_counted;
    }
    let note = right.first().map_or(String::new(), |c| c.note.clone());
    for (rest, p) in rows(word, &note) {
        if !p.hanja.is_empty() {
            let want = format!("{}{rest}", p.hanja);
            if !left.iter().any(|c| c.text == want) {
                let note = format!("{} {} · 訓讀", p.hanja, p.noun);
                left.push(Candidate { text: want.clone(), note });
            }
            to_front(left, |t| t == want);
        }
        if !p.verb_opens.is_empty() {
            to_front(right, |t| t.starts_with(p.verb_opens));
        }
    }
    next_counted
}

fn blank(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c == ' ')
}

/// Applies the pairs to segments of a whole input.
pub(super) fn apply_to_segments(segs: &mut [Segment], sino_only: bool) {
    if sino_only {
        return;
    }
    for seg in segs.iter_mut() {
        place_numeral(&seg.reading, &mut seg.candidates);
    }
    let mut counted_pos = vec![false; segs.len()];
    for i in 2..segs.len() {
        if blank(&segs[i - 1].reading) {
            let (word, next) = (segs[i - 2].reading.clone(), segs[i].reading.clone());
            let (head, tail) = segs.split_at_mut(i);
            if apply(&word, &next, &mut head[i - 2].candidates, &mut tail[0].candidates, counted_pos[i - 2]) {
                counted_pos[i] = true;
            }
        }
    }
}

/// The same for whole words, one candidate list per run.
pub(super) fn apply_to_runs(runs: &[String], lists: &mut [Vec<Candidate>], sino_only: bool) {
    if sino_only {
        return;
    }
    for (run, list) in runs.iter().zip(lists.iter_mut()) {
        place_numeral(run, list);
    }
    let mut counted_pos = vec![false; runs.len()];
    for i in 2..runs.len() {
        if blank(&runs[i - 1]) {
            let (head, tail) = lists.split_at_mut(i);
            if apply(&runs[i - 2], &runs[i], &mut head[i - 2], &mut tail[0], counted_pos[i - 2]) {
                counted_pos[i] = true;
            }
        }
    }
}
