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

## Install

```toml
[dependencies]
hk-name-gen = "0.1"
```

Or build the CLI:

```bash
cargo install --path .
```

## Library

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

let batch = gen.many(&params, 1000);
```

`NameRecord` is `Serialize` / `Deserialize`.

## CLI

```bash
hk-name-gen --count 20 --birth-year 1988 --gender female --style international
hk-name-gen --count 100 --format csv --seed 42
hk-name-gen --preset tvb-barrister
```

Flags:

- `--birth-year 1945..=2015` — determines era bucket
- `--gender male|female|neutral`
- `--style grassroots|mainstream|international|elite|startup`
- `--english auto|force|none`
- `--format table|csv|json|jsonl`
- `--seed <u64>` — reproducible output
- `--preset senior-executive|intl-school-girl|tvb-barrister|kowloon-working|startup-founder`

## How it works

**Era buckets** (from birth year):

- **OldHk** — born 1945–1975. Wai / Keung / Ka / Kin / Tak + Ming / Wah / Shing, Suk / Mei / Lan / Ping.
- **Middle** — born 1976–1995. Chi / Chun / Ka + Ho / Kit / Him, Man / Wing / Sze + Yi / Yan / Ting.
- **GenZ** — born 1996+. Tsz / Hiu / Lok / Hei + Ho / Him / Hei, Tsz / Hiu / Wing / Sze + Yan / Yi / Tung.

**Styles** adjust surname/bigram weights and English-name adoption rate:

| Style | English rate | Flavor |
| --- | --- | --- |
| Grassroots | 20% | Sham Shui Po / family shop / logistics |
| Mainstream | 55% | Majority HK register |
| UpperMiddleInternational | 85% | CDNIS / Harrow / ESF / HKU |
| EliteOldMoney | 90% | Barristers / corporate / old-money, compound surnames boosted |
| CreativeStartup | 75% | Founder / AI Tinkerers / Causeway Bay creative |

**Romanization** uses the HK Government convention. 11,611 CJK characters are embedded from `data/hk_gov_romanization.txt` at compile time — no runtime file I/O.

## Data sources

- Surname frequencies: forebears.io/hong-kong + HK Census and Statistics Department
- S/T pairs verified against OpenCC `STCharacters.txt`
- English name adoption baseline: HK social name surveys (~64% overall)

## Benchmarks

```bash
cargo bench
```

Criterion harness in `benches/throughput.rs` covers `generate_one` and `generate_1000`.

## License

Apache-2.0
