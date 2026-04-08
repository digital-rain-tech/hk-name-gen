# ADR-024: Weighted Sampling for English Given Names

**Status**: Accepted  
**Date**: 2026-04-08  
**Deciders**: Augustin Chan

---

## Context

The English name pools (`ENGLISH_MALE_CLASSIC`, `ENGLISH_MALE_MODERN`, `ENGLISH_FEMALE_CLASSIC`, `ENGLISH_FEMALE_MODERN`) were initially sampled uniformly. At 1 million synthetic records with ~64% English name adoption rate, uniform sampling produces approximately 3,100 occurrences per name regardless of real-world prevalence.

Real HK English name distributions are heavily Zipf-skewed. Uniform sampling:
- **Underestimates collisions** on common names (David, Michael, Emily) — the entity-resolution hard cases
- **Overestimates** rare names (Frankie, Yoyo, Conrad) to the same frequency as dominant ones
- Produces unrealistic benchmark recall/precision numbers for the common-name matching problem

## Decision

Switch English name pools from `&[&str]` to `&[(&str, u32)]` (name, weight) and use the same weighted-draw approach already used for surnames and bigrams.

### Weight Derivation

Weights were derived from three sources in priority order:

**Primary: HKBA Bar List full-corpus frequency counts**  
The Hong Kong Bar Association publishes a full bar list of ~1,761 practising barristers at `https://www.hkba.org/bar-list/alphabetical-order/{A-Z}`. We scraped all 26 letter pages in a single browser session and counted English first-name occurrences using a regex that extracts the first English-capitalised token after the surname comma.

Results (English names, top tier, n=1,761):

| Name | Bar list count | Assigned weight (male classic) |
|------|---------------|-------------------------------|
| Edward | 17 | 160 |
| David | 16 | 150 |
| Anthony | 14 | 130 |
| Victor | 13 | 120 |
| John | 12 | 115 |
| Jonathan | 11 | 85 |
| Andrew | 11 | 100 |
| James | 11 | 100 |
| Lawrence | 11 | 105 |
| Raymond | 11 | 105 |
| Paul | 10 | 95 |
| Patrick | 10 | 90 |
| Charles | 9 | 85 |
| Kenneth | 9 | 85 |
| Stephen | 9 | 85 |
| Richard | 9 | 85 |
| Vincent | 9 | 75 (classic) |
| Michael | 8 | 80 |
| Brian | 8 | 80 (modern) |
| Jacky | 8 | 85 (modern) |
| Jeffrey | 8 | 85 (modern) |
| Robert | 8 | 75 |
| Henry | 8 | 75 |
| William | 7 | 70 |
| Peter | 7 | 70 |
| Justin | 7 | 75 (modern) |
| Adrian | 7 | 80 (modern) |
| Matthew | 7 | 75 (modern) |
| Eric | 7 | 75 (modern) |
| Christopher | 6 | 65 |

Female attested counts (bar list skews male, smaller sample):  
Joyce (6), Tiffany (6), Karen (6), Rachel (6), Christine (5), Vivian (5), Carol (4), Winnie (4), Nicole (4), Stephanie (4), Athena (4).

**Bias correction**: The bar list is elite-skewed (barristers, born predominantly 1960–1990). Three adjustments made:
1. Grassroots short names (Danny, Ricky, Frankie / Gigi, Kitty, Queenie) boosted ~1.5× relative to their raw bar list count, since barristers are underrepresented in VTC/factory registers.
2. Modern names absent from the bar list (Ryan, Ethan, Liam, Zoe, etc.) estimated relative to each other using HK university cohort observations.
3. Female names estimated more heavily from cultural/university sources due to underrepresentation in the bar list.

**Secondary: HKBA bar list gap analysis**  
Cross-referencing the top-80 bar-list names against the existing pools revealed significant omissions:
- **Male classic**: John (12), Jonathan (11), Andrew (11), James (11), Paul (10), Charles (9), Christopher (6), Martin (6), Vincent (9), Joseph (5) — all missing
- **Male modern**: Jeffrey (8), Jacky (8), Justin (7), Jeremy (5), Joshua (4), Timothy (4), Kenny (4), Leon (4) — all missing
- **Female classic**: Carol (4) — dropped in a pool reorganisation
- **Female modern**: Athena (4) — never added

These were added before weighting was applied.

**Tertiary: Cultural / register knowledge**  
Names not appearing in bar list top-80 (e.g. Bosco, Anson, Yoyo, Queenie, Gigi) weighted from cultural prevalence knowledge. These are attested in HK social registers even though lawyers named Bosco are rare.

### Limitations

- **Bar list is not a random sample of HK population**: overrepresents males, professionals born 1960–1995, elite registers. Weights for classic male names are most reliable; modern and female weights are more estimated.
- **No HK Census English name frequency table found**: the HK Census and Statistics Department (`censtatd.gov.hk`) and standard academic sources (arXiv, Semantic Scholar) do not publish tabulated English given-name frequencies for HK. The bar list is the best publicly available proxy.
- **Weight precision**: weights are relative, not absolute population percentages. A 2× weight difference means 2× sampling probability, which is the correct signal.

### Weight scale

| Tier | Weight range | Example names |
|------|-------------|---------------|
| Dominant | 130–160 | Edward, David, Emily, Chloe |
| Common | 85–130 | John, Raymond, Karen, Michelle |
| Regular | 55–85 | Christopher, Felix, Kelly, Iris |
| Attested | 35–55 | Conrad, Cyrus, Nana, Yoyo |
| Rare / grassroots | 25–45 | Bosco, Frankie, Pinky |

## Consequences

- **Positive**: Chan David and Chan John now appear 2–3× more often than Chan Conrad or Chan Bosco, matching real HK name distribution. Entity-resolution benchmarks get realistic collision rates on common names.
- **Positive**: The same weighted-draw implementation already used for surnames (`weighted_pick_surname`) is reused — no new algorithm.
- **Neutral**: Pool type changed from `&[&str]` to `&[(&str, u32)]`; all callers updated. Tests unaffected (distribution tests are probabilistic with wide tolerances).
- **Risk**: Female and modern-male weights are partially estimated. If more precise frequency data becomes available (e.g. from a HK HR database or registry), weights should be updated.

## Future

If a large HK employee/HR database or published name frequency study becomes available, replace estimated weights with empirically derived ones. The pool format supports this without structural changes.

## References

- HKBA Bar List: `https://www.hkba.org/bar-list/alphabetical-order/{A-Z}` (scraped 2026-04-08, n=1,761 entries)
- ADR-023: Bigram pools and era/style architecture
- Pools source: `src/pools.rs` constants `ENGLISH_*`
- Generator: `src/generator.rs` function `pick_english_name`
