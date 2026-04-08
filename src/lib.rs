//! # hk-name-gen
//!
//! Realistic Hong Kong Chinese name generator.
//!
//! Produces names in Traditional Chinese, Simplified Chinese, HKID romanization,
//! and English-first informal format. Era-aware (born 1945–2015+), style-aware
//! (grassroots / mainstream / international / elite / startup).
//!
//! ## Quick start
//!
//! ```rust,no_run
//! use hk_name_gen::{Generator, GenerateParams, Gender, Style, EnglishNameMode};
//!
//! let gen = Generator::new();
//! let params = GenerateParams {
//!     birth_year: 1988,
//!     gender: Gender::Female,
//!     style: Style::UpperMiddleInternational,
//!     english_name_mode: EnglishNameMode::Force,
//!     seed: Some(42),
//! };
//! let record = gen.one(&params);
//! println!("{} / {} / {}",
//!     record.name_traditional,
//!     record.name_hkid,
//!     record.name_english_first.as_deref().unwrap_or("—"));
//! ```

pub mod data;
pub mod generator;
pub mod pools;
pub mod types;
#[cfg(feature = "python")]
pub mod python;

pub use data::HkRomanDict;
pub use generator::{generate_n, generate_one, generate_one_seeded};
pub use types::{
    EnglishNameMode, Era, Gender, GenerateParams, NameRecord, Style,
};

/// High-level generator handle — loads dictionaries once, reuse for many calls.
pub struct Generator {
    dict: HkRomanDict,
}

impl Generator {
    pub fn new() -> Self {
        Self { dict: HkRomanDict::default() }
    }

    pub fn one(&self, params: &GenerateParams) -> NameRecord {
        generate_one(params, &self.dict)
    }

    pub fn many(&self, params: &GenerateParams, n: usize) -> Vec<NameRecord> {
        generate_n(params, n, &self.dict)
    }
}

impl Default for Generator {
    fn default() -> Self {
        Self::new()
    }
}
