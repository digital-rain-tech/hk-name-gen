//! CLI for hk-name-gen.
//!
//! Usage:
//!   hk-name-gen --count 20 --birth-year 1988 --gender female --style international
//!   hk-name-gen --count 100 --format csv --seed 42
//!   hk-name-gen --preset tvb-barrister

use clap::{Parser, ValueEnum};
use hk_name_gen::{EnglishNameMode, Gender, GenerateParams, Generator, Style};

#[derive(Parser)]
#[command(
    name = "hk-name-gen",
    about = "Realistic Hong Kong Chinese name generator",
    long_about = "Generates HK names in Traditional Chinese, Simplified Chinese, HKID romanization,\nand English-first format. Era-aware, style-aware, reproducible with --seed."
)]
struct Cli {
    /// Number of names to generate
    #[arg(short, long, default_value = "10")]
    count: usize,

    /// Birth year (1945–2015). Determines era bucket and bigram pools.
    #[arg(short, long, default_value = "1985")]
    birth_year: u16,

    /// Gender
    #[arg(short, long, value_enum, default_value = "male")]
    gender: CliGender,

    /// Social register / style modifier
    #[arg(short, long, value_enum, default_value = "mainstream")]
    style: CliStyle,

    /// English name mode
    #[arg(long, value_enum, default_value = "auto")]
    english: CliEnglish,

    /// RNG seed for reproducibility (omit for random)
    #[arg(long)]
    seed: Option<u64>,

    /// Output format
    #[arg(short, long, value_enum, default_value = "table")]
    format: CliFormat,

    /// Built-in preset (overrides other options)
    #[arg(long, value_enum)]
    preset: Option<CliPreset>,
}

#[derive(Clone, ValueEnum)]
enum CliGender { Male, Female, Neutral }

#[derive(Clone, ValueEnum)]
enum CliStyle { Grassroots, Mainstream, International, Elite, Startup }

#[derive(Clone, ValueEnum)]
enum CliEnglish { Auto, Force, None }

#[derive(Clone, ValueEnum)]
enum CliFormat { Table, Csv, Json, Jsonl }

#[derive(Clone, ValueEnum)]
enum CliPreset {
    /// Old-HK senior executive (born 1965, male, elite, English forced)
    SeniorExecutive,
    /// Gen Z international school girl (born 2005, female, international, English forced)
    IntlSchoolGirl,
    /// TVB barrister (born 1978, male, elite, English forced)
    TvbBarrister,
    /// Kowloon working family (born 1970, male, grassroots, no English)
    KowloonWorking,
    /// Startup founder (born 1993, male, startup, English auto)
    StartupFounder,
}

fn main() {
    let cli = Cli::parse();

    let params = if let Some(preset) = cli.preset {
        preset_params(preset)
    } else {
        GenerateParams {
            birth_year: cli.birth_year,
            gender: match cli.gender {
                CliGender::Male    => Gender::Male,
                CliGender::Female  => Gender::Female,
                CliGender::Neutral => Gender::Neutral,
            },
            style: match cli.style {
                CliStyle::Grassroots     => Style::Grassroots,
                CliStyle::Mainstream     => Style::Mainstream,
                CliStyle::International  => Style::UpperMiddleInternational,
                CliStyle::Elite          => Style::EliteOldMoney,
                CliStyle::Startup        => Style::CreativeStartup,
            },
            english_name_mode: match cli.english {
                CliEnglish::Auto  => EnglishNameMode::Auto,
                CliEnglish::Force => EnglishNameMode::Force,
                CliEnglish::None  => EnglishNameMode::None,
            },
            seed: cli.seed,
        }
    };

    let gen = Generator::new();
    let records = gen.many(&params, cli.count);

    match cli.format {
        CliFormat::Table => {
            println!("{:<20} {:<24} {:<30} {:<6}",
                "Traditional", "HKID", "English-first", "Init.");
            println!("{}", "-".repeat(84));
            for r in &records {
                println!("{:<20} {:<24} {:<30} {:<6}",
                    r.name_traditional,
                    r.name_hkid,
                    r.name_english_first.as_deref().unwrap_or("—"),
                    r.initials,
                );
            }
        }
        CliFormat::Csv => {
            println!("traditional,simplified,hkid,english_first,initials,birth_year,gender,style");
            for r in &records {
                println!("{},{},{},{},{},{},{:?},{:?}",
                    r.name_traditional, r.name_simplified, r.name_hkid,
                    r.name_english_first.as_deref().unwrap_or(""),
                    r.initials, r.birth_year, r.gender, r.style,
                );
            }
        }
        CliFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&records).unwrap());
        }
        CliFormat::Jsonl => {
            for r in &records {
                println!("{}", serde_json::to_string(r).unwrap());
            }
        }
    }
}

fn preset_params(preset: CliPreset) -> GenerateParams {
    match preset {
        CliPreset::SeniorExecutive => GenerateParams {
            birth_year: 1965, gender: Gender::Male,
            style: Style::EliteOldMoney, english_name_mode: EnglishNameMode::Force, seed: None,
        },
        CliPreset::IntlSchoolGirl => GenerateParams {
            birth_year: 2005, gender: Gender::Female,
            style: Style::UpperMiddleInternational, english_name_mode: EnglishNameMode::Force, seed: None,
        },
        CliPreset::TvbBarrister => GenerateParams {
            birth_year: 1978, gender: Gender::Male,
            style: Style::EliteOldMoney, english_name_mode: EnglishNameMode::Force, seed: None,
        },
        CliPreset::KowloonWorking => GenerateParams {
            birth_year: 1970, gender: Gender::Male,
            style: Style::Grassroots, english_name_mode: EnglishNameMode::None, seed: None,
        },
        CliPreset::StartupFounder => GenerateParams {
            birth_year: 1993, gender: Gender::Male,
            style: Style::CreativeStartup, english_name_mode: EnglishNameMode::Auto, seed: None,
        },
    }
}
