# Hellinger distance

Hellinger distance `H(P,Q)` measures how far apart two byte laws are by
comparing the square roots of their probabilities. It is a dimensionless number
from 0 (the two samples have the same relative byte frequencies) to 1 (they
share no byte value). Unlike Kullback–Leibler divergence it is symmetric, it
is a true metric, and it stays finite when one sample contains a byte the other
lacks. Here both laws are observed byte compositions; nothing about how the
sequences arose is modelled.

## Short history

The name honours Ernst Hellinger, whose 1909 paper on quadratic forms in
infinitely many variables introduced integrals of the type now called
*Hellinger integrals* (*Neue Begründung der Theorie quadratischer Formen von
unendlichvielen Veränderlichen*, Journal für die reine und angewandte
Mathematik 136, 210–271, [DOI](https://doi.org/10.1515/crll.1909.136.210)).
Hellinger worked in operator theory, not statistics; the probability distance
takes its name from that integral form. Gibbs and Su (2002) note that Kakutani
(1948) appears responsible for popularizing the affinity `sum sqrt(p_i*q_i)`
and the distance, in his study of infinite product measures
([DOI](https://doi.org/10.2307/1969123)). The same affinity was proposed as a
measure of divergence between statistical populations by A. Bhattacharyya
(1943), and is now called the **Bhattacharyya coefficient**.

## Why it matters

Hellinger distance gives a bounded, symmetric way to compare compositions that
obeys the triangle inequality, so it can be used wherever a metric is needed
(nearest neighbours, clustering, convergence statements). Square roots weight
differences in rare bytes more than total variation does, without the infinite
penalty of KL divergence for a byte missing from one side. It controls other
distances: total variation `TV` satisfies `H^2 <= TV <= sqrt(2)*H*sqrt(1 - H^2/2)`,
and KL divergence in nats satisfies `D(P||Q) >= -2*ln(1 - H^2) >= 2*H^2`.
These bounds are exact statements about the two empirical laws.

## Formula and units

```text
H(P,Q) = (1/sqrt 2) * sqrt( sum over bytes i of (sqrt(p_i) - sqrt(q_i))^2 )
H(P,Q)^2 = 1 - BC(P,Q),   BC(P,Q) = sum over bytes i of sqrt(p_i * q_i)
```

`i` ranges over the 256 byte labels; `p_i = a_i/n` and `q_i = b_i/m` are the
relative frequencies of byte `i`, from counts `a_i`, `b_i` and sample sizes `n`
(first argument) and `m` (second). The sum compares the two laws as points
`(sqrt p_0, ..., sqrt p_255)` on the unit sphere; `sqrt 2` is the largest
possible Euclidean gap between such points, so the factor `1/sqrt 2` scales the
range to `[0, 1]`. `BC` is the Bhattacharyya coefficient, the overlap of the
two laws: 1 when equal, 0 when disjoint. The result has **no unit**; it is not
measured in bits.

**Conventions differ.** This crate follows the project plan's `1/sqrt 2`
normalization. Some authors omit that factor, giving
`sqrt(sum (sqrt p_i - sqrt q_i)^2) = sqrt(2)*H` in `[0, sqrt 2]` (Gibbs and Su
use this form); others call the squared quantity `H^2` (or `2*H^2`) the
Hellinger distance, which is not a metric. Bhattacharyya distance `-ln BC` is a
different quantity and is not provided by this increment.

## Worked example

`P` from `AAAB` has `p = (3/4, 1/4)`; `Q` from `AB` has `q = (1/2, 1/2)`.

```text
sqrt p = (0.866025, 0.5)     sqrt q = (0.707107, 0.707107)
differences   0.158919, -0.207107    squares 0.025255, 0.042893
sum = 0.068148;  H^2 = 0.068148/2 = 0.034074;  H = 0.184592
BC = sqrt(3/8) + sqrt(1/8) = 0.965926 = cos(15 degrees);  1 - BC = 0.034074
TV = 0.25 lies between H^2 = 0.034074 and sqrt(1 - BC^2) = 0.258819
```

Swapping the samples gives the same 0.184592. `A` against `AB` gives
`sqrt(1 - 1/sqrt 2) = 0.541196`; `A` against `ABCD` gives `sqrt(1/2)`; `AAA`
against `BB` gives exactly 1.

```rust
use celandine::divergence::{hellinger_distance, EmptyDistribution};
let h = hellinger_distance(b"AAAB", b"AB")?;
let bc = (3.0f64 / 8.0).sqrt() + (1.0f64 / 8.0).sqrt();
assert!((h - (1.0 - bc).sqrt()).abs() < 1e-12);
assert_eq!(h, hellinger_distance(b"AB", b"AAAB")?);  // symmetric
assert_eq!(hellinger_distance(b"AAAB", b"AAAAAABB")?, 0.0); // same law
assert_eq!(hellinger_distance(b"AAA", b"BB")?, 1.0);        // disjoint
assert_eq!(hellinger_distance(b"", b"AB"), Err(EmptyDistribution));
# Ok::<(), EmptyDistribution>(())
```

## Domain, range and edge cases

Both samples must be nonempty; their lengths may differ. An empty input on
either side, including both, returns `EmptyDistribution`. The reusable form
applies the same rule to count tables, whose overflow is rejected on import.
There are no parameters.

The range is `[0, 1]`, and every returned value lies in it without clamping.
Equal laws, including proportional count tables of different sizes (`AAAB`
against `AAAAAABB`), return positive zero; every other pair gives a strictly
positive value. Disjoint supports return exactly `1.0`, decided by an explicit
check that some byte is observed in both samples. When the supports overlap
the true value is below one; if the shared mass is below double-precision
resolution (shared probabilities near `1e-17`), it rounds to one. The value is
symmetric bit for bit: `H(P,Q)` and `H(Q,P)` perform identical floating-point
operations.

It is the exact distance between the two empirical laws, not an estimate of
the distance between their sources, and it ignores byte order.

## Computation, complexity and numerical behavior

The byte form counts both inputs (`O(len(p) + len(q))` time) and then calls the
reusable form, which takes `O(256)` time and constant auxiliary storage. No
path allocates heap memory.

Square roots of nearly equal probabilities are never subtracted. Since
`sqrt(p) - sqrt(q) = (p - q)/(sqrt(p) + sqrt(q))`, each byte contributes
`((p_i - q_i)/(sqrt(p_i) + sqrt(q_i)))^2`, where `p_i - q_i = (a_i*m - b_i*n)/(n*m)`
comes from exact `u128` products. Bytes with `a_i*m = b_i*n` contribute exactly
zero, so proportional tables give positive zero. For `AAAB`/`AB`, `n*m = 8` and
`a*m - b*n = (2, -2)`, so both differences are `0.25`, and `0.25/1.573132` and
`0.25/1.207107` reproduce the differences above. Terms are combined with
compensated summation in byte order; this sum `S` equals `2*H^2`.

The same pass accumulates `BC = sum sqrt(a_i*b_i)/sqrt(n*m)` over bytes seen in
both samples, with each product `a_i*b_i` exact. If `S <= 1` (`H^2 <= 1/2`), the
result is `sqrt(S/2)`: near equality this form keeps tiny distances that
`1 - BC` would cancel. Otherwise the result is `sqrt(1 - BC)`: there
`BC < 1/2`, so the subtraction loses nothing, and because `BC >= 0` the result
can never exceed one. Summing the difference form alone could round a nearly
disjoint pair to `1.0000000000000002`.

With counts `(2^62+1, 2^62-1)` against `(2^62, 2^62)`, both probabilities round
to 0.5, yet the result keeps `1/(2*sqrt(2)*2^62) = 7.67e-20`. Only correctly
rounded IEEE operations (`+ - * /` and `sqrt`) are used, so results do not
depend on a platform math library. Tests compare 1,302 independent 160-digit
references with `1e-12` absolute and, below `1e-6`, `1e-12` relative tolerance;
zeros and exact ones must match bitwise. See
[numerical behavior](../numerical-behavior.md).

## Limits and related APIs

The result says how different two byte compositions are, not why, and does
not test whether the difference is statistically significant; short samples
give noisy laws. Values from different normalizations (`H`, `sqrt(2)*H`, `H^2`)
are not comparable. Related APIs:
[total variation distance](total_variation.md), bounded above and below by
`H` as shown; [Kullback–Leibler divergence](kl.md), at least `-2*ln(1 - H^2)`
nats; and [Jensen–Shannon distance](jensen_shannon_distance.md), another
bounded metric that stays finite on disjoint supports. See
[references and verification](../references/hellinger.md).
