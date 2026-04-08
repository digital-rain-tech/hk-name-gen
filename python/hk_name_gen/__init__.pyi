"""Type stubs for hk_name_gen."""

from typing import Optional, List

Gender = str   # "male" | "female" | "neutral"
Style  = str   # "grassroots" | "mainstream" | "upper_middle" | "elite" | "creative"
Era    = str   # "old_hk" | "middle" | "gen_z"
EnglishNameMode = str  # "auto" | "force" | "none"

class NameRecord:
    """A generated HK name record — all formats pre-computed, read-only."""

    # Identity
    birth_year: int
    gender: Gender
    style: Style
    era: Era

    # Format 1: Traditional CJK — full legal Chinese name, e.g. "陳子晴"
    name_traditional: str
    # Format 2: Simplified CJK — mainland / cross-border record, e.g. "陈子晴"
    name_simplified: str
    # Format 3: HKID romanization — uppercase surname + title-case given, e.g. "CHAN Tsz Ching"
    name_hkid: str
    # Format 4: English-first informal (None if no English name), e.g. "Chloe Chan Tsz Ching"
    name_english_first: Optional[str]
    # Format 5: Cantonese initials, e.g. "CTC"
    initials: str

    # Components — for downstream entity-resolution use
    surname_traditional: str
    surname_simplified: str
    surname_roman: str
    given_traditional: str
    given_simplified: str
    given_roman: str
    english_name: Optional[str]

    def to_dict(self) -> dict: ...
    def __repr__(self) -> str: ...
    def __str__(self) -> str: ...


class Generator:
    """Hong Kong Chinese name generator.

    Load once, call many times — the romanization dictionary is loaded at
    construction and reused for all subsequent calls.
    """

    def __init__(self) -> None: ...

    def one(
        self,
        birth_year: int = 1985,
        gender: Gender = "male",
        style: Style = "mainstream",
        english_name: EnglishNameMode = "auto",
        seed: Optional[int] = None,
    ) -> NameRecord:
        """Generate a single name record."""
        ...

    def many(
        self,
        n: int,
        birth_year: int = 1985,
        gender: Gender = "male",
        style: Style = "mainstream",
        english_name: EnglishNameMode = "auto",
        seed: Optional[int] = None,
    ) -> List[NameRecord]:
        """Generate *n* records in a single PRNG chain."""
        ...

    def __repr__(self) -> str: ...
