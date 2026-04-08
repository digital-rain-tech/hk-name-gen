//! Name pools — surnames, given-name bigrams, single-char names, English names.
//!
//! All pools are static data. Era, gender, and style filters are applied
//! at generation time by `generator.rs`.
//!
//! ## Era buckets
//! - `OldHk`   : born 1945–1975 — TVB / Central banker / family business register
//! - `Middle`  : born 1976–1995 — HKU/CUHK grad / professional register
//! - `GenZ`    : born 1996+     — international school / startup / Tsz-Hiu-Wing register
//!
//! ## Sources
//! - Surname frequencies: forebears.io/hong-kong + HK Census and Statistics Department
//! - Bigram pools: curated from cultural naming conventions; see ADR-023
//! - English names: HK social name surveys (64% English name adoption rate)

use crate::types::{Era, Style};

// ─── Surnames ────────────────────────────────────────────────────────────────

/// Single-character surnames: (romanized, traditional, simplified, weight).
/// Weights are proportional to HK census frequencies (Chan ≈ 11% of population).
/// Source: forebears.io/hong-kong, globalsurnames.com/en/hk
/// S/T pairs verified against OpenCC STCharacters.txt.
pub const SURNAMES: &[(&str, char, char, u32)] = &[
    //         Roman      Trad  Simp  Weight
    ("Chan",   '陳', '陈', 712), ("Leung",  '梁', '梁', 321), ("Cheung", '張', '张', 282),
    ("Lau",    '劉', '刘', 252), ("Li",     '李', '李', 225), ("Cheng",  '鄭', '郑', 178),
    ("Lai",    '賴', '赖', 153), ("Yeung",  '楊', '杨', 146), ("Tang",   '鄧', '邓', 140),
    ("Chow",   '周', '周', 130), ("Fung",   '馮', '冯', 121), ("Tsang",  '曾', '曾', 119),
    ("Kwok",   '郭', '郭', 113), ("Yu",     '余', '余', 109), ("Ho",     '何', '何',  90),
    ("Chu",    '朱', '朱',  95), ("Tse",    '謝', '谢',  95), ("Yip",    '葉', '叶',  93),
    ("Law",    '羅', '罗',  91), ("Hui",    '許', '许',  86), ("Wong",   '黃', '黄',  87),
    ("Mak",    '麥', '麦',  81), ("Yuen",   '袁', '袁',  80), ("Ngan",   '顏', '颜',  45),
    ("Chiu",   '趙', '赵',  78), ("Choi",   '蔡', '蔡',  78), ("So",     '蘇', '苏',  77),
    ("Poon",   '潘', '潘',  73), ("Ma",     '馬', '马',  70), ("Kwan",   '關', '关',  70),
    ("Hung",   '洪', '洪',  60), ("Wan",    '溫', '温',  61), ("Lui",    '呂', '吕',  59),
    ("Tong",   '湯', '汤',  59), ("Siu",    '蕭', '萧',  59), ("Tam",    '譚', '谭',  55),
    ("Pang",   '彭', '彭',  52), ("Lo",     '羅', '罗',  50), ("Lam",    '林', '林',  43),
    ("Mok",    '莫', '莫',  43), ("Ko",     '高', '高',  42), ("Kwong",  '鄺', '邝',  41),
    ("Luk",    '陸', '陆',  38), ("Ng",     '吳', '吴', 118), ("Sit",    '薛', '薛',  30),
    ("Lok",    '駱', '骆',  25), ("Kam",    '甘', '甘',  20), ("Shek",   '石', '石',  20),
    ("Fu",     '傅', '傅',  18), ("On",     '安', '安',  15),
];

/// Compound surnames: (romanized, traditional, simplified, weight).
/// Rare but distinctive — ~2% of HK population combined.
pub const COMPOUND_SURNAMES: &[(&str, &str, &str, u32)] = &[
    ("Au Yeung",    "歐陽", "欧阳", 8),
    ("Szeto",       "司徒", "司徒", 5),
    ("Sheung Kwun", "上官", "上官", 2),
];

// ─── Given-name bigrams ───────────────────────────────────────────────────────

/// A curated given-name bigram.
/// Traditional and Simplified strings are stored as pairs; romanization is
/// derived at output time via `data::romanize()`.
pub struct Bigram {
    pub trad: &'static str,
    pub simp: &'static str,
    /// Which eras this bigram is appropriate for. Multiple eras allowed for
    /// timeless names (e.g. 志明 suits all three eras).
    pub eras: &'static [Era],
    /// Base sampling weight.
    pub weight: u32,
}

/// Male bigrams — classic/old-HK register (all eras, peak in OldHk/Middle).
pub const BIGRAMS_MALE_CLASSIC: &[Bigram] = &[
    // 志-series (志 = ambition — timeless, peaks old-HK)
    Bigram { trad: "志明", simp: "志明", eras: &[Era::OldHk, Era::Middle, Era::GenZ], weight: 8 },
    Bigram { trad: "志偉", simp: "志伟", eras: &[Era::OldHk, Era::Middle, Era::GenZ], weight: 7 },
    Bigram { trad: "志強", simp: "志强", eras: &[Era::OldHk, Era::Middle],            weight: 7 },
    Bigram { trad: "志華", simp: "志华", eras: &[Era::OldHk, Era::Middle],            weight: 6 },
    Bigram { trad: "志國", simp: "志国", eras: &[Era::OldHk, Era::Middle],            weight: 5 },
    Bigram { trad: "志賢", simp: "志贤", eras: &[Era::OldHk, Era::Middle],            weight: 5 },
    Bigram { trad: "志豪", simp: "志豪", eras: &[Era::OldHk, Era::Middle],            weight: 4 },
    // 家-series (家 = family — Middle era peak)
    Bigram { trad: "家明", simp: "家明", eras: &[Era::Middle, Era::GenZ],             weight: 7 },
    Bigram { trad: "家偉", simp: "家伟", eras: &[Era::Middle, Era::GenZ],             weight: 6 },
    Bigram { trad: "家俊", simp: "家俊", eras: &[Era::Middle, Era::GenZ],             weight: 6 },
    Bigram { trad: "家樂", simp: "家乐", eras: &[Era::Middle, Era::GenZ],             weight: 5 },
    Bigram { trad: "家輝", simp: "家辉", eras: &[Era::Middle],                        weight: 5 },
    Bigram { trad: "家豪", simp: "家豪", eras: &[Era::Middle],                        weight: 4 },
    // 建-series (建 = build — old-HK professional)
    Bigram { trad: "建明", simp: "建明", eras: &[Era::OldHk, Era::Middle],            weight: 6 },
    Bigram { trad: "建偉", simp: "建伟", eras: &[Era::OldHk, Era::Middle],            weight: 5 },
    Bigram { trad: "建國", simp: "建国", eras: &[Era::OldHk],                         weight: 6 },
    Bigram { trad: "建華", simp: "建华", eras: &[Era::OldHk],                         weight: 5 },
    // 偉-series (偉 = great — old-HK dominant)
    Bigram { trad: "偉明", simp: "伟明", eras: &[Era::OldHk, Era::Middle],            weight: 7 },
    Bigram { trad: "偉強", simp: "伟强", eras: &[Era::OldHk],                         weight: 6 },
    Bigram { trad: "偉文", simp: "伟文", eras: &[Era::OldHk],                         weight: 5 },
    Bigram { trad: "偉華", simp: "伟华", eras: &[Era::OldHk],                         weight: 5 },
    // 俊-series (俊 = talented)
    Bigram { trad: "俊傑", simp: "俊杰", eras: &[Era::Middle, Era::GenZ],             weight: 6 },
    Bigram { trad: "俊明", simp: "俊明", eras: &[Era::Middle],                        weight: 5 },
    Bigram { trad: "俊偉", simp: "俊伟", eras: &[Era::Middle],                        weight: 5 },
    Bigram { trad: "俊賢", simp: "俊贤", eras: &[Era::Middle, Era::GenZ],             weight: 5 },
    // 浩-series (浩 = vast)
    Bigram { trad: "浩然", simp: "浩然", eras: &[Era::Middle, Era::GenZ],             weight: 6 },
    Bigram { trad: "浩明", simp: "浩明", eras: &[Era::Middle],                        weight: 5 },
    // 嘉-series (嘉 = praiseworthy)
    Bigram { trad: "嘉明", simp: "嘉明", eras: &[Era::Middle, Era::GenZ],             weight: 5 },
    Bigram { trad: "嘉俊", simp: "嘉俊", eras: &[Era::Middle, Era::GenZ],             weight: 5 },
    Bigram { trad: "嘉豪", simp: "嘉豪", eras: &[Era::Middle, Era::GenZ],             weight: 4 },
    // 大-series (大 = great — old-HK)
    Bigram { trad: "大文", simp: "大文", eras: &[Era::OldHk],                         weight: 6 },
    Bigram { trad: "大明", simp: "大明", eras: &[Era::OldHk],                         weight: 5 },
    Bigram { trad: "大偉", simp: "大伟", eras: &[Era::OldHk],                         weight: 5 },
    // 永-series (永 = eternal — old-HK)
    Bigram { trad: "永明", simp: "永明", eras: &[Era::OldHk, Era::Middle],            weight: 5 },
    Bigram { trad: "永強", simp: "永强", eras: &[Era::OldHk],                         weight: 5 },
    // 德-series (德 = virtue — old-HK)
    Bigram { trad: "德明", simp: "德明", eras: &[Era::OldHk],                         weight: 5 },
    Bigram { trad: "德華", simp: "德华", eras: &[Era::OldHk],                         weight: 5 },
    // 國-series (國 = nation — old-HK)
    Bigram { trad: "國明", simp: "国明", eras: &[Era::OldHk],                         weight: 5 },
    Bigram { trad: "國華", simp: "国华", eras: &[Era::OldHk],                         weight: 5 },
    // 文-series (文 = culture)
    Bigram { trad: "文明", simp: "文明", eras: &[Era::OldHk, Era::Middle],            weight: 5 },
    Bigram { trad: "文偉", simp: "文伟", eras: &[Era::OldHk, Era::Middle],            weight: 4 },
    Bigram { trad: "文傑", simp: "文杰", eras: &[Era::Middle],                        weight: 5 },
    // Miscellaneous classic
    Bigram { trad: "健明", simp: "健明", eras: &[Era::OldHk, Era::Middle],            weight: 5 },
    Bigram { trad: "成明", simp: "成明", eras: &[Era::OldHk, Era::Middle],            weight: 4 },
    Bigram { trad: "裕明", simp: "裕明", eras: &[Era::OldHk, Era::Middle],            weight: 4 },
    Bigram { trad: "富強", simp: "富强", eras: &[Era::OldHk],                         weight: 4 },
    Bigram { trad: "傑明", simp: "杰明", eras: &[Era::Middle],                        weight: 4 },
    Bigram { trad: "昌明", simp: "昌明", eras: &[Era::OldHk],                         weight: 4 },
    Bigram { trad: "立志", simp: "立志", eras: &[Era::OldHk, Era::Middle],            weight: 4 },
    Bigram { trad: "子聰", simp: "子聪", eras: &[Era::Middle, Era::GenZ],             weight: 5 },
];

/// Male bigrams — Gen Y/Z register (Tsz/Hiu/Lok/Hei series, born 1990+).
pub const BIGRAMS_MALE_GENZ: &[Bigram] = &[
    // 子-series (Tsz — noble/scholarly, peak Gen Y/Z)
    Bigram { trad: "子軒", simp: "子轩", eras: &[Era::Middle, Era::GenZ], weight: 8 },
    Bigram { trad: "子健", simp: "子健", eras: &[Era::Middle, Era::GenZ], weight: 6 },
    Bigram { trad: "子朗", simp: "子朗", eras: &[Era::GenZ],              weight: 5 },
    Bigram { trad: "子揚", simp: "子扬", eras: &[Era::GenZ],              weight: 5 },
    Bigram { trad: "子謙", simp: "子谦", eras: &[Era::GenZ],              weight: 5 },
    // 梓-series (Tsz/Zi — talented, very Gen Z)
    Bigram { trad: "梓軒", simp: "梓轩", eras: &[Era::GenZ],              weight: 8 },
    Bigram { trad: "梓浚", simp: "梓浚", eras: &[Era::GenZ],              weight: 5 },
    Bigram { trad: "梓豪", simp: "梓豪", eras: &[Era::GenZ],              weight: 5 },
    Bigram { trad: "梓謙", simp: "梓谦", eras: &[Era::GenZ],              weight: 4 },
    // 樂-series (Lok — happy, very common Gen Y)
    Bigram { trad: "樂謙", simp: "乐谦", eras: &[Era::Middle, Era::GenZ], weight: 6 },
    Bigram { trad: "樂天", simp: "乐天", eras: &[Era::GenZ],              weight: 5 },
    Bigram { trad: "樂軒", simp: "乐轩", eras: &[Era::GenZ],              weight: 5 },
    // 曉-series (Hiu — dawn/knowing)
    Bigram { trad: "曉明", simp: "晓明", eras: &[Era::Middle, Era::GenZ], weight: 6 },
    Bigram { trad: "曉峰", simp: "晓峰", eras: &[Era::Middle, Era::GenZ], weight: 5 },
    Bigram { trad: "曉軒", simp: "晓轩", eras: &[Era::GenZ],              weight: 5 },
    // 錦/穎-series (modern professional)
    Bigram { trad: "錦輝", simp: "锦辉", eras: &[Era::Middle, Era::GenZ], weight: 5 },
    Bigram { trad: "穎謙", simp: "颖谦", eras: &[Era::GenZ],              weight: 4 },
    // Cross-era popular
    Bigram { trad: "雄偉", simp: "雄伟", eras: &[Era::OldHk, Era::Middle], weight: 5 },
    Bigram { trad: "廷輝", simp: "廷辉", eras: &[Era::Middle, Era::GenZ],  weight: 4 },
    Bigram { trad: "銘輝", simp: "铭辉", eras: &[Era::Middle, Era::GenZ],  weight: 4 },
];

/// Female bigrams — classic/old-HK register.
pub const BIGRAMS_FEMALE_CLASSIC: &[Bigram] = &[
    // 慧-series (慧 = wisdom)
    Bigram { trad: "慧玲", simp: "慧玲", eras: &[Era::OldHk, Era::Middle, Era::GenZ], weight: 7 },
    Bigram { trad: "慧敏", simp: "慧敏", eras: &[Era::OldHk, Era::Middle],            weight: 6 },
    Bigram { trad: "慧芳", simp: "慧芳", eras: &[Era::OldHk, Era::Middle],            weight: 6 },
    Bigram { trad: "慧雯", simp: "慧雯", eras: &[Era::Middle, Era::GenZ],             weight: 5 },
    Bigram { trad: "慧儀", simp: "慧仪", eras: &[Era::Middle, Era::GenZ],             weight: 5 },
    // 美-series (美 = beautiful)
    Bigram { trad: "美玲", simp: "美玲", eras: &[Era::OldHk, Era::Middle, Era::GenZ], weight: 7 },
    Bigram { trad: "美珍", simp: "美珍", eras: &[Era::OldHk, Era::Middle],            weight: 6 },
    Bigram { trad: "美芳", simp: "美芳", eras: &[Era::OldHk, Era::Middle],            weight: 5 },
    Bigram { trad: "美儀", simp: "美仪", eras: &[Era::Middle, Era::GenZ],             weight: 5 },
    // 麗-series (麗 = radiant)
    Bigram { trad: "麗明", simp: "丽明", eras: &[Era::OldHk, Era::Middle],            weight: 6 },
    Bigram { trad: "麗珍", simp: "丽珍", eras: &[Era::OldHk],                         weight: 6 },
    Bigram { trad: "麗芳", simp: "丽芳", eras: &[Era::OldHk],                         weight: 5 },
    Bigram { trad: "麗儀", simp: "丽仪", eras: &[Era::OldHk, Era::Middle],            weight: 5 },
    Bigram { trad: "麗雯", simp: "丽雯", eras: &[Era::Middle, Era::GenZ],             weight: 4 },
    // 玉-series (玉 = jade — old-HK)
    Bigram { trad: "玉玲", simp: "玉玲", eras: &[Era::OldHk, Era::Middle],            weight: 6 },
    Bigram { trad: "玉珍", simp: "玉珍", eras: &[Era::OldHk],                         weight: 5 },
    Bigram { trad: "玉蓮", simp: "玉莲", eras: &[Era::OldHk],                         weight: 5 },
    // 秀-series (秀 = graceful — old-HK)
    Bigram { trad: "秀英", simp: "秀英", eras: &[Era::OldHk],                         weight: 6 },
    Bigram { trad: "秀珍", simp: "秀珍", eras: &[Era::OldHk],                         weight: 5 },
    Bigram { trad: "秀芳", simp: "秀芳", eras: &[Era::OldHk],                         weight: 5 },
    // 雅-series (雅 = elegant — timeless)
    Bigram { trad: "雅玲", simp: "雅玲", eras: &[Era::OldHk, Era::Middle, Era::GenZ], weight: 6 },
    Bigram { trad: "雅芳", simp: "雅芳", eras: &[Era::OldHk, Era::Middle],            weight: 5 },
    Bigram { trad: "雅慧", simp: "雅慧", eras: &[Era::Middle, Era::GenZ],             weight: 5 },
    Bigram { trad: "雅儀", simp: "雅仪", eras: &[Era::Middle, Era::GenZ],             weight: 5 },
    // 芳-series (芳 = fragrant — old-HK)
    Bigram { trad: "芳玲", simp: "芳玲", eras: &[Era::OldHk, Era::Middle],            weight: 5 },
    Bigram { trad: "芳珍", simp: "芳珍", eras: &[Era::OldHk],                         weight: 4 },
    // Classic mixed
    Bigram { trad: "婷婷", simp: "婷婷", eras: &[Era::OldHk, Era::Middle, Era::GenZ], weight: 5 },
    Bigram { trad: "鳳玲", simp: "凤玲", eras: &[Era::OldHk],                         weight: 5 },
    Bigram { trad: "琴芳", simp: "琴芳", eras: &[Era::OldHk],                         weight: 4 },
    Bigram { trad: "淑芬", simp: "淑芬", eras: &[Era::OldHk],                         weight: 5 },
    Bigram { trad: "淑玲", simp: "淑玲", eras: &[Era::OldHk],                         weight: 5 },
    Bigram { trad: "寶珠", simp: "宝珠", eras: &[Era::OldHk],                         weight: 5 },
    Bigram { trad: "燕玲", simp: "燕玲", eras: &[Era::OldHk, Era::Middle],            weight: 4 },
];

/// Female bigrams — Gen Y/Z register (Tsz/Hiu/Wing/Sze/Si series, born 1990+).
pub const BIGRAMS_FEMALE_GENZ: &[Bigram] = &[
    // 子-series (Tsz — very common Gen Y/Z female)
    Bigram { trad: "子慧", simp: "子慧", eras: &[Era::Middle, Era::GenZ], weight: 7 },
    Bigram { trad: "子盈", simp: "子盈", eras: &[Era::Middle, Era::GenZ], weight: 7 },
    Bigram { trad: "子欣", simp: "子欣", eras: &[Era::Middle, Era::GenZ], weight: 7 },
    Bigram { trad: "子晴", simp: "子晴", eras: &[Era::Middle, Era::GenZ], weight: 7 },
    Bigram { trad: "子穎", simp: "子颖", eras: &[Era::Middle, Era::GenZ], weight: 6 },
    Bigram { trad: "子柔", simp: "子柔", eras: &[Era::GenZ],              weight: 5 },
    Bigram { trad: "子恩", simp: "子恩", eras: &[Era::GenZ],              weight: 5 },
    Bigram { trad: "子瑩", simp: "子莹", eras: &[Era::Middle, Era::GenZ], weight: 5 },
    // 梓-series (very Gen Z)
    Bigram { trad: "梓晴", simp: "梓晴", eras: &[Era::GenZ],              weight: 7 },
    Bigram { trad: "梓欣", simp: "梓欣", eras: &[Era::GenZ],              weight: 7 },
    Bigram { trad: "梓盈", simp: "梓盈", eras: &[Era::GenZ],              weight: 6 },
    Bigram { trad: "梓柔", simp: "梓柔", eras: &[Era::GenZ],              weight: 5 },
    // 思-series (Sze/Si — poetic, international school)
    Bigram { trad: "思穎", simp: "思颖", eras: &[Era::Middle, Era::GenZ], weight: 7 },
    Bigram { trad: "思慧", simp: "思慧", eras: &[Era::Middle, Era::GenZ], weight: 6 },
    Bigram { trad: "思敏", simp: "思敏", eras: &[Era::Middle, Era::GenZ], weight: 6 },
    Bigram { trad: "思晴", simp: "思晴", eras: &[Era::Middle, Era::GenZ], weight: 6 },
    Bigram { trad: "思彤", simp: "思彤", eras: &[Era::GenZ],              weight: 5 },
    Bigram { trad: "思柔", simp: "思柔", eras: &[Era::GenZ],              weight: 5 },
    // 曉-series (Hiu — dawn, soft/elegant)
    Bigram { trad: "曉晴", simp: "晓晴", eras: &[Era::Middle, Era::GenZ], weight: 7 },
    Bigram { trad: "曉彤", simp: "晓彤", eras: &[Era::Middle, Era::GenZ], weight: 7 },
    Bigram { trad: "曉盈", simp: "晓盈", eras: &[Era::GenZ],              weight: 6 },
    Bigram { trad: "曉恩", simp: "晓恩", eras: &[Era::GenZ],              weight: 6 },
    Bigram { trad: "曉欣", simp: "晓欣", eras: &[Era::Middle, Era::GenZ], weight: 6 },
    Bigram { trad: "曉穎", simp: "晓颖", eras: &[Era::Middle, Era::GenZ], weight: 6 },
    // 詠-series (Wing — very HK international school female)
    Bigram { trad: "詠琪", simp: "咏琪", eras: &[Era::Middle, Era::GenZ], weight: 6 },
    Bigram { trad: "詠欣", simp: "咏欣", eras: &[Era::Middle, Era::GenZ], weight: 6 },
    Bigram { trad: "詠詩", simp: "咏诗", eras: &[Era::Middle, Era::GenZ], weight: 5 },
    Bigram { trad: "詠晴", simp: "咏晴", eras: &[Era::GenZ],              weight: 5 },
    // 穎-series (Ying/Wing — talented)
    Bigram { trad: "穎欣", simp: "颖欣", eras: &[Era::Middle, Era::GenZ], weight: 6 },
    Bigram { trad: "穎彤", simp: "颖彤", eras: &[Era::Middle, Era::GenZ], weight: 5 },
    Bigram { trad: "穎晴", simp: "颖晴", eras: &[Era::GenZ],              weight: 5 },
    // 彤/恩-series (Tung/Yan — rosy/grace, very modern)
    Bigram { trad: "彤欣", simp: "彤欣", eras: &[Era::GenZ],              weight: 5 },
    Bigram { trad: "恩晴", simp: "恩晴", eras: &[Era::GenZ],              weight: 5 },
    Bigram { trad: "恩欣", simp: "恩欣", eras: &[Era::GenZ],              weight: 5 },
    Bigram { trad: "恩盈", simp: "恩盈", eras: &[Era::GenZ],              weight: 4 },
    // Cross-era
    Bigram { trad: "嘉玲", simp: "嘉玲", eras: &[Era::Middle, Era::GenZ], weight: 5 },
    Bigram { trad: "嘉欣", simp: "嘉欣", eras: &[Era::Middle, Era::GenZ], weight: 6 },
    Bigram { trad: "嘉慧", simp: "嘉慧", eras: &[Era::Middle, Era::GenZ], weight: 5 },
    Bigram { trad: "寶儀", simp: "宝仪", eras: &[Era::Middle, Era::GenZ], weight: 4 },
    Bigram { trad: "潔儀", simp: "洁仪", eras: &[Era::Middle],            weight: 4 },
];

// ─── Single-character given names ─────────────────────────────────────────────

/// Single-character male given names (15% of HK males, per NCIIC data).
pub const SINGLE_MALE: &[(&str, &str)] = &[
    ("明", "明"), ("偉", "伟"), ("文", "文"), ("志", "志"), ("強", "强"),
    ("國", "国"), ("華", "华"), ("傑", "杰"), ("俊", "俊"), ("浩", "浩"),
    ("賢", "贤"), ("輝", "辉"), ("豪", "豪"), ("峰", "峰"), ("龍", "龙"),
];

/// Single-character female given names.
pub const SINGLE_FEMALE: &[(&str, &str)] = &[
    ("慧", "慧"), ("玲", "玲"), ("芳", "芳"), ("敏", "敏"), ("美", "美"),
    ("麗", "丽"), ("雅", "雅"), ("欣", "欣"), ("珍", "珍"), ("雯", "雯"),
];

// ─── English names ────────────────────────────────────────────────────────────

/// Male English names — old-HK register (born pre-1985).
///
/// British-era / TVB / civil service / family business names.
/// Includes church names (Edmund, Clement, Felix) and colonial-era choices (Stanley, Norman).
pub const ENGLISH_MALE_CLASSIC: &[&str] = &[
    // Most common
    "Michael", "David", "Peter", "Stephen", "Raymond", "Victor",
    "Anthony", "Lawrence", "Kenneth", "Thomas", "Henry", "Francis",
    "Patrick", "Albert", "Bernard", "Philip",
    // Solid second tier — very attested in HK civil service / company registers
    "Roger", "Richard", "Robert", "Edward", "William", "George",
    "Arthur", "Edmund", "Clement", "Felix", "Terence", "Ronald",
    "Norman", "Alfred", "Gordon", "Alvin", "Stanley", "Winston",
    // Short / grassroots-friendly (VTC / factory register)
    "Danny", "Tommy", "Johnny", "Billy", "Ricky", "Frankie",
];

/// Male English names — modern register (born 1985+).
///
/// Mix of global trends, distinctly HK choices (Anson, Bosco, Marco, Kelvin),
/// and short names popular at VTC / PolyU / EdUHK.
pub const ENGLISH_MALE_MODERN: &[&str] = &[
    // Already established
    "Ryan", "Ethan", "Jason", "Marcus", "Adrian", "Keith",
    "Julian", "Dylan", "Owen", "Nathan", "Kevin", "Eric",
    "Andy", "Ivan", "Oscar", "Kelvin",
    // Very common in HK — professional / university register
    "Alex", "Aaron", "Alan", "Alan", "Brian", "Calvin",
    "Chris", "Daniel", "Dennis", "Gary", "Ian", "Jack",
    "Leo", "Marco", "Mark", "Matthew", "Simon", "Steven",
    "Tim", "Tony", "Wesley", "Wilson",
    // Distinctly HK choices
    "Anson", "Benson", "Bosco", "Eason", "Edison",
    // Short / VTC / grassroots register
    "Ken", "Ben", "Sam", "Tom", "Ron", "Joe",
];

/// Female English names — old-HK register (born pre-1985).
///
/// Christian / convent-school / colonial civil service names.
pub const ENGLISH_FEMALE_CLASSIC: &[&str] = &[
    // Most common
    "Gloria", "Teresa", "Catherine", "Angela", "Margaret", "Irene",
    "Dorothy", "Vivian", "Lily", "Helen", "Grace", "Alice",
    // Solid second tier — attested in convent school / government records
    "Agnes", "Betty", "Cecilia", "Christine", "Connie", "Daisy",
    "Diana", "Joyce", "Laura", "Linda", "Lucy", "Lydia",
    "Mabel", "Nancy", "Patricia", "Pauline", "Rebecca", "Rita",
    "Rose", "Sandra", "Shirley", "Susan", "Yvonne",
    // Short / simple names — very common in working-class / grassroots HK
    "May", "Amy", "Ann", "Ivy", "Ada", "Eva",
];

/// Female English names — modern register (born 1985+).
///
/// Blend of global trends, distinctly HK choices (Winnie, Gigi, Kiki, Bonnie),
/// and short names popular at community colleges / VTC.
pub const ENGLISH_FEMALE_MODERN: &[&str] = &[
    // Already established
    "Chloe", "Olivia", "Sophie", "Natalie", "Charlotte", "Carmen",
    "Emily", "Mandy", "Cindy", "Wendy", "Fiona", "Rachel",
    "Jessica", "Karen", "Joey", "Kay",
    // Very common in HK — professional / university register
    "Amber", "Bonnie", "Crystal", "Elaine", "Hannah", "Iris",
    "Jennifer", "Kelly", "Lisa", "Maggie", "Michelle", "Nicole",
    "Phoebe", "Ruby", "Sandy", "Sharon", "Stephanie", "Tiffany",
    "Tracy", "Vanessa",
    // Distinctly HK choices
    "Gigi", "Kiki", "Mimi", "Kitty", "Pinky", "Queenie",
    // Short / VTC / grassroots register
    "Tina", "Vicky", "Winnie", "Zoe", "Kim", "Ann",
];

// ─── Style English name probabilities ─────────────────────────────────────────

/// Probability of having an English name by style (0.0–1.0).
/// Source: HK social survey ~64% overall English name adoption,
/// distributed by class/education register.
pub fn english_name_probability(style: Style) -> f64 {
    match style {
        Style::Grassroots                 => 0.20,
        Style::Mainstream                 => 0.55,
        Style::UpperMiddleInternational   => 0.85,
        Style::EliteOldMoney              => 0.90,
        Style::CreativeStartup            => 0.75,
    }
}

// ─── Style × bigram weight boosts ─────────────────────────────────────────────

/// Return a boost multiplier for a bigram's traditional string under a given style.
/// 1.0 = no boost. Values > 1.0 increase sampling probability.
pub fn style_bigram_boost(trad: &str, style: Style) -> f64 {
    match style {
        Style::Grassroots => match trad {
            // Wai/Keung/Tak/Kwok series — working class Kowloon texture
            "志強" | "建國" | "建明" | "大文" | "永強" |
            "富強" | "偉強" | "國明" | "淑芬" | "燕玲" |
            "秀英" | "芳玲" | "鳳玲" | "麗珍" => 1.5,
            _ => 1.0,
        },
        Style::UpperMiddleInternational | Style::CreativeStartup => match trad {
            // Tsz/Hiu/Wing series — international school register
            "子軒" | "梓軒" | "梓晴" | "子晴" | "子盈" |
            "曉晴" | "曉彤" | "思穎" | "思慧" | "詠欣" |
            "樂謙" | "穎欣" | "恩晴" | "嘉欣" => 1.4,
            _ => 1.0,
        },
        Style::EliteOldMoney => match trad {
            // Classic elite combinations — barrister / old-money register
            "志明" | "家明" | "俊傑" | "慧玲" | "雅儀" |
            "美儀" | "詠琪" | "嘉慧" => 1.3,
            _ => 1.0,
        },
        Style::Mainstream => 1.0,
    }
}

/// Return a boost multiplier for a surname's romanized form under a given style.
pub fn style_surname_boost(roman: &str, style: Style) -> f64 {
    match style {
        Style::UpperMiddleInternational | Style::EliteOldMoney => match roman {
            "Au Yeung" | "Szeto" => 1.5,
            "Cheng" | "Lam"      => 1.15,
            _ => 1.0,
        },
        _ => 1.0,
    }
}
