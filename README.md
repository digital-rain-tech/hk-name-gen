# hk-name-gen

Realistic Hong Kong Chinese name generator — era-aware, style-aware, multi-script output.

Generates HK names across five formats in one pass:

| Format | Example |
| --- | --- |
| Traditional | 陳子晴 |
| Simplified | 陈子晴 |
| HKID romanization | CHAN Tsz Ching |
| English-first informal | Chloe Chan Tsz Ching |
| Initials | CTC |

Names are weighted by HK census surname frequency, filtered by birth-year era (1945–2015+), and shaped by social register (grassroots → elite). All output is reproducible with a seed.

```
$ hk-name-gen --count 5 --birth-year 1988 --gender female --style upper-middle
CHAN Tsz Ching     陳子晴 / 陈子晴    Chloe Chan Tsz Ching    CTC
LEUNG Hiu Tung     梁曉彤 / 梁晓彤    Sophie Leung Hiu Tung   LHT
CHEUNG Si Ying     張思穎 / 张思穎    —                        CSY
...
```

---

## Install

```bash
cargo install hk-name-gen
```

Or add as a library:

```toml
[dependencies]
hk-name-gen = "0.1"
```

Build from source:

```bash
cargo install --path .
```

---

## Quick start (CLI)

```bash
# 10 random names, mainstream style
hk-name-gen --count 10

# Old-HK male, reproducible
hk-name-gen --count 5 --birth-year 1965 --gender male --seed 42

# Gen-Z female, elite register, JSON output
hk-name-gen --count 3 --birth-year 2001 --gender female \
  --style elite-old-money --format json

# Preset: HKU class of 1999
hk-name-gen --preset hku-1999 --count 20
```

### CLI flags

| Flag | Default | Description |
|------|---------|-------------|
| `--count` / `-n` | 1 | Number of names to generate |
| `--birth-year` | 1985 | Sets era bucket (see below) |
| `--gender` | male | `male` \| `female` \| `neutral` |
| `--style` | mainstream | See style table below |
| `--format` | table | `table` \| `json` \| `jsonl` \| `csv` |
| `--seed` | random | Integer seed for reproducible output |
| `--english-name` | auto | `auto` \| `force` \| `none` |
| `--preset` | — | Named shortcut (see presets) |

---

## Output formats

Each generated record carries five name representations:

| Field | Example | Notes |
|-------|---------|-------|
| `name_traditional` | `陳子晴` | Full Traditional Chinese — legal HK name |
| `name_simplified` | `陈子晴` | Simplified Chinese — mainland / cross-border record |
| `name_hkid` | `CHAN Tsz Ching` | HKID card format: UPPERCASE surname + title-case given |
| `name_english_first` | `Chloe Chan Tsz Ching` | Social / business card format (when English name present) |
| `initials` | `CTC` | Cantonese-romanization initials — useful as a join key |

Component fields (`surname_roman`, `given_roman`, `surname_traditional`, etc.) are also exposed for downstream entity-resolution use.

---

## Era buckets

Birth year determines which bigram pools are eligible:

| Era | Birth years | Register | Example given names |
|-----|-------------|----------|---------------------|
| `OldHk` | ≤ 1975 | TVB / family business / Central banker | 志明, 偉強, 美玲, 秀珍 |
| `Middle` | 1976–1995 | HKU/CUHK grad / professional | 家明, 子軒, 子慧, 嘉欣 |
| `GenZ` | ≥ 1996 | International school / startup | 梓軒, 梓晴, 曉恩, 思彤 |

---

## Style modifiers

Style shapes surname weights and bigram boosts:

| Style | English name rate | Character |
|-------|------------------|-----------|
| `grassroots` | 20% | Sham Shui Po / Wong Tai Sin / logistics |
| `mainstream` | 55% | Majority HKer register |
| `upper-middle` | 85% | CDNIS / ESF / HKU / finance family |
| `elite-old-money` | 90% | Barristers / ICAC / old-money — compound surnames boosted |
| `creative-startup` | 75% | Founder / AI Tinkerers / Causeway Bay |

---

## Library usage (Rust)

```rust
use hk_name_gen::{Generator, GenerateParams, Gender, Style, EnglishNameMode};

let gen = Generator::new();
let params = GenerateParams {
    birth_year: 1988,
    gender: Gender::Female,
    style: Style::UpperMiddleInternational,
    english_name_mode: EnglishNameMode::Force,
    seed: Some(42),
};

let record = gen.one(&params);
println!("{} / {} / {}",
    record.name_traditional,
    record.name_hkid,
    record.name_english_first.as_deref().unwrap_or("—"));

// Batch generation (efficient — single PRNG chain)
let records = gen.many(&params, 1_000);
```

`NameRecord` is `Serialize` / `Deserialize`.

---

## Benchmarks

```bash
cargo bench
```

Criterion harness in `benches/throughput.rs` covers `generate_one` and `generate_1000`.

---

## Entity-resolution use case

`hk-name-gen` was built to stress-test entity-resolution pipelines that must link records across:

- HKID romanization (`CHAN Tsz Ching`) vs Simplified Chinese (`陈子晴`)
- Social names (`Chloe Chan`) vs legal names (`陳子晴`)
- Initials-only references (`CTC`) vs full names

A typical benchmark workflow:

```bash
# Generate 100k person records as ground truth
hk-name-gen -n 100000 --format jsonl > ground_truth.jsonl

# Introduce variation (truncation, romanization errors, etc.) in your pipeline
# then evaluate recall/precision against the seed
```

The `seed` field makes generation fully reproducible — regenerate the same population at any time.

---

## Data sources

- **Surname frequencies**: forebears.io/hong-kong + HK Census and Statistics Department
- **Romanization**: HK Government official romanization dictionary (compiled into the binary at build time)
- **Bigram pools**: Curated from cultural naming conventions across three eras
- **English name adoption rate**: ~64% overall, stratified by social register (HK social name surveys)
- S/T pairs verified against OpenCC `STCharacters.txt`

---

## License

Apache-2.0
