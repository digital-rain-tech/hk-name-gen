# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

`hk-name-gen` is a Rust crate that generates realistic Hong Kong Chinese names across five output formats (Traditional, Simplified, HKID romanization, English-first informal, initials). It is era-aware (birth years 1945–2015+) and style-aware (grassroots / mainstream / international / elite / startup).

Ships as an `rlib` + `cdylib` (for optional PyO3 bindings) and a CLI binary `hk-name-gen`.

## Commands

```bash
cargo build --release
cargo run -- --count 20 --birth-year 1988 --gender female --style international
cargo run -- --preset tvb-barrister --format json
cargo test
cargo test <test_name>          # single test
cargo bench                     # Criterion throughput bench (benches/throughput.rs)
cargo build --features python   # compile the PyO3 bindings
maturin develop --features python   # build and install the Python package locally
```

## Architecture

The codebase is small — read all of `src/` before non-trivial changes. Big picture:

- **`data/hk_gov_romanization.txt`** (~11.6k entries) is embedded at compile time via `include_str!` in `src/data.rs`. No runtime file I/O. A single CJK char may map to multiple romanizations separated by `/`; `HkRomanDict::get_primary()` returns the first variant (stripped of any `,`-suffixed alternatives). `romanize()` is purely char-by-char with space join — it does not use bigram/context awareness.

- **`src/pools.rs`** holds all static name data: single + compound surnames with HK census-proportional weights, gendered given-name bigrams split into `CLASSIC` vs `GENZ` pools, single-char given names, and English name pools (`CLASSIC`/`MODERN`, male/female). Each `Bigram` carries an `eras: &[Era]` whitelist and a `weight: u32`. `style_bigram_boost()` applies multiplicative weight boosts per `(trad, Style)` pair.

- **`src/generator.rs`** is the sampling engine. All randomness flows through a seeded xorshift64 `Rng` for reproducibility (`seed: Some(u64)` → deterministic output). The pipeline:
  1. `Era::from_birth_year()` buckets the year into OldHk / Middle / GenZ.
  2. Gender + era selects a bigram pool (`BIGRAMS_{MALE,FEMALE}_{CLASSIC,GENZ}`).
  3. `weighted_pick_bigram()` filters by era, applies style boost, weighted-draws. Falls back to ignoring the era filter if the filtered pool is empty.
  4. Surname is drawn from `SURNAMES` (+ style-boosted `COMPOUND_SURNAMES` for elite).
  5. English name attachment is gated by `EnglishNameMode` and style-based probability (grassroots 20% → elite 90%).
  6. Romanization is produced by `data::romanize()` on the final Trad string.

- **`src/types.rs`** defines the public API surface: `Era`, `Gender`, `Style`, `EnglishNameMode`, `GenerateParams`, `NameRecord`. `NameRecord` is `Serialize`/`Deserialize` — it's the JSON/JSONL output shape from the CLI.

- **`src/lib.rs`** exposes `Generator` as the reuse-friendly entry point (loads the dict once). Free functions `generate_one` / `generate_n` / `generate_one_seeded` take a borrowed `&HkRomanDict`.

- **`src/python.rs`** holds the PyO3 bindings, compiled only with the `python` feature. It exposes the `Generator` and `NameRecord` classes as `hk_name_gen._hk_name_gen`. The package in `python/hk_name_gen/` re-exports them, and `pyproject.toml` builds it with maturin.

- **`src/cli.rs`** (`[[bin]] hk-name-gen`) wraps the library with clap. Has named `--preset`s (e.g. `tvb-barrister`, `startup-founder`) that override all other flags. Output formats: `table` / `csv` / `json` / `jsonl`.

## Conventions

- Era boundaries are hard-coded in `Era::from_birth_year` (≤1975, 1976–1995, 1996+). Changing these silently re-buckets all pools.
- When adding a bigram, set both `eras` and a realistic `weight` relative to peers in the same pool — weights are not normalized, they feed directly into `weighted_draw`.
- S/T surname pairs in `SURNAMES` are verified against OpenCC `STCharacters.txt` per the comment in `pools.rs:23`. Preserve that invariant.
- When you change the public types in `src/types.rs`, update `src/python.rs` and the type stubs in `python/hk_name_gen/__init__.pyi` to match.
