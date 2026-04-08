//! Core name generation logic.
//!
//! Weighted sampling with era filtering and style boosts.
//! All randomness flows through a seeded xorshift64 PRNG for reproducibility.

use crate::data::{romanize, HkRomanDict};
use crate::pools::{
    self, Bigram, BIGRAMS_FEMALE_CLASSIC, BIGRAMS_FEMALE_GENZ,
    BIGRAMS_MALE_CLASSIC, BIGRAMS_MALE_GENZ, COMPOUND_SURNAMES,
    ENGLISH_FEMALE_CLASSIC, ENGLISH_FEMALE_MODERN,
    ENGLISH_MALE_CLASSIC, ENGLISH_MALE_MODERN,
    SINGLE_FEMALE, SINGLE_MALE, SURNAMES,
};
use crate::types::{
    EnglishNameMode, Era, Gender, GenerateParams, NameRecord, Style,
};

// ─── PRNG ─────────────────────────────────────────────────────────────────────

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        // Ensure seed is non-zero
        Self(if seed == 0 { 0x9e3779b97f4a7c15 } else { seed })
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn next_f64(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn pick(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

// ─── Weighted selection ───────────────────────────────────────────────────────

fn weighted_pick_bigram<'a>(
    pool: &'a [Bigram],
    era: Era,
    style: Style,
    rng: &mut Rng,
) -> Option<&'a Bigram> {
    // Build adjusted weights: filter to era, apply style boost
    let scored: Vec<(&Bigram, u64)> = pool
        .iter()
        .filter(|b| b.eras.contains(&era))
        .map(|b| {
            let boost = pools::style_bigram_boost(b.trad, style);
            let w = (b.weight as f64 * boost).round() as u64;
            (b, w.max(1))
        })
        .collect();

    if scored.is_empty() {
        // Fallback: ignore era filter if pool is empty for this era
        let scored_fallback: Vec<(&Bigram, u64)> = pool
            .iter()
            .map(|b| {
                let boost = pools::style_bigram_boost(b.trad, style);
                let w = (b.weight as f64 * boost).round() as u64;
                (b, w.max(1))
            })
            .collect();
        return weighted_draw(&scored_fallback, rng);
    }

    weighted_draw(&scored, rng)
}

fn weighted_draw<'a>(scored: &[(&'a Bigram, u64)], rng: &mut Rng) -> Option<&'a Bigram> {
    let total: u64 = scored.iter().map(|(_, w)| w).sum();
    if total == 0 {
        return None;
    }
    let mut pick = rng.next() % total;
    for (b, w) in scored {
        if pick < *w {
            return Some(b);
        }
        pick -= w;
    }
    scored.last().map(|(b, _)| *b)
}

fn weighted_pick_surname(style: Style, rng: &mut Rng) -> (String, String, String) {
    // 2% chance of compound surname
    if rng.next() % 100 < 2 {
        let idx = rng.pick(COMPOUND_SURNAMES.len());
        let (roman, trad, simp, _) = COMPOUND_SURNAMES[idx];
        return (roman.to_string(), trad.to_string(), simp.to_string());
    }

    let boost_adjusted: Vec<u32> = SURNAMES
        .iter()
        .map(|(roman, _, _, w)| {
            let boost = pools::style_surname_boost(roman, style);
            ((*w as f64) * boost).round() as u32
        })
        .collect();

    let adj_total: u32 = boost_adjusted.iter().sum();
    let mut pick = (rng.next() % adj_total as u64) as u32;
    for (i, &w) in boost_adjusted.iter().enumerate() {
        if pick < w {
            let &(roman, trad, simp, _) = &SURNAMES[i];
            return (roman.to_string(), trad.to_string(), simp.to_string());
        }
        pick -= w;
    }
    let &(roman, trad, simp, _) = &SURNAMES[0];
    (roman.to_string(), trad.to_string(), simp.to_string())
}

fn pick_english_name(gender: Gender, birth_year: u16, rng: &mut Rng) -> String {
    let modern = birth_year >= 1985;
    let pool: &[(&str, u32)] = match (gender, modern) {
        (Gender::Male, false)             => ENGLISH_MALE_CLASSIC,
        (Gender::Male, true)              => ENGLISH_MALE_MODERN,
        (Gender::Female | Gender::Neutral, false) => ENGLISH_FEMALE_CLASSIC,
        (Gender::Female | Gender::Neutral, true)  => ENGLISH_FEMALE_MODERN,
    };
    let total: u32 = pool.iter().map(|(_, w)| w).sum();
    let mut pick = (rng.next() % total as u64) as u32;
    for (name, w) in pool {
        if pick < *w {
            return name.to_string();
        }
        pick -= w;
    }
    pool[0].0.to_string()
}

// ─── Given name selection ─────────────────────────────────────────────────────

struct GivenName {
    trad: String,
    simp: String,
}

fn pick_given_name(gender: Gender, era: Era, style: Style, rng: &mut Rng) -> GivenName {
    // 15% single-character, 85% bigram (per NCIIC empirical data)
    if rng.next() % 100 < 15 {
        let pool = match gender {
            Gender::Male              => SINGLE_MALE,
            Gender::Female | Gender::Neutral => SINGLE_FEMALE,
        };
        let (trad, simp) = pool[rng.pick(pool.len())];
        return GivenName { trad: trad.to_string(), simp: simp.to_string() };
    }

    // For Gen Z era: 30% chance of Gen Z pool, 70% classic.
    // For older eras: 100% classic (Gen Z pool filtered by era anyway).
    let use_genz_pool = era == Era::GenZ && rng.next() % 100 < 30;

    let bigram = match (gender, use_genz_pool) {
        (Gender::Male, false)                              => weighted_pick_bigram(BIGRAMS_MALE_CLASSIC, era, style, rng),
        (Gender::Male, true)                               => weighted_pick_bigram(BIGRAMS_MALE_GENZ, era, style, rng),
        (Gender::Female | Gender::Neutral, false)          => weighted_pick_bigram(BIGRAMS_FEMALE_CLASSIC, era, style, rng),
        (Gender::Female | Gender::Neutral, true)           => weighted_pick_bigram(BIGRAMS_FEMALE_GENZ, era, style, rng),
    };

    match bigram {
        Some(b) => GivenName { trad: b.trad.to_string(), simp: b.simp.to_string() },
        None => GivenName { trad: "志明".to_string(), simp: "志明".to_string() }, // safe fallback
    }
}

// ─── Initials ─────────────────────────────────────────────────────────────────

fn compute_initials(surname_roman: &str, given_roman: &str) -> String {
    let mut initials = String::new();
    // First character of each token in surname (handles "Au Yeung" → "AY")
    for token in surname_roman.split_whitespace() {
        if let Some(c) = token.chars().next() {
            initials.push(c.to_ascii_uppercase());
        }
    }
    // First character of each token in given name
    for token in given_roman.split_whitespace() {
        if let Some(c) = token.chars().next() {
            initials.push(c.to_ascii_uppercase());
        }
    }
    initials
}

// ─── Public API ───────────────────────────────────────────────────────────────

/// Generate a single `NameRecord`.
pub fn generate_one(params: &GenerateParams, dict: &HkRomanDict) -> NameRecord {
    let seed = params.seed.unwrap_or_else(|| {
        // Simple time-based seed when none provided
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(12345)
    });
    generate_one_seeded(params, dict, seed)
}

/// Generate a single `NameRecord` with an explicit PRNG seed.
pub fn generate_one_seeded(params: &GenerateParams, dict: &HkRomanDict, seed: u64) -> NameRecord {
    let mut rng = Rng::new(seed);
    generate_with_rng(params, dict, &mut rng)
}

/// Generate N records. If `params.seed` is set, generation is deterministic.
pub fn generate_n(params: &GenerateParams, n: usize, dict: &HkRomanDict) -> Vec<NameRecord> {
    let base_seed = params.seed.unwrap_or_else(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(42)
    });
    let mut rng = Rng::new(base_seed);
    (0..n).map(|_| generate_with_rng(params, dict, &mut rng)).collect()
}

fn generate_with_rng(params: &GenerateParams, dict: &HkRomanDict, rng: &mut Rng) -> NameRecord {
    let era = Era::from_birth_year(params.birth_year);

    // ── Surname
    let (surname_roman, surname_trad, surname_simp) =
        weighted_pick_surname(params.style, rng);

    // ── Given name
    let given = pick_given_name(params.gender, era, params.style, rng);
    let given_roman = romanize(&given.trad, dict);

    // ── English name
    let english_name = match params.english_name_mode {
        EnglishNameMode::None => None,
        EnglishNameMode::Force => Some(pick_english_name(params.gender, params.birth_year, rng)),
        EnglishNameMode::Auto => {
            let prob = pools::english_name_probability(params.style);
            if rng.next_f64() < prob {
                Some(pick_english_name(params.gender, params.birth_year, rng))
            } else {
                None
            }
        }
    };

    // ── Assemble output formats
    let name_traditional = format!("{}{}", surname_trad, given.trad);
    let name_simplified = format!("{}{}", surname_simp, given.simp);
    let hkid_given = given_roman.clone();
    let name_hkid = format!("{} {}", surname_roman.to_uppercase(), hkid_given);

    let name_english_first = english_name.as_ref().map(|eng| {
        format!("{} {} {}", eng, surname_roman, given_roman)
    });

    let initials = compute_initials(&surname_roman, &given_roman);

    NameRecord {
        birth_year: params.birth_year,
        gender: params.gender,
        style: params.style,
        era,
        name_traditional,
        name_simplified,
        name_hkid,
        name_english_first,
        initials,
        surname_traditional: surname_trad,
        surname_simplified: surname_simp,
        surname_roman,
        given_traditional: given.trad,
        given_simplified: given.simp,
        given_roman,
        english_name,
    }
}
