# Sense-Level Semantic Coverage Audit Report

## 1. Summary Metrics

| Metric | Before | After | Delta |
|---|---:|---:|---:|
| Lemmas examined (`tools/audit_senses.py`) | 658 (58 seeds + 600 broad) | 658 (58 seeds + 600 broad) | — |
| Individual Wiktionary senses examined | 2,074 | 2,074 | — |
| Previously uncovered native senses | 709 | 705 | -4 |
| Category A (uncovered native lemmas) | 20 | 16 | -4 |
| Category B (partially covered homonyms) | 227 | 226 | -1 |
| Category C (polysemous words with missing distinctions) | 232 | 232 | 0 |
| Category D (bound nouns / classifiers lacking Hanja) | 59 | 55 | -4 |
| Category E (wrong-sense compound/context conversions) | 2 | 0 | -2 |
| Category F (partially/wholly Hangul native lemmas) | 122 | 121 | -1 |
| Category G (low-confidence-only mappings) | 200 | 195 | -5 |
| Category H (unreachable or misranked in context) | 85 | 51 | -34 |
| New dictionary mappings implemented (`dict/editorial.tsv`) | — | 23 | +23 |
| Numeral+classifier pairs added (`pairs.rs` `COUNTED`) | 19 | 53 | +34 |
| Verb-context disambiguation pairs added (`pairs.rs` `PAIRS`) | 25 | 29 | +4 |
| Candidates left for human review (`docs/sense-audit-inventory.tsv`) | — | 11 | — |
| Regression test suites added | — | 2 (50+ assertions) | +2 |
| Unintended ranking changes (658 isolated + 955 phrases) | — | 0 | 0 |

## 2. Motivating Cases

### 2.1 `세 → 三` Ranking Diagnosis

Before this change, `세 → 三` existed only in `dict/kun-attested.tsv` (`pos = det`, `count = 0`), giving it an edge cost of `EDGE_COST (1.0) + native_cost(KunAttested, 0) (4.3) + SHORT_COST (2.5) = 7.8`. Because `RAW_COST = 4.5`, `세 → 三` lost to raw Hangul in compounds (`세번 → 세번`, `세달 → 세달`) and only surfaced when `pairs.rs` forced it for isolated `세` or the 19 entries in `COUNTED`.

Promoting `세	三	det		editorial` (cost `4.0`, removing the duplicate from `dict/kun-attested.tsv` per `no_row_repeats_a_better_tier`) raises `세 → 三` above `RAW_COST` in numeral compounds (`세번 → 三番`) while remaining more expensive than 2-syllable Sino-Korean words (`세상 → 世上`, `세계 → 世界`, `세기 → 世紀`, `세금 → 稅金`, `세수 → 洗手`) and `세요 → 強요`.

### 2.2 `벌 → 套` and 釋讀 / 音讀 Separation

Historical correspondence verified directly in the local Korean Wikisource dump:

- **《重刊老乞大諺解》下 47a (1795)** — `페이지:重刊老乞大諺解 002.pdf/97`:
  - Chinese: `每日脫套換套`
  - Korean: `每日 ᄒᆞᆫ ᄇᆞᆯ 벗고 ᄒᆞᆫ ᄇᆞᆯ 밧고ᄂᆞ니`
- **《老乞大諺解》下 45a (1670)**:
  - Chinese: `每日脫套換套。`
  - Korean: `날마다 ᄒᆞᆫ ᄇᆞᆯ 벗고 ᄒᆞᆫ ᄇᆞᆯ ᄀᆞ라닙ᄂᆞ니`

Evidence classification:
- `벌 → 套` (classifier for sets/outfits): **Evidence C** (strong Chinese–Korean parallel translation correspondence), **Confidence: high**.
- `한벌식 → 一套式`, `두벌식 → 二套式`, `세벌식 → 三套式`, `네벌식 → 四套式`, `반벌식 → 半套式`: **Evidence E** (modern editorial extension from established classifier sense; cf. Fcitx5 Hangul `三套式古文`), **Confidence: high**.

Two general engine rules in `crates/seokdok-core/src/engine.rs` keep all contexts clean without hardcoded exceptions:
1. In `prefer_editorial_word`, when `!self.options.sino_only`, a full-Hanja `Editorial` 訓讀 entry (`二套式`, `三套式`) beats a mixed Hangul+Hanja `editorial-sino.tsv` entry (`두벌式`, `세벌式`). In 音讀 (`sino_only`) mode, `두벌式` and `세벌式` remain first.
2. In `prefer_whole_noun`, an unattested (`count == 0`) `Pos::Bound` entry yields (`+1.1`) when a standalone noun or Sino-Korean word covers the same token (`벌` stays `벌`, `포기` stays `抛棄`, `모금` stays `募金`), while `pairs.rs` promotes the classifier sense after native numerals (`한 벌 → 一 套`, `한 포기 → 一 株`, `한 모금 → 一 口`).

## 3. Historical Source Mining

Mining `重刊老乞大諺解` (1795, 2,769 parallel Chinese–Korean clauses extracted from the local Wikisource dump), `譯語類解` (1690), and `倭語類解` (18C) yielded verified historical correspondences for classifiers and measures:

| Lemma | Historical Form | Hanja | Evidence | Source & Location |
|---|---|---|---|---|
| 벌 | ᄇᆞᆯ | 套 | C | 重刊老乞大諺解 1795, `002.pdf/97`: `每日脫套換套` / `每日ᄒᆞᆫᄇᆞᆯ벗고ᄒᆞᆫᄇᆞᆯ밧고ᄂᆞ니` |
| 무더기 | ᄒᆞᆰ무디 | 堆 | B | 譯語類解 1690, `0001.pdf/17`: `土堆` / `ᄒᆞᆰ무디` |
| 줌 | ᄒᆞᆫ줌 | 抄 / 握 | B | 譯語類解 1690, `0001.pdf/130`: `一抄` / `ᄒᆞᆫ줌`; 倭語類解 18C, `djvu/114`: `一握` |
| 뼘 | ᄒᆞᆫ뽐 | 坼 | B | 譯語類解 1690, `0001.pdf/130`: `一坼` / `ᄒᆞᆫ뽐` |
| 발 (fathom) | 세발 | 託 | B | 譯語類解 1690, `0001.pdf/130`: `三託` / `세발` (kept in review inventory) |
| 덩이 | ᄒᆞᆫ덩이 | 塊 | C | 重刊老乞大諺解 1795, `001.pdf/51`: `一塊大石頭` / `ᄒᆞᆫ덩이큰돌` |
| 무리 | ᄒᆞᆫ무리 | 群 | C | 重刊老乞大諺解 1795, `002.pdf/44`: `一羣羊` / `ᄒᆞᆫ무리羊` |
| 올 | 세오리 | 條 | C | 重刊老乞大諺解 1795, `002.pdf/85`: `三條路` / `세오리길` |
| 술 | 국먹ᄂᆞᆫ술 | 匙 | C | 重刊老乞大諺解 1795, `002.pdf/66`: `湯匙` / `국먹ᄂᆞᆫ술` |
| 걸음 | 여러거름 | 步 | C | 重刊老乞大諺解 1795, `001.pdf/23`: `幾步走` / `여러거름` |

## 4. Before / After Conversion Examples

| Input | Before (釋讀) | After (釋讀) | 音讀 (`sino_only`) |
|---|---|---|---|
| `한 벌` / `두 벌` / `세 벌` / `네 벌` | `한 벌` / `置 벌` / `三 벌` / `汝ㅣ 벌` | `一 套` / `二 套` / `三 套` / `四 套` | unchanged |
| `옷 한 벌` / `양복 두 벌` | `衣 한 벌` / `洋服 置 벌` | `衣 一 套` / `洋服 二 套` | unchanged |
| `수저 한 벌` / `그릇 세 벌` | `柶 한 벌` / `器 三 벌` | `柶 一 套` / `器 三 套` | unchanged |
| `한벌식` / `두벌식` / `세벌식` / `네벌식` / `반벌식` | `한벌식` / `두벌式` / `세벌式` / `네벌식` / `반벌식` | `一套式` / `二套式` / `三套式` / `四套式` / `半套式` | `두벌式` / `세벌式` preserved |
| `벌` / `꿀벌` / `벌집` / `갯벌` | `벌` / `蜜蜂` / `蜂巢` / `갯벌` | `벌` / `蜜蜂` / `蜂巢` / `갯벌` | unchanged |
| `벌에 쏘이다` / `벌을 받다` | `벌에 射이다` / `벌을 受다` | `蜂에 射이다` / `罰을 受다` | unchanged |
| `세번` / `세상` / `세계` / `세기` | `세번` / `世上` / `世界` / `世紀` | `三番` / `世上` / `世界` / `世紀` | unchanged |
| `한 켤레` / `세 켤레` | `한 番` / `三 番` | `一 雙` / `三 雙` | unchanged |
| `한 포기` / `세 포기` / `포기` | `한 抛棄` / `三 抛棄` / `抛棄` | `一 株` / `三 株` / `抛棄` | unchanged |
| `한 모금` / `세 모금` / `모금` | `한 募金` / `三 募金` / `募金` | `一 口` / `三 口` / `募金` | unchanged |
| `군데` / `한 군데` | `穴ㄴ데` / `한 穴ㄴ데` | `處` / `一 處` | unchanged |
| `겹` / `한 겹` | `過` / `한 過` | `重` / `一 重` | unchanged |
| `한 줌` / `한 뼘` | `한 授ㅁ` / `한 뼘` | `一 握` / `一 坼` | unchanged |
| `무더기` / `토막` / `다발` | `株` / `駒` / `把` | `堆` / `段` / `束` | unchanged |
| `지난번` / `한마디` | `지난番` / `한節` | `前番` / `一言` | unchanged |
| `코드` / `코드를` | `코드` (offers `符號`, `代碼`) | `코드` (offers `碼`, `代碼`, `符號`) | `코드` preserved |
| `키` / `단축키` | `키` (offers `丈`, `身長`, `箕`, `舵`) / `短縮키` | `키` (also offers `鍵`) / `短縮키` (offers `短縮鍵`) | `키` preserved |
| `웹사이트` / `사이트` | `웹사이트` (split `웹間트`) / `사이트` (`網站`, `站`) | `웹사이트` (offers `網站`) / `사이트` (`網站`, `站`, `站點`) | preserved |

## 5. Review Inventory

Uncertain, context-dependent, or intentionally Hangul items (`벌` open field, `마리`, `채`, `가지`, `자루` `袋` vs `柄`, `발` fathom `託`, `움큼`, `꾸러미`, `몫`, `길` measure, `살` verb pairs) are recorded in [sense-audit-inventory.tsv](sense-audit-inventory.tsv) with `implementation_status` set to `review` or `kept-hangul`.

## 6. Reproducibility

```bash
python3 tools/audit_senses.py --top-broad 600 --out-json /tmp/audit.json --out-tsv /tmp/audit.tsv
cargo run --release -p seokdok-cli -- check
cargo test --workspace --exclude seokdok-tsf
```
