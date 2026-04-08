//! Distribution and correctness tests for hk-name-gen.
//!
//! These tests verify:
//! 1. Surname frequency distribution is plausible (Chan dominates, roughly census-aligned)
//! 2. Era filtering works — OldHk never yields GenZ-only bigrams
//! 3. Generation is deterministic with a fixed seed
//! 4. Romanization produces non-empty output for known characters
//! 5. English-name mode flags work correctly

use hk_name_gen::{EnglishNameMode, Era, Gender, GenerateParams, Generator, Style};

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn params(birth_year: u16, gender: Gender) -> GenerateParams {
    GenerateParams {
        birth_year,
        gender,
        style: Style::Mainstream,
        english_name_mode: EnglishNameMode::None,
        seed: Some(0xdeadbeef),
    }
}

fn params_seeded(birth_year: u16, gender: Gender, seed: u64) -> GenerateParams {
    GenerateParams {
        birth_year,
        gender,
        style: Style::Mainstream,
        english_name_mode: EnglishNameMode::None,
        seed: Some(seed),
    }
}

// ─── 1. Surname distribution ──────────────────────────────────────────────────

#[test]
fn chan_is_most_common_surname() {
    let gen = Generator::new();
    let p = GenerateParams {
        birth_year: 1985,
        gender: Gender::Male,
        style: Style::Mainstream,
        english_name_mode: EnglishNameMode::None,
        seed: Some(1),
    };
    let n = 10_000usize;
    // Each record gets its own seed derived from the sequence
    let records = gen.many(&p, n);

    let chan_count = records.iter().filter(|r| r.surname_roman == "Chan").count();
    let frac = chan_count as f64 / n as f64;

    // Census: Chan ≈ 11% of HK population.  Our pool gives ~13–14% (weight 712/~5200).
    // Accept 8%–18% to allow for compound-surname bypass and PRNG variance at 10k samples.
    assert!(
        frac >= 0.08 && frac <= 0.18,
        "Chan fraction {:.1}% is out of expected 8–18% range (n={})",
        frac * 100.0,
        n
    );
    println!("Chan fraction: {:.2}%", frac * 100.0);
}

#[test]
fn leung_cheung_lau_in_top5() {
    let gen = Generator::new();
    let p = GenerateParams {
        birth_year: 1980,
        gender: Gender::Female,
        style: Style::Mainstream,
        english_name_mode: EnglishNameMode::None,
        seed: Some(99),
    };
    let records = gen.many(&p, 5_000);

    let top: Vec<String> = {
        let mut counts: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for r in &records {
            *counts.entry(r.surname_roman.as_str()).or_default() += 1;
        }
        let mut v: Vec<(&str, usize)> = counts.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v.into_iter().take(5).map(|(s, _)| s.to_string()).collect()
    };

    for expected in &["Chan", "Leung", "Cheung"] {
        assert!(
            top.contains(&expected.to_string()),
            "{} not found in top-5 surnames: {:?}",
            expected,
            top
        );
    }
}

#[test]
fn no_wu_surname_generated() {
    // "Wu" was removed (Mandarin romanization of 吳, not HK Cantonese).
    // All 吳 entries should now come out as "Ng".
    let gen = Generator::new();
    let p = GenerateParams {
        birth_year: 1970,
        gender: Gender::Male,
        style: Style::Mainstream,
        english_name_mode: EnglishNameMode::None,
        seed: Some(7),
    };
    let records = gen.many(&p, 2_000);
    let wu_count = records.iter().filter(|r| r.surname_roman == "Wu").count();
    assert_eq!(wu_count, 0, "Found {} 'Wu' surnames — should be 0 (merged into Ng)", wu_count);
}

// ─── 2. Era pool correctness ──────────────────────────────────────────────────

/// GenZ-only bigrams (eras: [GenZ] only) must not appear for OldHk names.
/// We check by verifying that old-HK given names never contain 梓軒 / 梓晴 / 子朗 etc.
#[test]
fn old_hk_names_never_contain_genz_only_bigrams() {
    let gen = Generator::new();
    let p = params(1960, Gender::Male);
    let records = gen.many(&p, 2_000);

    // These bigrams are tagged eras: [GenZ] only
    let genz_only = ["梓軒", "梓浚", "梓豪", "梓謙", "子朗", "子揚", "子謙",
                     "梓晴", "梓欣", "梓盈", "梓柔", "思彤", "思柔",
                     "曉盈", "曉恩", "詠晴", "穎晴", "彤欣", "恩晴", "恩欣", "恩盈"];

    for r in &records {
        for bm in &genz_only {
            assert!(
                !r.given_traditional.contains(bm),
                "OldHk name {} contains GenZ-only bigram {}",
                r.name_traditional,
                bm
            );
        }
    }
}

#[test]
fn genz_names_have_plausible_era() {
    let gen = Generator::new();
    let p = params(2002, Gender::Female);
    let records = gen.many(&p, 1_000);
    for r in &records {
        assert_eq!(r.era, Era::GenZ, "birth_year=2002 should always be GenZ");
    }
}

#[test]
fn era_boundaries_are_correct() {
    assert_eq!(Era::from_birth_year(1945), Era::OldHk);
    assert_eq!(Era::from_birth_year(1975), Era::OldHk);
    assert_eq!(Era::from_birth_year(1976), Era::Middle);
    assert_eq!(Era::from_birth_year(1995), Era::Middle);
    assert_eq!(Era::from_birth_year(1996), Era::GenZ);
    assert_eq!(Era::from_birth_year(2010), Era::GenZ);
}

// ─── 3. Determinism ───────────────────────────────────────────────────────────

#[test]
fn same_seed_produces_identical_output() {
    let gen = Generator::new();
    let p = params_seeded(1988, Gender::Female, 12345);
    let a = gen.many(&p, 50);
    let b = gen.many(&p, 50);
    for (i, (ra, rb)) in a.iter().zip(b.iter()).enumerate() {
        assert_eq!(
            ra.name_traditional, rb.name_traditional,
            "Record {} differs: {} vs {}",
            i, ra.name_traditional, rb.name_traditional
        );
    }
}

#[test]
fn different_seeds_produce_different_output() {
    let gen = Generator::new();
    let p1 = params_seeded(1985, Gender::Male, 1);
    let p2 = params_seeded(1985, Gender::Male, 2);
    let a = gen.many(&p1, 20);
    let b = gen.many(&p2, 20);
    let identical = a.iter().zip(b.iter()).all(|(x, y)| x.name_traditional == y.name_traditional);
    assert!(!identical, "Two different seeds produced identical output — PRNG is broken");
}

// ─── 4. Romanization spot-checks ─────────────────────────────────────────────

#[test]
fn romanization_is_non_empty_for_all_generated_names() {
    let gen = Generator::new();
    let configs = [
        (1960u16, Gender::Male),
        (1985,    Gender::Female),
        (2005,    Gender::Male),
        (2005,    Gender::Female),
    ];
    for (year, gender) in configs {
        let p = params(year, gender);
        let records = gen.many(&p, 200);
        for r in &records {
            assert!(!r.surname_roman.is_empty(),   "Empty surname_roman for {}", r.name_traditional);
            assert!(!r.given_roman.is_empty(),     "Empty given_roman for {}", r.name_traditional);
            assert!(!r.name_hkid.is_empty(),       "Empty name_hkid for {}", r.name_traditional);
            assert!(!r.initials.is_empty(),        "Empty initials for {}", r.name_traditional);
        }
    }
}

#[test]
fn hkid_format_is_uppercase_surname_space_given() {
    let gen = Generator::new();
    let p = params(1988, Gender::Male);
    let records = gen.many(&p, 200);
    for r in &records {
        // HKID: "CHAN Tsz Ching"  — surname uppercase, then space, then given
        let parts: Vec<&str> = r.name_hkid.splitn(2, ' ').collect();
        assert_eq!(
            parts.len(), 2,
            "name_hkid '{}' does not have a space separator", r.name_hkid
        );
        let surname_part = parts[0];
        assert_eq!(
            surname_part,
            surname_part.to_uppercase(),
            "Surname part '{}' in name_hkid is not all-uppercase", surname_part
        );
    }
}

// ─── 5. English name mode flags ───────────────────────────────────────────────

#[test]
fn english_name_none_never_produces_english_name() {
    let gen = Generator::new();
    let p = GenerateParams {
        birth_year: 1990,
        gender: Gender::Female,
        style: Style::UpperMiddleInternational,
        english_name_mode: EnglishNameMode::None,
        seed: Some(42),
    };
    let records = gen.many(&p, 500);
    let with_english = records.iter().filter(|r| r.english_name.is_some()).count();
    assert_eq!(with_english, 0, "EnglishNameMode::None produced {} English names", with_english);
}

#[test]
fn english_name_force_always_produces_english_name() {
    let gen = Generator::new();
    let p = GenerateParams {
        birth_year: 1990,
        gender: Gender::Female,
        style: Style::Grassroots,   // lowest probability style
        english_name_mode: EnglishNameMode::Force,
        seed: Some(42),
    };
    let records = gen.many(&p, 200);
    let without_english = records.iter().filter(|r| r.english_name.is_none()).count();
    assert_eq!(without_english, 0, "EnglishNameMode::Force produced {} records without English name", without_english);
}

#[test]
fn english_name_auto_grassroots_rate_is_low() {
    let gen = Generator::new();
    let p = GenerateParams {
        birth_year: 1975,
        gender: Gender::Male,
        style: Style::Grassroots,
        english_name_mode: EnglishNameMode::Auto,
        seed: Some(9999),
    };
    let records = gen.many(&p, 2_000);
    let rate = records.iter().filter(|r| r.english_name.is_some()).count() as f64 / 2000.0;
    // Grassroots target: 20%.  Accept 12–28% for PRNG variance.
    assert!(
        rate >= 0.12 && rate <= 0.28,
        "Grassroots English name rate {:.1}% should be ~20%",
        rate * 100.0
    );
}

#[test]
fn english_name_auto_elite_rate_is_high() {
    let gen = Generator::new();
    let p = GenerateParams {
        birth_year: 1985,
        gender: Gender::Female,
        style: Style::EliteOldMoney,
        english_name_mode: EnglishNameMode::Auto,
        seed: Some(8888),
    };
    let records = gen.many(&p, 2_000);
    let rate = records.iter().filter(|r| r.english_name.is_some()).count() as f64 / 2000.0;
    // Elite target: 90%.  Accept 82–95%.
    assert!(
        rate >= 0.82 && rate <= 0.95,
        "EliteOldMoney English name rate {:.1}% should be ~90%",
        rate * 100.0
    );
}

// ─── 6. Output format completeness ───────────────────────────────────────────

#[test]
fn traditional_and_simplified_differ_for_expected_surnames() {
    // Surnames like 陳/陈, 梁/梁 (梁 is same), 張/张 should differ where applicable.
    let gen = Generator::new();
    let p = params(1985, Gender::Male);
    let records = gen.many(&p, 500);

    // At least some records should have different trad vs simp surname
    let differs = records.iter().filter(|r| r.surname_traditional != r.surname_simplified).count();
    assert!(
        differs > 50,
        "Expected many trad≠simp surname records, got only {} out of 500",
        differs
    );
}

#[test]
fn name_components_are_consistent_with_full_name() {
    let gen = Generator::new();
    let p = params(1990, Gender::Female);
    let records = gen.many(&p, 200);
    for r in &records {
        let expected_trad = format!("{}{}", r.surname_traditional, r.given_traditional);
        assert_eq!(
            r.name_traditional, expected_trad,
            "name_traditional mismatch: {} vs components {}", r.name_traditional, expected_trad
        );
        let expected_simp = format!("{}{}", r.surname_simplified, r.given_simplified);
        assert_eq!(
            r.name_simplified, expected_simp,
            "name_simplified mismatch: {} vs components {}", r.name_simplified, expected_simp
        );
    }
}
