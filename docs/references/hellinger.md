# Hellinger distance: references and verification

## Sources

- E. Hellinger (1909), *Neue Begründung der Theorie quadratischer Formen von
  unendlichvielen Veränderlichen*, Journal für die reine und angewandte
  Mathematik 136, 210–271,
  [DOI](https://doi.org/10.1515/crll.1909.136.210). Spectral theory of
  quadratic forms in infinitely many variables; introduces the integrals now
  called Hellinger integrals, from which the distance takes its name. The paper
  is not about probability distances. Gibbs and Su also cite Hellinger's 1907
  Göttingen dissertation for a similar quantity.
- S. Kakutani (1948), *On Equivalence of Infinite Product Measures*, Annals of
  Mathematics 49(1), 214–224, [DOI](https://doi.org/10.2307/1969123). Uses the
  affinity `integral sqrt(dP dQ)` to decide when infinite products of measures
  are equivalent; Gibbs and Su describe it as apparently responsible for
  popularizing the affinity and the distance.
- A. Bhattacharyya (1943), *On a measure of divergence between two statistical
  populations defined by their probability distributions*, Bulletin of the
  Calcutta Mathematical Society 35, 99–109. Proposes the affinity
  `sum sqrt(p_i*q_i)` (the Bhattacharyya coefficient) as a measure of
  divergence. The volume and pages are as commonly cited; we have not checked
  them against a scan of the original.
- A. L. Gibbs and F. E. Su (2002), *On Choosing and Bounding Probability
  Metrics*, International Statistical Review 70(3), 419–435,
  [DOI](https://doi.org/10.1111/j.1751-5823.2002.tb00178.x),
  [preprint](https://arxiv.org/abs/math/0209021). Modern reference. Section 2
  defines `d_H = (sum (sqrt p_i - sqrt q_i)^2)^(1/2)` with range `[0, sqrt 2]`.
  It notes that some texts (Le Cam 1986) add a `1/sqrt 2` factor for the range
  `[0, 1]` and others call `d_H^2` the Hellinger distance, and that `d_H` is a
  metric while `d_H^2` is not. Its inequality (8), credited to Le Cam (1969),
  is `d_H^2/2 <= TV <= d_H`, with `TV = sup_A |P(A) - Q(A)|`. In this crate's
  normalization (`d_H = sqrt(2)*H`) that is `H^2 <= TV <= sqrt(2)*H`. Its
  relative-entropy bound `d_H^2 <= D` (nats) reads `2*H^2 <= D` here.

The project plan's section 8.4 fixes the formula and normalization. See
[the metric](../divergence/hellinger.md) and the [bibliography](../references.md).

## Implementation convention

`hellinger_distance(x, y)` and `hellinger_distance_distribution(p, q)` return
`H(P,Q) = sqrt(sum_i (sqrt p_i - sqrt q_i)^2 / 2)` for the empirical byte laws
of the two arguments, as a dimensionless value in `[0, 1]`. An empty law on
either side, including both, is `EmptyDistribution`. Equal laws, including
proportional count tables, return positive zero. Disjoint supports return
exactly `1.0` through an explicit overlap check. Every result lies in
`[0, 1]` without clamping; laws whose shared mass is below double resolution
round to one. No smoothing, alternative normalization or squared variant is
offered; Bhattacharyya coefficient and distance APIs (plan section 8.6) are
outside this increment.

With counts `a_i, b_i` and totals `n, m`, each byte contributes

```text
((p_i - q_i)/(sqrt p_i + sqrt q_i))^2,    p_i - q_i = (a_i*m - b_i*n)/(n*m)
```

with the numerator and `n*m` exact in `u128`. This equals
`(sqrt p_i - sqrt q_i)^2` exactly but never subtracts rounded square roots.
Bytes with `a_i*m = b_i*n` are skipped. Terms are summed with compensated
(Kahan) summation in byte order into `S = 2*H^2`. The same pass sums
`BC = sum sqrt(a_i*b_i)/sqrt(n*m)` over shared bytes, with `a_i*b_i` exact. The
result is `sqrt(S/2)` when `S <= 1`, and `sqrt(1 - BC)` otherwise: then
`BC < 1/2`, the subtraction is well conditioned, and `BC >= 0` bounds the
result by one. (The difference form alone rounded some nearly disjoint pairs to
`1.0000000000000002`; a regression test keeps them at or below one.) Each term
uses the same commutative operations whichever argument comes first, so
`H(P,Q)` and `H(Q,P)` agree bit for bit.

## Mathematical identities and bounds

- `H^2 = 1 - BC` with `BC = sum sqrt(p_i*q_i)`, by expanding the square and
  using `sum p_i = sum q_i = 1`.
- `H^2 <= TV`: `TV = 1 - sum min(p_i, q_i)` and `min(p_i, q_i) <= sqrt(p_i*q_i)`.
- `TV <= sqrt(1 - BC^2) = sqrt(2)*H*sqrt(1 - H^2/2)`: by Cauchy–Schwarz,
  `sum |p_i - q_i| = sum |sqrt p_i - sqrt q_i|*(sqrt p_i + sqrt q_i)
  <= sqrt(2*H^2)*sqrt(2 + 2*BC)`. Swapped two-point laws attain it. It implies
  the looser `TV <= sqrt(2)*H` above.
- `D(P||Q) >= -2*ln BC = -2*ln(1 - H^2) >= 2*H^2` in nats, by Jensen's
  inequality applied to `sum p_i ln sqrt(q_i/p_i)`; equality in the first step
  holds when `Q` is proportional to `P` on `P`'s support.
- `H` is the Euclidean distance between `(sqrt p_i)` and `(sqrt q_i)` divided by
  `sqrt 2`, hence symmetric, zero only for equal laws, and subject to the
  triangle inequality.

## Known variants

The unnormalized `d_H = sqrt(2)*H` in `[0, sqrt 2]`; the squared form `H^2`
(or `2*H^2`), which is not a metric; and the Bhattacharyya distance `-ln BC`,
which is a different quantity. Convert by the factors above; never compare
values computed under different conventions.

## Independent verification

`python3 scripts/reference_hellinger.py --check` verifies 1,302 fixtures in
`tests/data/hellinger.tsv`. Each value is computed directly from the definition
with exact `Fraction` probabilities and 160-digit `decimal` square roots,
subtracting `sqrt p_i - sqrt q_i` as written; at 160 digits the cancellation
near equal laws leaves well over 100 correct digits. It shares none of the Rust
arithmetic (no rearranged quotient or integer cross products). Equality of laws
and disjointness are decided exactly. Every value is cross-checked against the
Bhattacharyya form `1 - BC` within `1e-150`, against symmetry of the
definition, and against both sides of the total variation sandwich with exact
rational TV (the upper side squared, since swapped two-point laws attain it).

The cases are empty-law errors, equal and proportional laws, the worked
`AAAB`/`AB` pair in both orders, disjoint and nested supports (including
uniform on 128 bytes against 256 and a point against the uniform byte law),
sample sizes that differ, counts differing by one at totals `2^30`, `2^53` and
`2^62` (values down to `1.9e-20`), laws with `H^2` straddling `1/2` (where the
Rust evaluation switches form), a single shared observation beside
otherwise disjoint mass (true value below one but rounding to one), totals at
`2^64-1` through count tables, and 1,200 seeded tables: nested supports,
independent supports, near-proportional perturbations, dominant counts near
`2^62`, disjoint supports sometimes sharing one rare byte, and exact
proportionality. 238 expected values are positive zero, 163 exactly one and
152 below `1e-6`. Near-one values with shared mass are written with 25 digits
so that the stored `1` always means an exact one.

Rust tests require `1e-12` absolute error, `1e-12` relative error below
`1e-6`, bitwise zeros, ones and errors, bitwise symmetry on every fixture, and
bitwise agreement with the byte form for totals up to 4096. On this host the
largest observed error against the fixtures was `1.1e-16` absolute and
`2.6e-16` relative; 392 fixtures exercise the `1 - BC` branch. Hand tests
use closed forms such as `sqrt(1 - cos(pi/12))`. Seeded properties check
bitwise symmetry, the range `[0, 1]` without allowance, zero exactly for equal laws and one exactly for
disjoint supports, identity of indiscernibles, the triangle inequality,
`H^2 = 1 - BC` against an independent f64 overlap, the TV sandwich with
`total_variation_distance`, the KL bound with `kl_divergence`, invariance under
scaling either table and under a shared byte permutation (within `1e-14`
relative; the summation order follows labels), byte/reuse bit agreement and
wide count tables. Replacing the evaluation by `(sqrt p - sqrt q)^2` makes the
tiny-value and fixture tests fail. Allocation checks cover both forms, both
argument orders and errors. The first evaluation, the difference form alone,
could exceed one by an ulp on nearly disjoint laws; the regression test
`nearly_disjoint_laws_never_exceed_one` failed on it and passes with the
`sqrt(1 - BC)` branch. No other defect was found.

## Open questions

None for this convention.
