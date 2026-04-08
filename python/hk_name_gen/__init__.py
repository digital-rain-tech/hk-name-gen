"""
hk-name-gen: Realistic Hong Kong Chinese name generator.

Quickstart
----------
>>> from hk_name_gen import Generator
>>> gen = Generator()
>>> r = gen.one(birth_year=1988, gender="female", style="upper_middle", seed=42)
>>> r.name_traditional
'陳子晴'
>>> r.name_hkid
'CHAN Tsz Ching'
>>> r.name_english_first
'Chloe Chan Tsz Ching'

Batch generation
----------------
>>> records = gen.many(1_000, birth_year=2001, gender="female", style="gen_z", seed=1)
>>> [r.name_hkid for r in records[:3]]
['...', '...', '...']
"""

from ._hk_name_gen import Generator, NameRecord  # type: ignore[import]

__all__ = ["Generator", "NameRecord"]
__version__ = "0.1.0"
