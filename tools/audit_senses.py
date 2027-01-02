#!/usr/bin/env python3
"""Sense-level semantic coverage audit tool for mkpoli/seokdok.

Audits 釋讀 dictionary coverage at the level of individual lexical senses rather
than lemma presence alone. Detects categories A–H:

  A. Native Korean lemmas with no Hanja mapping.
  B. Homonyms with only some meanings covered.
  C. Polysemous words with missing semantic distinctions.
  D. Bound nouns and classifiers lacking suitable Hanja.
  E. Compound words whose existing decomposition uses the wrong sense.
  F. Words remaining partially in Hangul because a constituent lacks a reading.
  G. Low-confidence mappings with stronger historical evidence available.
  H. Existing mappings unreachable or misranked in their intended context.

Usage:
  uv run tools/audit_senses.py [--sources DIR] [--dict DIR] [--bin PATH]
                               [--out-json FILE] [--out-tsv FILE]
                               [--top-broad N]
"""

from __future__ import annotations

import argparse
import collections
import json
import os
import re
import subprocess
import sys
import unicodedata
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HANGUL_RE = re.compile(r"^[가-힣]+$")
HAN_RE = re.compile(r"[㐀-䶿一-鿿豈-﫿\U00020000-\U0003134F]")

# Priority seed list of classifiers and bound nouns
PRIORITY_SEEDS = [
    "벌", "켤레", "쌍", "짝", "꾸러미", "묶음", "다발", "무더기", "덩이",
    "줄", "가닥", "올", "토막", "조각", "장", "잎", "송이", "포기", "알",
    "톨", "마리", "채", "자루", "그루", "모금", "술", "줌", "움큼",
    "가지", "군데", "곳", "데", "바", "터", "셈", "수", "만큼", "정도",
    "차례", "번", "때", "동안", "사이", "날", "해", "달", "살", "길",
    "겹", "층", "폭", "뼘", "발", "걸음", "몫", "쪽", "편", "무리",
]

NATIVE_FILES = [
    "corpus.tsv",
    "editorial.tsv",
    "community.tsv",
    "eonhae.tsv",
    "kun-attested.tsv",
    "suggested.tsv",
    "place-names.tsv",
    "wikt-native.tsv",
    "gloss.tsv",
    "kun-ja.tsv",
    "kun-ja-weak.tsv",
]

SINO_FILES = [
    "editorial-sino.tsv",
    "fusion.tsv",
    "sino.tsv",
    "etym.tsv",
]

LOW_CONF_SOURCES = {"suggested", "gloss", "japanese", "japanese-weak"}
HIGH_CONF_SOURCES = {"corpus", "editorial", "community", "eonhae", "kun-attested"}

NOT_CURRENT_TAGS = {
    "form-of", "obsolete", "archaic", "dialectal", "North-Korea",
    "Yukjin", "Jeju", "alt-of", "abbreviation", "slang", "vulgar",
}

CLASSIFIER_KEYWORDS = (
    "counter for", "classifier for", "unit of", "bound noun", "used to count",
    "counting", "measure word", "a set of", "a pair of", "a bundle of",
    "a bunch of", "a piece of", "a slice of", "a mouthful", "a handful",
)


def find_sources_dir(explicit: str | None) -> Path:
    if explicit:
        return Path(explicit)
    local = ROOT / "data" / "sources"
    if (local / "kaikki-korean").exists():
        return local
    # Fallback for git worktrees under <root>/<Area>/worktrees/<name>
    sibling = ROOT.parent.parent / "seokdok" / "data" / "sources"
    if (sibling / "kaikki-korean").exists():
        return sibling
    return local


def load_dicts(dict_dir: Path):
    """Load native and sino entries keyed by lemma/reading."""
    native: dict[str, list[dict]] = collections.defaultdict(list)
    for fname in NATIVE_FILES:
        p = dict_dir / fname
        if not p.exists():
            continue
        with p.open(encoding="utf-8") as f:
            for line in f:
                if not line.strip() or line.startswith("#") or line.startswith("lemma\t"):
                    continue
                cols = line.rstrip("\n").split("\t")
                if len(cols) < 5:
                    continue
                native[cols[0]].append({
                    "written": cols[1],
                    "pos": cols[2],
                    "source": cols[4],
                    "count": int(cols[5]) if len(cols) > 5 and cols[5].isdigit() else 0,
                    "note": cols[6] if len(cols) > 6 else "",
                    "file": fname,
                })

    sino: dict[str, list[dict]] = collections.defaultdict(list)
    for fname in SINO_FILES:
        p = dict_dir / fname
        if not p.exists():
            continue
        with p.open(encoding="utf-8") as f:
            for line in f:
                if not line.strip() or line.startswith("#") or line.startswith("reading\t"):
                    continue
                cols = line.rstrip("\n").split("\t")
                if len(cols) < 2:
                    continue
                cnt = int(cols[2]) if len(cols) > 2 and cols[2].isdigit() else 0
                src = cols[3] if len(cols) > 3 else "lexicon"
                if src == "hangul":
                    continue
                sino[cols[0]].append({
                    "hanja": cols[1],
                    "count": cnt,
                    "source": src,
                    "file": fname,
                })
    return native, sino


def load_fusion_freq(src_dir: Path) -> collections.Counter:
    freq: collections.Counter = collections.Counter()
    p = src_dir / "fusion-ime" / "ko_dict_all.tsv"
    if not p.exists():
        return freq
    with p.open(encoding="utf-8") as f:
        for line in f:
            cols = line.rstrip("\n").split("\t")
            if len(cols) >= 3 and cols[2].isdigit():
                freq[cols[0]] = max(freq[cols[0]], int(cols[2]))
    return freq


def load_unihan_defs(src_dir: Path) -> dict[str, str]:
    defs: dict[str, str] = {}
    p = src_dir / "unihan" / "Unihan.zip"
    if not p.exists():
        return defs
    with zipfile.ZipFile(p) as z:
        for raw in z.read("Unihan_Readings.txt").decode("utf-8").splitlines():
            cols = raw.split("\t")
            if len(cols) == 3 and cols[1] == "kDefinition":
                defs[chr(int(cols[0][2:], 16))] = cols[2].lower()
    return defs


def load_wiktionary_senses(src_dir: Path):
    """Return lemma -> list of sense dicts across all etymologies/POS."""
    p = src_dir / "kaikki-korean" / "kaikki.org-dictionary-Korean.jsonl"
    entries: dict[str, list[dict]] = collections.defaultdict(list)
    if not p.exists():
        return entries
    with p.open(encoding="utf-8") as f:
        for line in f:
            d = json.loads(line)
            w = d.get("word", "")
            pos = d.get("pos", "")
            if not w or not HANGUL_RE.match(w):
                continue
            if pos not in ("noun", "verb", "adj", "adv", "pron", "num", "det", "classifier", "counter", "particle", "suffix"):
                continue
            forms = d.get("forms") or []
            hanjas = [x["form"] for x in forms if "hanja" in (x.get("tags") or []) and x.get("form")]
            templates = d.get("etymology_templates") or []
            is_sino = bool(hanjas) or any(
                t.get("name") in ("ko-etym-sino", "ko-etym-Sino", "ko-etym-nativised")
                for t in templates
            )
            is_loan = any(t.get("name") in ("bor", "bor+", "lbor", "ubor") for t in templates)
            etym_num = d.get("etymology_number", 1)
            for s in d.get("senses") or []:
                tags = set(s.get("tags") or [])
                if tags & NOT_CURRENT_TAGS or s.get("form_of") or s.get("alt_of"):
                    continue
                glosses = [g for g in (s.get("glosses") or []) if g]
                if not glosses:
                    continue
                gtext = "; ".join(glosses)
                if re.search(r"^(form|contraction|short|clipping|abbreviation|synonym|alternative spelling) of\b", gtext, re.I):
                    continue
                is_classifier = (
                    pos in ("classifier", "counter")
                    or "classifier" in tags
                    or "bound" in tags
                    or any(kw in gtext.lower() for kw in CLASSIFIER_KEYWORDS)
                )
                entries[w].append({
                    "pos": pos,
                    "etym_num": etym_num,
                    "gloss": gtext,
                    "hanjas": hanjas,
                    "is_sino": is_sino,
                    "is_loan": is_loan,
                    "is_classifier": is_classifier,
                })
    return entries


def batch_convert(bin_path: str, dict_dir: Path, inputs: list[str]) -> dict[str, list[tuple[str, str]]]:
    """Run seokdok convert on a batch of phrases; returns input -> [(text, note), ...]."""
    if not inputs:
        return {}
    proc = subprocess.run(
        [bin_path, "--dict", str(dict_dir), "convert"],
        input="\n".join(inputs) + "\n",
        capture_output=True,
        text=True,
        check=True,
    )
    results: dict[str, list[tuple[str, str]]] = {}
    idx = -1
    cur: list[tuple[str, str]] = []
    for line in proc.stdout.splitlines():
        m = re.match(r"^\s*(\d+)\.\s+(.*)$", line)
        if not m:
            continue
        rank = int(m.group(1))
        body = m.group(2)
        text, _, note = body.partition("\t")
        if rank == 0:
            if idx >= 0:
                results[inputs[idx]] = cur
            idx += 1
            cur = [(text, note)]
        else:
            cur.append((text, note))
    if idx >= 0:
        results[inputs[idx]] = cur
    return results


def norm_tokens(text: str) -> set[str]:
    stop = {
        "a", "an", "the", "of", "to", "in", "on", "for", "by", "or", "and",
        "with", "from", "as", "at", "be", "is", "are", "used", "something",
        "one", "thing", "things", "person", "make", "have", "get", "take",
        "classifier", "counter", "bound", "noun", "unit", "Korean",
    }
    return {t for t in re.findall(r"[a-z]{3,}", text.lower()) if t not in stop}


def sense_matched_by_hanja(gloss: str, hanja_chars: list[str], unihan_defs: dict[str, str]) -> list[str]:
    gtoks = norm_tokens(gloss)
    if not gtoks:
        return []
    matched = []
    for h in hanja_chars:
        if len(h) != 1:
            continue
        udef = unihan_defs.get(h, "")
        if not udef:
            continue
        utoks = norm_tokens(udef)
        if gtoks & utoks:
            matched.append(h)
    return matched


def audit_lemmas(
    lemmas: list[str],
    wikt: dict[str, list[dict]],
    native: dict[str, list[dict]],
    sino: dict[str, list[dict]],
    unihan_defs: dict[str, str],
    freq: collections.Counter,
    conv: dict[str, list[tuple[str, str]]],
) -> list[dict]:
    findings = []
    for lemma in lemmas:
        senses = wikt.get(lemma, [])
        nat_rows = native.get(lemma, [])
        sino_rows = sino.get(lemma, [])
        nat_hanjas = list(dict.fromkeys(r["written"] for r in nat_rows))
        high_nat = [r for r in nat_rows if r["source"] in HIGH_CONF_SOURCES]
        low_nat = [r for r in nat_rows if r["source"] in LOW_CONF_SOURCES]
        sino_hanjas = list(dict.fromkeys(r["hanja"] for r in sino_rows if r["count"] > 0 or r["source"] == "editorial"))

        all_chars = []
        for h in nat_hanjas + sino_hanjas:
            for ch in h:
                if HAN_RE.match(ch) and ch not in all_chars:
                    all_chars.append(ch)

        cands = conv.get(lemma, [])
        first_text = cands[0][0] if cands else lemma
        first_note = cands[0][1] if cands else ""

        # Check numeral-context conversions for classifiers/bound nouns
        ctx_results = {}
        for num in ("한", "두", "세"):
            phrase = f"{num} {lemma}"
            if phrase in conv and conv[phrase]:
                ctx_results[phrase] = conv[phrase][0][0]

        native_senses = [s for s in senses if not s["is_sino"] and not s["is_loan"]]
        sino_senses = [s for s in senses if s["is_sino"]]
        classifier_senses = [s for s in senses if s["is_classifier"]]

        categories: set[str] = set()
        uncovered_senses = []
        for s in native_senses:
            matched = sense_matched_by_hanja(s["gloss"], all_chars, unihan_defs)
            if not matched and not s["hanjas"]:
                uncovered_senses.append(s)

        # Category A: Native lemma with no Hanja mapping
        if native_senses and not nat_rows and not sino_hanjas:
            categories.add("A")

        # Category B: Homonym (multiple etymologies) with only some covered
        etyms = {s["etym_num"] for s in senses}
        if len(etyms) >= 2 and uncovered_senses:
            categories.add("B")

        # Category C: Polysemous native word with missing semantic distinctions
        if len(native_senses) >= 2 and uncovered_senses and (nat_rows or sino_hanjas):
            categories.add("C")

        # Category D: Bound noun / classifier lacking suitable Hanja
        if classifier_senses:
            has_bound_or_num = any(r["pos"] in ("bound", "의존명사", "num", "조수사") for r in nat_rows)
            if not has_bound_or_num or any(not HAN_RE.search(v.split()[-1]) for v in ctx_results.values()):
                categories.add("D")

        # Category F: First candidate remains Hangul (or partially Hangul) when native senses exist
        if native_senses and not HAN_RE.search(first_text):
            categories.add("F")

        # Category G: Only low-confidence rows exist
        if nat_rows and not high_nat and low_nat:
            categories.add("G")

        # Category H: Context misranking (e.g., 한/두/세 + classifier gives wrong sense or Hangul)
        if ctx_results:
            for phrase, out in ctx_results.items():
                parts = out.split()
                if len(parts) == 2:
                    num_out, cl_out = parts
                    # Numeral failed to convert to 一/二/三 or became verb (置/強/汝ㅣ)
                    if num_out not in ("一", "二", "三"):
                        categories.add("H")
                    # Classifier got weak/wrong sense (e.g. 抛棄 for 포기, 番 for 켤레)
                    if lemma == "포기" and "抛棄" in cl_out:
                        categories.add("E")
                        categories.add("H")
                    if lemma == "켤레" and "番" in cl_out:
                        categories.add("E")
                        categories.add("H")

        findings.append({
            "lemma": lemma,
            "freq": freq.get(lemma, 0),
            "is_seed": lemma in PRIORITY_SEEDS,
            "total_senses": len(senses),
            "native_senses": len(native_senses),
            "sino_senses": len(sino_senses),
            "classifier_senses": len(classifier_senses),
            "uncovered_senses": len(uncovered_senses),
            "first_candidate": first_text,
            "first_note": first_note,
            "existing_native": [f"{r['written']}({r['pos']},{r['source']},{r['count']})" for r in nat_rows[:8]],
            "existing_sino": [f"{r['hanja']}({r['source']},{r['count']})" for r in sino_rows[:5]],
            "context_conversions": ctx_results,
            "categories": sorted(categories),
            "sample_uncovered": [s["gloss"][:120] for s in uncovered_senses[:4]],
        })
    return findings


def main():
    ap = argparse.ArgumentParser(description="Sense-level coverage audit for seokdok.")
    ap.add_argument("--sources", default=None, help="Path to data/sources")
    ap.add_argument("--dict", dest="dict_dir", default=str(ROOT / "dict"), help="Path to dict/")
    ap.add_argument("--bin", dest="bin_path", default=str(ROOT / "target" / "release" / "seokdok"), help="Path to seokdok binary")
    ap.add_argument("--top-broad", type=int, default=600, help="Number of top-frequency native lemmas beyond seeds")
    ap.add_argument("--out-json", default=None, help="Write full audit JSON")
    ap.add_argument("--out-tsv", default=None, help="Write summary TSV")
    args = ap.parse_args()

    src_dir = find_sources_dir(args.sources)
    dict_dir = Path(args.dict_dir)

    print(f"Loading dictionaries from {dict_dir} ...", file=sys.stderr)
    native, sino = load_dicts(dict_dir)
    print(f"Loading sources from {src_dir} ...", file=sys.stderr)
    freq = load_fusion_freq(src_dir)
    unihan_defs = load_unihan_defs(src_dir)
    wikt = load_wiktionary_senses(src_dir)

    # Select broad native vocabulary: high-frequency lemmas with at least one native sense
    broad_pool = [
        w for w, slist in wikt.items()
        if w not in PRIORITY_SEEDS
        and any(not s["is_sino"] and not s["is_loan"] for s in slist)
        and freq.get(w, 0) > 0
    ]
    broad_pool.sort(key=lambda w: (-freq.get(w, 0), w))
    selected_broad = broad_pool[: args.top_broad]
    all_lemmas = list(PRIORITY_SEEDS) + selected_broad

    # Build conversion batch: isolated lemmas + numeral contexts for seeds and classifiers
    conv_inputs = list(all_lemmas)
    for w in all_lemmas:
        is_cl = w in PRIORITY_SEEDS or any(s["is_classifier"] for s in wikt.get(w, []))
        if is_cl:
            for num in ("한", "두", "세"):
                conv_inputs.append(f"{num} {w}")

    print(f"Running seokdok convert on {len(conv_inputs)} inputs ...", file=sys.stderr)
    conv = batch_convert(args.bin_path, dict_dir, conv_inputs)

    findings = audit_lemmas(all_lemmas, wikt, native, sino, unihan_defs, freq, conv)

    # Summary stats
    cat_counts = collections.Counter()
    total_senses = sum(f["total_senses"] for f in findings)
    total_uncovered = sum(f["uncovered_senses"] for f in findings)
    for f in findings:
        for c in f["categories"]:
            cat_counts[c] += 1

    summary = {
        "lemmas_examined": len(findings),
        "seed_lemmas": len(PRIORITY_SEEDS),
        "broad_lemmas": len(selected_broad),
        "senses_examined": total_senses,
        "uncovered_senses": total_uncovered,
        "category_counts": dict(sorted(cat_counts.items())),
    }
    print(json.dumps(summary, ensure_ascii=False, indent=2), file=sys.stderr)

    if args.out_json:
        out_p = Path(args.out_json)
        out_p.parent.mkdir(parents=True, exist_ok=True)
        out_p.write_text(json.dumps({"summary": summary, "findings": findings}, ensure_ascii=False, indent=2), encoding="utf-8")

    if args.out_tsv:
        out_t = Path(args.out_tsv)
        out_t.parent.mkdir(parents=True, exist_ok=True)
        with out_t.open("w", encoding="utf-8") as w:
            w.write("lemma\tfreq\tis_seed\tcategories\ttotal_senses\tuncovered_senses\tfirst_candidate\tcontext_1\tcontext_2\tcontext_3\texisting_native\tsample_uncovered\n")
            for f in findings:
                ctx = f["context_conversions"]
                w.write("\t".join([
                    f["lemma"],
                    str(f["freq"]),
                    "1" if f["is_seed"] else "0",
                    ",".join(f["categories"]),
                    str(f["total_senses"]),
                    str(f["uncovered_senses"]),
                    f["first_candidate"],
                    ctx.get(f"한 {f['lemma']}", ""),
                    ctx.get(f"두 {f['lemma']}", ""),
                    ctx.get(f"세 {f['lemma']}", ""),
                    "; ".join(f["existing_native"]),
                    " | ".join(f["sample_uncovered"]),
                ]) + "\n")


if __name__ == "__main__":
    main()
