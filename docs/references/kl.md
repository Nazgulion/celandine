# Kullback–Leibler divergence: references and verification

## Sources

- S. Kullback and R. A. Leibler (1951), *On Information and Sufficiency*,
  Annals of Mathematical Statistics 22(1), 79–86,
  [DOI](https://doi.org/10.1214/aoms/1177729694). Original definition, as the
  mean information per observation for discrimination in favour of `H1`
  against `H2`, `I(1:2) = integral f1*log(f1/f2)`. It is nonnegative, and a
  statistic loses none of it exactly when the statistic is sufficient. The
  paper calls the symmetric sum `I(1:2)+I(2:1)` the divergence; the directed
  `I(1:2)` is the quantity implemented here.
- S. Kullback (1959), *Information Theory and Statistics*, Wiley. Book-length
  development of discrimination information in statistics.
- C. E. Shannon (1948), *A Mathematical Theory of Communication*, Bell System
  Technical Journal 27, 379–423 and 623–656,
  [original paper](https://people.math.harvard.edu/~ctm/home/text/others/shannon/entropy/entropy.pdf).
  Entropy and ideal code lengths `log2(1/p)`, which give the coding reading
  `D(P||Q) = H(P,Q) - H(P)`.
- T. M. Cover and J. A. Thomas (2006), *Elements of Information Theory*, second
  edition, Wiley. Modern reference, under the name *relative entropy*: section
  2.3 (definition and the conventions `0*log(0/q) = 0`, `p*log(p/0) = +inf`),
  Theorem 2.6.3 (information inequality, `D >= 0` with equality exactly for
  equal laws; this is Gibbs' inequality, named after J. Willard Gibbs), Theorem
  5.4.3 (a code designed for the wrong law costs `D` extra bits per symbol) and
  chapter 11 (the L1 bound `D >= ||P-Q||_1^2/(2 ln 2)`, known as Pinsker's
  inequality after M. S. Pinsker; the sharp constant is due to later work).

See [the metric](../divergence/kl.md) and the [bibliography](../references.md).

## Implementation conventions

`kl_divergence(p, q)` and `kl_divergence_distribution(p, q)` return
`D(P||Q) = sum_{p_i>0} p_i*log2(p_i/q_i)` in bits for the empirical byte laws
`P` (first argument, the reference) and `Q` (second argument, the comparison).
An empty law on either side, including both, is `EmptyDistribution`, decided
before support. `+inf` is returned exactly when some byte has `p_i > 0` and
`q_i = 0`; bytes with `p_i = 0` contribute nothing. Equal laws, including
proportional count tables, return positive zero. No smoothing, pseudo-counts,
alternative bases or symmetrization are applied; `kl_divergence_smoothed` from
the project plan is deferred.

For counts `a_i, b_i` and totals `n, m`, put `A_i = a_i*m` and `B_i = b_i*n`,
exact in `u128` for 64-bit counts. Then `p_i/q_i = A_i/B_i`, and adding
`sum_i (B_i - A_i) = 0` gives

```text
D = [ sum_{a_i>0} (A_i*ln(A_i/B_i) - A_i + B_i) + (n*m - sum_{a_i>0} B_i) ] / (n*m*ln 2)
```

Each bracketed term is nonnegative (`x*ln(x/y) - x + y >= 0`, zero only at
`x = y`), and the last is the exact integer mass `Q` places on bytes `P` never
observes. The private kernel shared with mutual information evaluates each term;
for `|A_i/B_i - 1| <= 1/4` it sums `(1+d)ln(1+d) - d = d^2/2 - d^3/6 + ...` from
the exact integer difference. Compensated summation combines terms. This is an
evaluation choice, not a different quantity: results are never negative and
proportional tables give exact zero.

## Known variants

Natural logarithms (nats) are common in statistics; divide by `ln 2` to convert.
Smoothed or pseudo-count versions replace zero `q_i` before evaluation and
measure a different, modified law. Jeffreys' symmetric divergence
`D(P||Q) + D(Q||P)` and Jensen–Shannon divergence are separate quantities; the
latter is already provided.

## Independent verification

`python3 scripts/reference_kl.py --check` verifies 1,263 fixtures in
`tests/data/kl.tsv`. Each value is computed from the definition: exact
`Fraction` probabilities and ratios, 160-digit `decimal` logarithms of each
signed term `p_i*ln(p_i/q_i)`, and a final division by `ln 2`. It shares none of
the Rust arithmetic (no nonnegative rearrangement, series or cross products).
Equality of laws is decided exactly in rationals, and every nonzero value is
required to lie far above the working precision. On supports of at most 16
bytes the generator also checks `H(P,Q) - H(P)` and the Jensen–Shannon identity
`J = D(P||M)/2 + D(Q||M)/2` with an exact mixture `M`, and every finite case
checks Pinsker's bound against exact rational total variation.

The cases are empty-law errors (including emptiness taking precedence over an
infinity), equal and proportional laws, the worked `AAAB`/`AB` pair in both
directions, zero-`P` bytes with positive `q`, a missing byte at label 255,
point-mass and uniform 256-byte laws, sample sizes that differ, counts
differing by one at totals `2^30`, `2^53` and `2^62` (values down to
`3.4e-38` bits), ratios straddling `5/4` and `3/4`, totals at `2^64-1` through
count tables, and 1,200 seeded tables: supersets with extra zero-`P` bytes,
independent supports, near-proportional perturbations, dominant counts near
`2^62`, one missing byte, and exact proportionality. 359 expected values are
infinite, 210 positive zero and 182 below `1e-6` bits.

Rust tests require `1e-12` absolute bits, `1e-12` relative error below `1e-6`
bits, exact infinities, positive zeros and errors, and bitwise agreement with
the byte form for totals up to 4096. Hand tests use closed forms such as
`(3/4)log2(3) - 1`. Seeded properties check nonnegativity with zero exactly
for equal laws, the infinity rule, the cross-entropy identity, invariance under
scaling either table and under a shared byte permutation, byte/reuse bit
agreement, Pinsker's inequality with `total_variation_distance` and the
Jensen–Shannon mixture identity. Replacing the evaluation by a
probability-based sum makes the tiny-value and fixture tests fail. Allocation
checks cover both forms, errors and infinities. No defect was found in the
production implementation.

## Open questions

None for this convention. A smoothed variant needs an explicit, documented
smoothing rule and remains outside this increment.
