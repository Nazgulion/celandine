# Pointwise mutual information: references and verification

## Sources

- R. M. Fano (1961), *Transmission of Information: A Statistical Theory of
  Communications*, MIT Press, Cambridge, Mass., and John Wiley & Sons, New York.
  Defines the mutual information between two individual events,
  `I(x;y) = log(P(x|y)/P(x)) = log(P(x,y)/(P(x)P(y)))`, and its average over all
  pairs as the mutual information of two ensembles. The project has not
  inspected the primary text; the attribution follows Church and Hanks and
  standard accounts, and the definition does not depend on it.
- K. W. Church and P. Hanks (1990), *Word Association Norms, Mutual
  Information, and Lexicography*, Computational Linguistics 16(1), 22–29,
  [ACL Anthology J90-1003](https://aclanthology.org/J90-1003/) (bibliographic
  data checked there; the archived PDF is a scan). Applies Fano's quantity
  `log2(P(x,y)/(P(x)P(y)))` to word pairs counted within a window of a large
  corpus, reading large positive values as genuine associations, values near
  zero as no relationship and negative values as complementary distribution.
  Their order-sensitive windowed estimate was called the *association ratio*.
  This summary of the paper's content is from standard accounts, not from a
  checked transcription.
- C. E. Shannon (1948), *A Mathematical Theory of Communication*, Bell System
  Technical Journal 27, 379–423 and 623–656: the average quantity, see
  [mutual information references](mutual.md).
- T. M. Cover and J. A. Thomas (2006), *Elements of Information Theory*, second
  edition, chapter 2: mutual information as the expectation of
  `log(p(x,y)/(p(x)p(y)))`.

The project plan's section 7.6 fixes the formula and asks for defined
behavior at zero probabilities. See [the metric](../information/pointwise.md)
and the [bibliography](../references.md).

## Implementation convention

`pointwise_mutual_information(x, y, (a, b))` and
`pointwise_mutual_information_distribution(d, (a, b))` return
`log2(c(a,b)*N/(c_x(a)*c_y(b)))` in bits for the aligned empirical joint law,
with `a` looked up in the first coordinate and `b` in the second. Errors, in
order: `LengthMismatch` (byte form, before counting), `EmptyDistribution`, and
`UnobservedSymbol` when `c_x(a) = 0` or `c_y(b) = 0` (the ratio is `0/0`). A
pair never observed together although both bytes occur returns negative
infinity. Exact independence for the pair returns positive zero. No smoothing,
windowing, minimum count, normalized PMI or positive PMI is applied; the plan
defers PMI normalizations.

Both count products are exact in `u128`. The private kernel returns zero for
equal products; when `|c*N - c_x*c_y| < c_x*c_y/2` it evaluates
`ln_1p(±|c*N - c_x*c_y|/(c_x*c_y))/ln 2` from the exact integer difference, and
otherwise `log2` of the rounded quotient, which keeps exact powers of two exact.
This is an evaluation choice, not a different quantity.

## Independent verification

`python3 scripts/reference_pointwise.py --check` verifies 1,539 fixtures in
`tests/data/pointwise.tsv`. The reference reduces `c*N/(c_x*c_y)` as an exact
`fractions.Fraction` and evaluates `ln(numerator) - ln(denominator)` with
120-digit `decimal` logarithms, divided by `ln 2`, without porting the Rust
arithmetic. Zero is decided by integer equality and the sign and upper-bound
equality case are asserted with exact rationals. Rows cover documentation
cases; every error class and its precedence (unpaired tails, empty laws,
unobserved bytes in either coordinate and swapped-coordinate queries); 70
multisets of up to four binary pairs with six queries each; exact product laws
queried at every pair; exact powers of two from `log2 256 = 8` down to `-16`,
including the ratios two and one half where the evaluation changes method;
pairs at the upper bound, up to `log2(2^20+1)`; near-independent two-by-two
laws with `ad - bc = ±1` up to `k = 2^19` (values near `±1.3e-12` bits) and a
perturbed 3x3 product law; 40 ratios straddling 3/2 and 1/2; 250 seeded random
laws with three queries each; and 30 seeded near-product laws. Tests require
`1e-12` absolute bits and, below `1e-6` bits (26 rows), `1e-12` relative error;
errors, `-inf` and positive zero must match exactly, and every row checks the
byte and reusable forms bit for bit.

Seeded properties check mutual information as the probability-weighted mean
of PMI against `mutual_information`; exact positive zero for every pair of
product laws; the sign of `c*N - c_x*c_y` decided in integers; the upper bound
and its equality case; `-inf` for absent pairs and `UnobservedSymbol`
classification; the swap identity `PMI_xy(a,b) = PMI_yx(b,a)`, bijective
relabeling of each coordinate and byte/reuse agreement, all bit for bit; and
invariance under repeating the sample. A public test checks `±3.4e-11`-bit
values at `k = 2^17` to `1e-12` relative against `ln_1p(±1/(c_x*c_y))`; a
private kernel test checks unit gaps between products near `2^120` and
`2^128`, which round to the same `f64`, plus exact powers of two and both
sides of the method switch. Allocation checks cover reuse, empty inputs and
length errors. No defect was found in the production implementation.
