//! PyO3 bindings — exposes the generator as `hk_name_gen._hk_name_gen`.
//!
//! Build with:   maturin develop --features python
//! Or release:   maturin build --features python --release

use pyo3::prelude::*;

use crate::types::NameRecord;
use crate::{EnglishNameMode, Gender, GenerateParams, Generator, Style};

// ─── Helpers: parse string args → enum ───────────────────────────────────────

fn parse_gender(s: &str) -> PyResult<Gender> {
    match s.to_lowercase().as_str() {
        "male" | "m"    => Ok(Gender::Male),
        "female" | "f"  => Ok(Gender::Female),
        "neutral" | "n" => Ok(Gender::Neutral),
        _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "unknown gender {:?}; expected 'male', 'female', or 'neutral'", s
        ))),
    }
}

fn parse_style(s: &str) -> PyResult<Style> {
    match s.to_lowercase().replace(['-', ' '], "_").as_str() {
        "grassroots"                           => Ok(Style::Grassroots),
        "mainstream"                           => Ok(Style::Mainstream),
        "upper_middle" | "upper_middle_international" | "international"
                                               => Ok(Style::UpperMiddleInternational),
        "elite" | "elite_old_money"            => Ok(Style::EliteOldMoney),
        "creative" | "creative_startup" | "startup"
                                               => Ok(Style::CreativeStartup),
        _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "unknown style {:?}; expected one of: grassroots, mainstream, upper_middle, elite, creative", s
        ))),
    }
}

fn parse_english_name(s: &str) -> PyResult<EnglishNameMode> {
    match s.to_lowercase().as_str() {
        "auto"  => Ok(EnglishNameMode::Auto),
        "force" | "always" => Ok(EnglishNameMode::Force),
        "none"  | "never"  => Ok(EnglishNameMode::None),
        _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "unknown english_name mode {:?}; expected 'auto', 'force', or 'none'", s
        ))),
    }
}

// ─── NameRecord wrapper ───────────────────────────────────────────────────────

/// A generated HK name record.
///
/// All name formats are pre-computed and available as read-only attributes.
#[pyclass(frozen)]
pub struct PyNameRecord {
    inner: NameRecord,
}

#[pymethods]
impl PyNameRecord {
    // ── Identity
    #[getter] fn birth_year(&self) -> u16  { self.inner.birth_year }
    #[getter] fn gender(&self)     -> &str {
        match self.inner.gender {
            Gender::Male    => "male",
            Gender::Female  => "female",
            Gender::Neutral => "neutral",
        }
    }
    #[getter] fn style(&self) -> &str {
        match self.inner.style {
            Style::Grassroots               => "grassroots",
            Style::Mainstream               => "mainstream",
            Style::UpperMiddleInternational => "upper_middle",
            Style::EliteOldMoney            => "elite",
            Style::CreativeStartup          => "creative",
        }
    }
    #[getter] fn era(&self) -> &str {
        match self.inner.era {
            crate::types::Era::OldHk  => "old_hk",
            crate::types::Era::Middle => "middle",
            crate::types::Era::GenZ   => "gen_z",
        }
    }

    // ── Name formats
    #[getter] fn name_traditional(&self)   -> &str { &self.inner.name_traditional }
    #[getter] fn name_simplified(&self)    -> &str { &self.inner.name_simplified }
    #[getter] fn name_hkid(&self)          -> &str { &self.inner.name_hkid }
    #[getter] fn name_english_first(&self) -> Option<&str> {
        self.inner.name_english_first.as_deref()
    }
    #[getter] fn initials(&self)           -> &str { &self.inner.initials }

    // ── Components
    #[getter] fn surname_traditional(&self) -> &str { &self.inner.surname_traditional }
    #[getter] fn surname_simplified(&self)  -> &str { &self.inner.surname_simplified }
    #[getter] fn surname_roman(&self)       -> &str { &self.inner.surname_roman }
    #[getter] fn given_traditional(&self)   -> &str { &self.inner.given_traditional }
    #[getter] fn given_simplified(&self)    -> &str { &self.inner.given_simplified }
    #[getter] fn given_roman(&self)         -> &str { &self.inner.given_roman }
    #[getter] fn english_name(&self)        -> Option<&str> {
        self.inner.english_name.as_deref()
    }

    fn __repr__(&self) -> String {
        format!(
            "NameRecord(traditional={:?}, hkid={:?}, english_first={:?})",
            self.inner.name_traditional,
            self.inner.name_hkid,
            self.inner.name_english_first.as_deref().unwrap_or("—"),
        )
    }

    fn __str__(&self) -> &str {
        &self.inner.name_hkid
    }

    /// Return all fields as a plain dict.
    fn to_dict(&self, py: Python<'_>) -> PyResult<PyObject> {
        let dict = pyo3::types::PyDict::new_bound(py);
        dict.set_item("birth_year",         self.inner.birth_year)?;
        dict.set_item("gender",             self.gender())?;
        dict.set_item("style",              self.style())?;
        dict.set_item("era",                self.era())?;
        dict.set_item("name_traditional",   &self.inner.name_traditional)?;
        dict.set_item("name_simplified",    &self.inner.name_simplified)?;
        dict.set_item("name_hkid",          &self.inner.name_hkid)?;
        dict.set_item("name_english_first", self.inner.name_english_first.as_deref())?;
        dict.set_item("initials",           &self.inner.initials)?;
        dict.set_item("surname_traditional",&self.inner.surname_traditional)?;
        dict.set_item("surname_simplified", &self.inner.surname_simplified)?;
        dict.set_item("surname_roman",      &self.inner.surname_roman)?;
        dict.set_item("given_traditional",  &self.inner.given_traditional)?;
        dict.set_item("given_simplified",   &self.inner.given_simplified)?;
        dict.set_item("given_roman",        &self.inner.given_roman)?;
        dict.set_item("english_name",       self.inner.english_name.as_deref())?;
        Ok(dict.into())
    }
}

// ─── Generator ───────────────────────────────────────────────────────────────

/// Hong Kong Chinese name generator.
///
/// Load once, call many times — the romanization dictionary is loaded at
/// construction and reused across all subsequent calls.
///
/// Examples
/// --------
/// >>> gen = Generator()
/// >>> r = gen.one(birth_year=1988, gender="female", style="upper_middle")
/// >>> r.name_traditional
/// '陳子晴'
/// >>> r.name_hkid
/// 'CHAN Tsz Ching'
///
/// >>> records = gen.many(1000, birth_year=2001, gender="female", style="gen_z")
/// >>> [r.name_hkid for r in records[:3]]
/// ['LEUNG Hiu Tung', 'CHAN Tsz Ching', ...]
#[pyclass]
pub struct PyGenerator {
    inner: Generator,
}

#[pymethods]
impl PyGenerator {
    /// Create a new Generator, loading the romanization dictionary.
    #[new]
    fn new() -> Self {
        Self { inner: Generator::new() }
    }

    /// Generate a single name record.
    ///
    /// Parameters
    /// ----------
    /// birth_year : int, default 1985
    ///     Sets the era bucket (≤1975 → old_hk, 1976–1995 → middle, ≥1996 → gen_z).
    /// gender : str, default "male"
    ///     One of: "male", "female", "neutral".
    /// style : str, default "mainstream"
    ///     One of: "grassroots", "mainstream", "upper_middle", "elite", "creative".
    /// english_name : str, default "auto"
    ///     One of: "auto" (style-based probability), "force", "none".
    /// seed : int or None, default None
    ///     Integer seed for reproducible output. None = random.
    #[pyo3(signature = (birth_year=1985, gender="male", style="mainstream", english_name="auto", seed=None))]
    fn one(
        &self,
        birth_year: u16,
        gender: &str,
        style: &str,
        english_name: &str,
        seed: Option<u64>,
    ) -> PyResult<PyNameRecord> {
        let params = GenerateParams {
            birth_year,
            gender: parse_gender(gender)?,
            style: parse_style(style)?,
            english_name_mode: parse_english_name(english_name)?,
            seed,
        };
        Ok(PyNameRecord { inner: self.inner.one(&params) })
    }

    /// Generate *n* name records in a single PRNG chain.
    ///
    /// Parameters
    /// ----------
    /// n : int
    ///     Number of records to generate.
    /// birth_year, gender, style, english_name, seed : same as ``one()``.
    #[pyo3(signature = (n, birth_year=1985, gender="male", style="mainstream", english_name="auto", seed=None))]
    fn many(
        &self,
        n: usize,
        birth_year: u16,
        gender: &str,
        style: &str,
        english_name: &str,
        seed: Option<u64>,
    ) -> PyResult<Vec<PyNameRecord>> {
        let params = GenerateParams {
            birth_year,
            gender: parse_gender(gender)?,
            style: parse_style(style)?,
            english_name_mode: parse_english_name(english_name)?,
            seed,
        };
        Ok(self.inner.many(&params, n)
            .into_iter()
            .map(|r| PyNameRecord { inner: r })
            .collect())
    }

    fn __repr__(&self) -> &str {
        "Generator()"
    }
}

// ─── Module registration ──────────────────────────────────────────────────────

/// Native extension module — import via ``hk_name_gen`` (see __init__.py).
#[pymodule]
pub fn _hk_name_gen(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyGenerator>()?;
    m.add_class::<PyNameRecord>()?;
    Ok(())
}
