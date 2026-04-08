//! Embedded dictionary data — HK Government romanization.
//!
//! The romanization data is embedded at compile time from
//! `data/hk_gov_romanization.txt` (11,612 CJK characters).
//! No runtime file I/O is required.

use std::collections::HashMap;

static HK_ROMAN_RAW: &str = include_str!("../data/hk_gov_romanization.txt");

/// Maps Traditional Chinese characters to their HK Government romanization(s).
///
/// A single character may have multiple romanizations (e.g. 和 = wo4/hwo/wo).
/// `get_primary()` returns the most common variant.
pub struct HkRomanDict {
    char_to_roman: HashMap<char, Vec<String>>,
    roman_to_chars: HashMap<String, Vec<char>>,
}

impl HkRomanDict {
    pub fn load() -> Self {
        let mut char_to_roman: HashMap<char, Vec<String>> = HashMap::new();
        let mut roman_to_chars: HashMap<String, Vec<char>> = HashMap::new();

        for line in HK_ROMAN_RAW.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.splitn(2, '\t');
            let cjk_part = match parts.next() {
                Some(s) => s.trim(),
                None => continue,
            };
            let roman_part = match parts.next() {
                Some(s) => s.trim(),
                None => continue,
            };
            let ch = match cjk_part.chars().next() {
                Some(c) => c,
                None => continue,
            };
            // Multiple romanizations separated by '/'
            for roman in roman_part.split('/') {
                let roman = roman.trim().to_string();
                if roman.is_empty() {
                    continue;
                }
                char_to_roman.entry(ch).or_default().push(roman.clone());
                roman_to_chars.entry(roman).or_default().push(ch);
            }
        }

        Self { char_to_roman, roman_to_chars }
    }

    /// Primary (first listed) HK Gov romanization for a character, or None.
    /// Returns only the first variant (before any comma) for clean output.
    pub fn get_primary(&self, ch: char) -> Option<&str> {
        self.char_to_roman
            .get(&ch)
            .and_then(|v| v.first())
            .map(|s| s.split(',').next().unwrap_or(s.as_str()).trim())
    }

    /// All romanizations for a character.
    pub fn get_all(&self, ch: char) -> &[String] {
        self.char_to_roman.get(&ch).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// Characters that have this romanization.
    pub fn chars_for(&self, roman: &str) -> &[char] {
        self.roman_to_chars.get(roman).map(|v| v.as_slice()).unwrap_or(&[])
    }
}

impl Default for HkRomanDict {
    fn default() -> Self {
        Self::load()
    }
}

/// Romanize a Traditional Chinese string using HK Gov convention.
///
/// Each character is looked up in `HkRomanDict`; the primary variant is used,
/// capitalized. Characters not in the dictionary fall back to their Unicode
/// scalar as a string. Tokens are joined with spaces.
///
/// # Example
/// ```
/// let dict = hk_name_gen::data::HkRomanDict::default();
/// let roman = hk_name_gen::data::romanize("志明", &dict);
/// assert_eq!(roman, "Chi Ming");
/// ```
pub fn romanize(chars: &str, dict: &HkRomanDict) -> String {
    chars
        .chars()
        .map(|c| {
            dict.get_primary(c)
                .map(|r| {
                    let mut s = r.to_string();
                    if let Some(first) = s.get_mut(0..1) {
                        first.make_ascii_uppercase();
                    }
                    s
                })
                .unwrap_or_else(|| c.to_string())
        })
        .collect::<Vec<_>>()
        .join(" ")
}
