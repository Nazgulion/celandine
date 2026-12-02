# Self-information and surprisal: references and verification

## Sources

- R. V. L. Hartley (1928), *Transmission of Information*, Bell System Technical
  Journal 7(3), 535–563, [DOI](https://doi.org/10.1002/j.1538-7305.1928.tb01236.x).
  Measures information as `n*log s` for n selections among s possibilities,
  the logarithm of a reciprocal probability when the possibilities are equally likely.
- C. E. Shannon (1948), *A Mathematical Theory of Communication*, Bell System
  Technical Journal 27, 379–423 and 623–656,
  [original paper](https://people.math.harvard.edu/~ctm/home/text/others/shannon/entropy/entropy.pdf).
  Section 6 defines `H=-K*sum p_i*log p_i`. Section 7 (Theorem 3) shows
  `log(1/p)/N` of typical long sequences approaches H, and section 9 codes a
  message of probability p in about `log2(1/p)` binary digits.
- Myron Tribus (1961), *Thermostatics and Thermodynamics: An Introduction to
  Energy, Information and States of Matter, with Engineering Applications*,
  D. Van Nostrand. Usually credited with introducing the name *surprisal*.
  Some accounts trace an earlier use to a 1951 report by Edward W. Samson; the
  project has not inspected either primary text and relies on neither for the definition.
- Cover and Thomas (2006), *Elements of Information Theory*, second edition,
  chapter 2: entropy as the expectation of `log(1/p(X))`.

See [the metric](../information/surprisal.md) and the [bibliography](../references.md).

## Implementation conventions

`self_information(p)` is `-log2(p)` for finite p in `[0,1]`, with `+inf` at zero
(including `-0.0`) and positive zero at one. Other inputs are rejected, never
clamped. `surprisal(b,d)` is `log2(n/c_b)` from the exact empirical count c_b
and sample size n: empty laws are errors, unobserved bytes `+inf`, certain bytes
positive zero. No smoothing, pseudo-counts or sequence aggregates are applied.

For `c_b > n/2` the logarithm is `log1p(-(n-c_b)/n)` with the complement formed in
integers, through the shared private numeric kernel used by count-based entropies.
This retains values such as `2^-60/ln 2` bits that vanish when `c_b/n` is
first rounded to one. It is an evaluation choice, not a different quantity.

## Independent verification

`python3 scripts/reference_surprisal.py --check` verifies 3,101 fixtures in
`tests/data/surprisal.tsv`, computed with `fractions.Fraction` and 100-digit
`decimal` logarithms of the definition, without porting the Rust arithmetic.
Probability rows (1,506) use the exact rational value of each binary64 input:
every power of two from 2^0 to 2^-1074, values just below one, subnormals,
200 seeded uniform and 100 seeded log-scaled values, and every invalid class.
Count rows (1,595) cover empty and constant laws, `AAAB`, uniform supports,
totals straddling one half (odd and even, up to `2^64-1`), 63 dyadic tables,
extreme majorities such as `[2^64-2, 1]` and 700 seeded tables, one in seven
with a dominant count near 2^62. Tests require 1e-12 absolute bits, plus 1e-12
relative error for values below 1e-6 bits; infinities, zeros and errors must
match exactly, and zero must be positive zero.

Seeded properties check Shannon entropy as the probability-weighted mean of
surprisal, agreement with `self_information(d.probability(b))`, exact dyadic
values, monotonicity in counts and probabilities, additivity for exact products,
the `[0,+inf]` range for every f64 bit pattern and positive zero at certainty.
Allocation checks cover both functions, empty laws and invalid inputs.
No defect was found in the production implementation.
