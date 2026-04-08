//! Core types for the HK name generator.

use serde::{Deserialize, Serialize};

/// Birth-year era bucket — determines which bigram pools are eligible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Era {
    /// Born 1945–1975: TVB / Central banker / family business register.
    /// Hallmarks: Wai/Keung/Ka/Kin/Tak + Ming/Wah/Shing, Suk/Mei/Lan/Ping.
    OldHk,
    /// Born 1976–1995: HKU/CUHK grad / professional register.
    /// Hallmarks: Chi/Chun/Ka + Ho/Kit/Him, Man/Wing/Sze + Yi/Yan/Ting.
    Middle,
    /// Born 1996+: international school / startup / AI Tinkerers register.
    /// Hallmarks: Tsz/Hiu/Lok/Hei + Ho/Him/Hei, Tsz/Hiu/Wing/Sze + Yan/Yi/Tung.
    GenZ,
}

impl Era {
    pub fn from_birth_year(year: u16) -> Self {
        match year {
            ..=1975 => Era::OldHk,
            1976..=1995 => Era::Middle,
            _ => Era::GenZ,
        }
    }
}

/// Gender for name generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Gender {
    Male,
    Female,
    /// Uses female pools by default; reserved for future neutral-specific pools.
    Neutral,
}

/// Social register / style modifier — shapes surname and bigram weight boosts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Style {
    /// Sham Shui Po / Wong Tai Sin / family shop / logistics.
    /// Low English name rate (20%). Classic heavy-syllable names.
    Grassroots,
    /// Mainstream HKer — majority register, 55% English name rate.
    Mainstream,
    /// CDNIS / Harrow / ESF / HKU grad / finance family.
    /// High English name rate (85%). Tsz/Hiu/Wing dominant.
    UpperMiddleInternational,
    /// Barristers / ICAC / corporate / old-money families.
    /// Very high English name rate (90%). Compound surnames boosted.
    EliteOldMoney,
    /// Founder / AI Tinkerers / Causeway Bay creative.
    /// 75% English name rate. Gen Y/Z bigrams dominant.
    CreativeStartup,
}

/// A generated HK name record in all output formats.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NameRecord {
    // ── Identity
    pub birth_year: u16,
    pub gender: Gender,
    pub style: Style,
    pub era: Era,

    // ── Format 1: Traditional CJK — full legal Chinese name
    /// e.g. "陳子晴"
    pub name_traditional: String,

    // ── Format 2: Simplified CJK — mainland / cross-border record
    /// e.g. "陈子晴"
    pub name_simplified: String,

    // ── Format 3: HKID romanization — uppercase surname, title-case given
    /// e.g. "CHAN Tsz Ching"
    pub name_hkid: String,

    // ── Format 4: English-first informal (if English name present)
    /// e.g. "Chloe Chan Tsz Ching"
    pub name_english_first: Option<String>,

    // ── Format 5: Cantonese initials (surname initial + given syllable initials)
    /// e.g. "CTC" for Chan Tsz Ching
    pub initials: String,

    // ── Components (for downstream use / entity resolution)
    pub surname_traditional: String,
    pub surname_simplified: String,
    pub surname_roman: String,
    pub given_traditional: String,
    pub given_simplified: String,
    pub given_roman: String,
    pub english_name: Option<String>,
}

/// Parameters for name generation.
#[derive(Debug, Clone)]
pub struct GenerateParams {
    pub birth_year: u16,
    pub gender: Gender,
    pub style: Style,
    pub english_name_mode: EnglishNameMode,
    pub seed: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnglishNameMode {
    /// Use style-based probability (default).
    Auto,
    /// Always include an English name.
    Force,
    /// Never include an English name.
    None,
}

impl Default for GenerateParams {
    fn default() -> Self {
        Self {
            birth_year: 1985,
            gender: Gender::Male,
            style: Style::Mainstream,
            english_name_mode: EnglishNameMode::Auto,
            seed: None,
        }
    }
}
