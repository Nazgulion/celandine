# Numerical behavior

Counts are exact `usize` integers. Probability calculation converts each count
and total to `f64`, then divides. Integers through `2^53` are exactly representable
in `f64`; larger integers can round. Checked count-array construction allows
testing large totals without allocating corresponding sequences. On narrower
targets the count range is limited by `usize`.

Shannon sums `-p * log2(p)` for positive counts, in ascending byte order,
starting at positive zero, with Kahan-compensated summation of at most 256 terms.
For a majority count `c > n/2`, the logarithm is evaluated from the exact integer
complement as `ln_1p(-(n-c)/n)/ln(2)`; other terms use `log2(c/n)` directly.
There is no subtraction of large nearly equal entropy expressions.

The original baseline used the direct formula with ordinary summation. At extreme
imbalance its majority probability rounded to one and that term vanished: with
counts `2^60-1` and `1`, it returned `5.204e-17` bits against the true
`5.329e-17` (about 2.3% low). The stable evaluation keeps that contribution and
meets a `1e-12` relative check against the analytic expansion
`e*(60+1/ln(2))`, `e=2^-60` (regression in `tests/canonical.rs`). Its cost was
measured before adoption; see [the Shannon benchmark notes](benchmarks.md#stable-evaluation).
Absolute `1e-12`-bit agreement remains the fixture criterion. Probabilities
derived from representable `usize` counts do not underflow to zero for positive
counts on supported 32/64-bit targets.

Block, joint and conditional entropy and normalized statistical complexity share
this kernel. Single-byte reuse through `block_entropy_distribution` and order-zero
`conditional_entropy_order_distribution` therefore agrees bit for bit with Shannon.

For nonempty data the mathematical bound is `0 <= H <= log2(support) <= 8`.
Floating-point summation can slightly exceed the theoretical upper bound;
results are not clamped. Empty and constant inputs produce exact positive zero.

Rust's `f64::log2` can vary in precision across platforms and versions. Fixed
iteration order avoids randomized accumulation, but reproducibility across
different toolchains is numerical (within tested tolerances), not bitwise.

Independent verification uses Python's standard-library `Counter`, exact
`Fraction` probabilities, and 80-digit `Decimal` arithmetic with natural
logarithms and a change of base. Committed fixtures keep `cargo test` independent
of Python; `python3 scripts/reference_shannon.py --check` checks regeneration.

## Hartley entropy

Hartley scans exact counts for presence and evaluates `log2(k)` once, where
`1 <= k <= 256`. This integer-to-`f64` conversion is exact. Counts above `2^53`
do not affect its numerical accuracy because counts are never converted to
probabilities. Empty and singleton support return positive zero explicitly,
without evaluating `log2(0)`. No tolerance determines presence or absence.

The `1e-12`-bit test tolerance and platform `log2` caveat also apply to Hartley.
Its independent Python reference uses sets and 80-digit `Decimal` logarithms
for every support size from 0 through 256. Rust tests check those values using
different symbol labels and frequencies and both API entry points. Run
`python3 scripts/reference_hartley.py --check` to verify the fixtures.

## Rényi entropy

Exact orders zero and one delegate to Hartley and Shannon, including their
rounding behavior. In particular, exact order one inherits Shannon's
complementary-count evaluation at extreme imbalance. Empty and singleton support
return positive zero. No tolerance changes the selected order or clamps output.

For `t = alpha - 1` with `0 < |t| <= 0.25`, use the identity

```text
u = sum_i p_i * expm1(t * ln(p_i))
H_alpha = -log1p(u) / t / ln(2)
```

It follows from `sum(p_i) = 1` for the exact empirical law. `expm1(x)` evaluates
`exp(x)-1` accurately near zero; `log1p(x)` evaluates `ln(1+x)` similarly. This
avoids cancellation in the direct formula near order one and avoids amplifying
floating-point mass error by `1/t`. It does not renormalize supplied probabilities:
input consists of exact integer counts, and no probability-vector API exists.
The threshold chooses an evaluation formula, not a different mathematical order.

Outside this interval, let `m` be the largest count and `p_max = m/n`. Factor out
`p_max^alpha` and calculate `L = ln(sum_i (c_i/m)^alpha)` by omitting one maximum
term (exactly one), summing the others, and using `log1p`. At orders above one,
evaluate `H_inf + (H_inf - L/ln(2))/(alpha-1)`, with
`H_inf = -ln(p_max)/ln(2)`. This avoids multiplying the largest finite order by
`ln(p_max)`. Below one use `(alpha*ln(p_max)+L)/(1-alpha)/ln(2)`, where the
denominator stays away from zero. Positive infinity returns `H_inf` directly.
Tiny scaled powers may underflow to zero; their contribution is negligible at
the tested absolute tolerance. All sums use Kahan compensation in byte order.

For an integer ratio `a/b` near one, compute `ln(a/b)` as
`log1p(-(b-a)/b)`, subtracting integers before conversion to `f64`. This preserves
rare-symbol contributions to the logarithm even when a majority probability
rounds to one. Elsewhere use the natural logarithm of the converted ratio.
Arithmetic and transcendental functions still round; this is not arbitrary
precision. Fixed order guarantees repeatability within a binary/runtime, not
bitwise agreement between platforms.

The [reference calculation](../scripts/reference_renyi.py) evaluates direct
powers with 120-digit Decimal arithmetic and exact binary64 order values, then
retains 60 decimal places. It tests adjacent representable orders around one,
both formula transitions, uneven distributions, tied maxima, and imported counts
through `2^64-1`. For finite orders at least `1e100`, it uses the independent bound
`0 <= H_alpha-H_inf <= log2(k)/(alpha-1) < 9e-100` bits to retain the same 60-place
reference; those cases are explicitly limiting-value checks. Fixtures needing
64-bit counts are skipped on narrower targets. General checks use `1e-12` bits
absolute tolerance, with additional relative checks on tiny reference values
except at exact order one. Run `python3 scripts/reference_renyi.py --check`.

Maximum scaling and omission of one largest term follow the numerical approach
explained by [Higham (2021)](https://nhigham.com/2021/01/05/what-is-the-log-sum-exp-function/).
The near-one identity and count-complement formulas above follow directly by
algebra from the empirical definition.

## Collision entropy

The named collision functions delegate to the validated Rényi distribution API
at the fixed order two. Results therefore match that path bit for bit on the
same binary/runtime, with the same empty-state extension and rounding contract.
No second implementation of the entropy formula or new approximation is added.
The fixed order is always valid; it cannot produce `InvalidRenyiOrder`.

Directly squaring `usize` counts can overflow, and summing rounded probability
squares can yield exactly one for a nonconstant but extremely imbalanced law.
Reusing Rényi's maximum scaling and count-complement logarithms preserves tiny
positive entropy in those cases. This baseline does not introduce an optimized
order-two power-sum path.

The independent Python reference computes the matching probability as an exact
`Fraction(sum(c_i*c_i), n*n)` using unbounded integers, then takes its negative
base-2 logarithm with 120-digit Decimal arithmetic. The 45 fixtures include
uneven and uniform laws, counts above `2^53`, totals through `2^64-1`, and
reproducible mixtures of very large and small counts. Cases beyond `usize::MAX`
are skipped explicitly on narrower targets.

A separate property test enumerates all ordered sample-position pairs, including
self-pairs. Another computes the distinct-pair numerator `n*n-sum(c_i*c_i)`
exactly in `u128` for 32/64-bit count tables, then evaluates `-log1p(-q)/ln(2)`
where `q` is the distinct-pair probability. This checks randomized extreme
counts with both absolute and relative tolerances, without sharing the production
Rényi calculation. Run `python3 scripts/reference_collision.py --check`.

## Min-entropy

The dedicated API delegates to Rényi at positive infinity, matching that path
bit for bit within the same binary/runtime. For a nonconstant law with largest
count `m` and total `n`, it evaluates `-ln(m/n)/ln(2)`. When `m > n/2`, it first
computes the integer complement `n-m`, then uses
`-ln_1p(-(n-m)/n)/ln(2)`. Otherwise, direct logarithms of the ratio are safe.
This avoids cancellation from subtracting two large logarithms and prevents
rounding `m/n` to one from erasing small positive entropy. Empty and constant
states are handled explicitly and return positive zero.

The independent Python reference uses an exact rational maximum probability
and 120-digit Decimal logarithms. The 48 retained fixtures include ties, extreme
counts, and identical maximum probabilities with different remaining counts.
Tests use `1e-12` bits absolute tolerance and `1e-8` relative tolerance on positive
reference values, plus a first-order check near `usize::MAX`. These are validation
tolerances, not universal error guarantees. Wider count fixtures are explicitly
skipped on narrower targets. Run `python3 scripts/reference_min_entropy.py --check`.

## Tsallis entropy

For accepted finite nonnegative orders, validate first. Exact order one delegates
to Shannon; empty and singleton support return positive zero; order zero returns
`(support-1)/ln(2)` from integer support. Other orders use `t=q-1` and

```text
S_q = -sum_i p_i * expm1(t * ln(p_i)) / t / ln(2)
```

This follows from `sum(p_i)=1` for the exact empirical law. Evaluating a direct
`1-sum(p_i^q)` would lose precision near one, magnifying rounded mass error by
`1/t`. Here `expm1` retains each small correction; no probability normalization
or substitution of nearby orders by one occurs. Positive counts are visited in
byte order and summed with Kahan compensation. All numerator terms have the
same sign, avoiding cancellation between different symbols.

For `0<q<0.5` and counts at most half the total, use `p-exp(q*ln(p))`
for the numerator term instead. When `q` is tiny, evaluating the near-one
identity as `p*expm1((q-1)*ln(p))` unnecessarily reconstructs a reciprocal of
a small probability; rounding in the logarithm, exponent, and `q-1` can then
accumulate across many rare symbols. Direct powers keep the exponent near zero.
Here `p<=1/2` and `q<1/2` imply `(p^q-p)/p^q >= 1-1/sqrt(2)`, so the
subtraction is safely separated from zero. Dominant symbols still use `expm1`
and the exact count-complement logarithm. The threshold selects an evaluation
formula without changing the requested order. Sixty retained high-precision
regressions cover this review finding and the transition at 0.5.

When a count exceeds half the total, its logarithm uses
`ln_1p(-(total-count)/total)`, subtracting exact integers before conversion.
Elsewhere it uses `ln(count/total)`. This retains a dominant symbol's small
contribution even when its displayed probability rounds to one. Below order one,
the exponential argument is bounded by `ln(total)` for accepted orders and
positive integer counts. Above one, a very negative argument can become negative
infinity in `f64`; `expm1(-infinity)=-1` is its limiting value. Accumulation occurs
before division so small per-symbol contributions are not individually lost to
large-order scaling. At the largest finite order the final entropy of a
nonconstant law is positive and subnormal on the tested target.

The 532 independent fixtures use direct Decimal powers at 120-digit precision,
with a documented bound for the two orders at least `1e100`. Scientific output
preserves tiny values below `1e-300`. General absolute tolerance is `1e-12` in
Shannon-bit scaling, with `1e-8` relative checks on positive references except
exact order one. This exception inherits Shannon's existing contract. These
thresholds are tests, not universal error bounds. Fixtures beyond `usize::MAX`
are skipped explicitly. Run `python3 scripts/reference_tsallis.py --check`; see
[reference notes](references/tsallis.md) for the asymptotic bound.

## N-gram counts and probabilities

Overlapping block counts remain exact integers bounded by the source length.
`n=0` is rejected before using Rust's window iterator; positive lengths greater
than the input, including `usize::MAX`, give zero occurrences. No `L-n+1`
expression is evaluated on an oversized length, and no `256^n` alphabet table
is constructed.

For nonempty n-gram tables, probabilities use `count as f64 / total as f64`.
Their units are dimensionless fractions of complete block occurrences. The
integer-to-float caveat above applies; no logarithms or probability summation
are performed by the distribution accessors. Callers summing many distinct blocks can accrue
rounding error beyond the single-byte path's 256 terms. No normalization or
clamping is applied. Tests use `1e-12` absolute tolerance on bounded fixtures.
Empty table queries return positive zero and probability iteration is empty.

## Shannon with an explicit base

The explicit-base APIs evaluate the existing base-2 Shannon value and divide
once by `base.log2()`. Validation accepts only finite `base > 1` and runs before
counting or reading probabilities. Base 2 preserves the existing result bit for
bit; all other bases inherit the same probability conversion and summation
limitations. No alternate Shannon algorithm is selected based on the base.

The smallest accepted `f64` base is `1.0_f64.next_up() = 1 + 2^-52`. Its
logarithm is small but positive, so valid inputs produce finite results, even
near that boundary. `f64::MAX` is also accepted. A base expression rounded to
exactly one is invalid. `std::f64::consts::E` selects the supplied floating-point
approximation to `e`, as with every other base parameter.

Absolute entropy error is scaled by `1/log2(base)`, which can be large near one.
Fixtures therefore require `abs(actual - reference) * log2(base) <= 1e-12`, an
absolute tolerance in equivalent bits. For nonzero fixtures whose count totals
are at most `2^53`, relative error must also be at most `1e-12`. These are bounded
test acceptance criteria, not universal guarantees. Very imbalanced larger
count tables inherit Shannon's complementary-count evaluation, which keeps a
dominant symbol's small contribution when its probability rounds to one. The
underlying counts remain exact.

## Total variation distance

The distance uses exact count arithmetic instead of subtracting probabilities
rounded by `Distribution::probability`. For counts `a_i,b_i` and positive totals
`N,M`, accumulate `max(a_i*M-b_i*N,0)` in `u128`, then divide its `f64` conversion
by `(N*M) as f64`. The positive sum is bounded by `N*M`; all intermediate values
fit on 32/64-bit count targets, even when both totals are `usize::MAX`.

Only two integer conversions and one division introduce rounding. Swapping the
inputs preserves the exact numerator and final bits. Identical or proportional
laws yield positive zero, disjoint supports yield one, and a positive rational
distance cannot underflow at these count limits. A distance just below one can
round to one. No probabilities, distances, or count inputs are silently repaired.
For `N=2^64-1`, counts `(N-1,1)` versus `(N-2,1)` give distance
`1/(N*(N-1))`, approximately `2.94e-39`, retained by the integer subtraction.

The independent Python reference evaluates rational half-L1 distance; small
alphabets also use exhaustive event sets. There are 148 fixtures including empty
errors, unequal totals, proportional laws, full supports, and extreme counts.
Nonzero fixtures use `1e-15` relative tolerance; exact zeros are checked bitwise.
This tolerance is validation evidence, not a universal correctly-rounded promise.

## Jensen–Shannon comparisons

The implementation avoids subtracting rounded Shannon entropies. For each symbol
it computes `s/2*g(d)`, where `s=p+q`, `d=|p-q|/s`, and `g` is the positive
binary entropy gap derived in the [reference notes](references/jensen_shannon.md).
An exact integer cross-product difference retains tiny gaps between imported
histograms; floating addition avoids overflowing the cross-product sum. A
positive power series for `d<=1/2`, `ln_1p` above that threshold, endpoint
handling, and compensated outer summation limit cancellation.

Proportional laws yield positive zero; disjoint supports yield one. Other
outputs are not clamped and may slightly exceed the mathematical unit bound.
Rounding near one can hide a small deficit. The distance is the square root of
the same computed divergence and inherits its numerical behavior. No universal
correct-rounding or cross-platform bitwise contract is asserted.

Independent 160-digit references cover 171 pairs, including series-boundary
neighbors, maximum-width products, differing supports, and tiny nonzero values.
Nonzero results use `1e-12` relative tolerance. The floating entropy-identity
oracle uses pairwise summation and `2e-14` absolute tolerance; it cannot validate
relative error for tiny values, so the high-precision fixtures remain necessary.

## Statistical-complexity product

The normalized JS statistical-complexity API retains complementary counts when
evaluating a majority entropy term and reuses exact count differences for JS.
This preserves small positive results near certainty and uniformity. The
entropy factor is the shared Shannon evaluation. See [the regression and reference checks](references/statistical_complexity.md).

## Block entropy

The block distribution API accumulates `-p*log2(p)` with compensated summation;
for a majority count it computes the logarithm from the integer complement
using `ln_1p`. Counts remain exact before conversion, including the complement.
Empty/single-outcome laws return positive zero. The n=1 byte path reuses
Shannon, which shares this kernel, so both paths agree bit for bit. No clamping
or smoothing is applied. The 100-digit independent fixtures use `1e-12` absolute
bit tolerance, a validation threshold rather than a universal error guarantee.
See [details](entropy/block.md) and [references](references/block_entropy.md).

## Conditional entropy by order

Compute `-sum [N(c,a)/m]*log2[N(c,a)/N(c)]` directly; each context total is an
exact integer sum of its observed successor counts. This avoids cancellation
in an entropy difference and enforces matching boundaries. A fixed 256-count
buffer suffices for each context. Deterministic contexts contribute exact zero;
other terms use compensated summation and complementary integer counts with
`ln_1p` for majority successors. Results are not clamped. Order zero delegates
to Shannon; reuse agrees with it bit for bit. The 2,419 Decimal references
use absolute `1e-12` bit tolerance and a rare-transition analytic test also
checks relative error. See [the metric](entropy/conditional_order.md).

## Block-entropy profiles

Each profile entry delegates to the scalar byte block-entropy function and
agrees with it bit-for-bit. The iterator adds no arithmetic, normalization or
clamping. Independent 100-digit fixtures check values at `1e-12` absolute bit
tolerance. Construction and metadata operations have no numeric evaluation;
`nth`, `nth_back` and `last` evaluate only a selected entry. Collecting or summing
performs the requested scalar evaluations and may add caller-side rounding.
See [profile semantics and limits](entropy/block_profile.md).

## Joint entropy

Pair counts and marginal sums are exact integers bounded by the input length.
Joint entropy uses f64 probabilities, compensated summation and the integer
complement in log1p for a majority pair, matching the block-entropy strategy.
The byte/reuse paths agree bit-for-bit; coordinate swapping and diagonal
identity with the existing byte Shannon path are checked within 1e-12 bits,
not promised bit-for-bit. Empty and constant pair laws return positive zero.
See [the definition](entropy/joint.md) and [independent checks](references/joint.md).

## Mutual information near independence

The implementation avoids subtracting rounded entropies. With q equal to the
product of exact marginals, it sums the nonnegative terms `p*ln(p/q)-p+q`,
including absent-cell product mass, then converts nats to bits. Count products
and differences use u128; integer products fit on the supported 32/64-bit targets.
For relative difference magnitude at most 1/4, a power series avoids quadratic
cancellation; other terms use the direct expression. Summation is compensated.
Exact empirical independence yields positive zero without a tolerance cutoff.
Independent 100-digit fixtures check small results relatively; tests also retain
unit product gaps near 2^120 that would disappear if products were first rounded
to f64. See [mutual information](information/mutual.md) and
[verification](references/mutual.md) for the derivation and limits.

## LZ76 normalization

[Explicit scales](complexity/lz76_normalized.md) retain the exact integer parser.
Density evaluates c/N after f64 conversion; asymptotic normalization evaluates
(c/N)*(log2(N)/log2(K)) for N>=2. No integer multiplication, subtractive
cancellation or range clamp is introduced. Empty/singleton asymptotic results
are positive zero. Valid results are finite for representable byte slices;
lengths above 2^53 may lose integer precision on conversion. Platform logarithms
need not be bit-identical across targets. Independent 100-digit reference cases
use 1e-12 absolute tolerance; cached and direct calls agree bitwise on one target.

## Aligned-pair conditional entropy

[Conditional entropy](entropy/conditional.md) evaluates nonnegative conditional
contributions directly, avoiding cancellation in H(X,Y)-H(Y) or H(X)-I(X;Y).
For pair count c and second marginal m, the logarithm uses log1p(-(m-c)/m)
when c>m/2, with the complement formed in integers; otherwise it uses log2(c/m).
Weights are c/N and summation is compensated. Deterministic groups are skipped,
so empty and deterministic results are positive zero. No threshold or clamp
hides small uncertainty. Tests check 100-digit entropy-difference references,
relative accuracy of small nonzero values and an unmaterializable near-certain
count scale in the private arithmetic kernel. Counts from public laws remain
slice-derived; this does not introduce a joint-count import API.

## Self-information and surprisal

[Self-information](information/surprisal.md) evaluates `-log2(p)` directly;
exact powers of two, including subnormal `2^-1074`, give exact integer bits.
`surprisal` uses the shared count kernel: for `c > n/2` it evaluates
`-ln_1p(-(n-c)/n)/ln(2)` with the complement formed in integers, otherwise
`-log2(c/n)`. With counts `[2^60-1, 1]` the majority probability rounds to 1.0,
so `self_information(d.probability(b))` returns zero, while `surprisal` returns
about `1.2512e-18` bits, within `1e-14` relative of `(x+x^2/2)/ln 2`, `x=2^-60`.
Every finite observed value is strictly positive and below 64 bits. Comparisons
with the probability path agree within `1e-12` bits otherwise. Independent
100-digit fixtures use `1e-12` absolute and, below `1e-6` bits, `1e-12` relative
tolerance. Platform logarithms need not be bit-identical across targets.

## Kullback–Leibler divergence

[KL divergence](divergence/kl.md) never divides probabilities. With counts
`a_i, b_i` and totals `n, m`, the exact `u128` products `A_i = a_i*m` and
`B_i = b_i*n` give `p_i/q_i = A_i/B_i`. Each byte observed in P contributes
the nonnegative term `A_i*ln(A_i/B_i) - A_i + B_i` from the private kernel
shared with mutual information, and bytes absent from P contribute the exact
integer mass `n*m - sum B_i`; the total is divided by `n*m*ln 2`. Adding these
terms changes nothing mathematically because `sum_i (B_i - A_i) = 0`, but every
summand is nonnegative, so the result is never negative and is exactly zero for
proportional tables. For `|A_i/B_i - 1| <= 1/4` the kernel sums a power series
from the exact integer difference; terms combine with compensated summation.
The scan returns `+inf` at the first byte with `a_i > 0` and `b_i = 0`, after
both emptiness checks.

Counts `(2^62+1, 2^62-1)` against `(2^62, 2^62)` have probabilities that round
to exactly 0.5, so a probability-based sum returns zero; the count path returns
`2^-124/(2 ln 2) = 3.39e-38` bits within `1e-14` relative, in either direction.
Totals of `2^64-1` fit because each product and `n*m` fit `u128`. Independent
160-digit fixtures (1,263) use `1e-12` absolute and, below `1e-6` bits, `1e-12`
relative tolerance; infinities and positive zeros are checked bitwise. The cost
is `O(256)` time and constant storage without heap allocation. Platform
logarithms need not be bit-identical across targets.

## Hellinger distance

[Hellinger distance](divergence/hellinger.md) never subtracts square roots of
nearly equal probabilities, and uses `1 - BC` only where it cannot cancel. Each byte contributes `((p_i - q_i)/(sqrt p_i + sqrt q_i))^2`, equal to
`(sqrt p_i - sqrt q_i)^2`, where `p_i - q_i = (a_i*m - b_i*n)/(n*m)` takes its
numerator from exact `u128` products and is rounded once on conversion. Bytes
with `a_i*m = b_i*n` contribute nothing, so equal and proportional laws return
positive zero. Terms combine with compensated (Kahan) summation in byte order
into `S = 2*H^2`; the same pass sums the Bhattacharyya coefficient
`BC = sum sqrt(a_i*b_i)/sqrt(n*m)` with exact products. The result is
`sqrt(S/2)` when `S <= 1` and `sqrt(1 - BC)` otherwise, where `BC < 1/2` makes
the subtraction harmless and `BC >= 0` keeps the value at most one. Disjoint
supports return exactly `1.0` from an explicit overlap check. Nothing is
clamped, yet every result lies in `[0, 1]`: the difference form alone rounded
some nearly disjoint pairs to `1.0000000000000002`. Swapping the arguments
performs the same operations, so results are bitwise symmetric.

Counts `(2^62+1, 2^62-1)` against `(2^62, 2^62)` have probabilities that round
to exactly 0.5, so the direct formula returns zero; the count path returns
`1/(2*sqrt(2)*2^62) = 7.67e-20` within `1e-15` relative, in either order.
Totals of `2^64-1` fit because each product and `n*m` fit `u128`. Only
correctly rounded IEEE operations (`+ - * /`, `sqrt`) are involved, so results
do not depend on a platform math library. Independent 160-digit fixtures
(1,302) use `1e-12` absolute and, below `1e-6`, `1e-12` relative tolerance;
zeros and exact ones are checked bitwise, and the largest observed errors
were `1.1e-16` absolute and `2.6e-16` relative. The cost is `O(256)` time and constant storage without
heap allocation.

## Pointwise mutual information

[Pointwise mutual information](information/pointwise.md) never divides rounded
probabilities. Both count products `A = c(a,b)*N` and `B = c_x(a)*c_y(b)` are
exact `u128` integers on supported targets, since every count is at most
64 bits. The private kernel returns exact zero when `A = B`. When
`|A - B| < B/2` (ratios between about 0.5 and 1.5) it evaluates
`ln_1p(±|A - B|/B)/ln 2`, with `|A - B|` formed exactly in integers and rounded
once on conversion, so departures from independence far below `f64` resolution
of the products keep their sign and relative accuracy. Otherwise it evaluates
`log2(A/B)` of the rounded quotient, where `|PMI|` is at least about 0.58 bits;
exact powers of two (ratios 2, 1/2, 1/4, ...) give exact integers. The byte
form builds the sparse joint table (`O(N log(s+1))` time, `O(s)` heap); the
reusable form derives both marginal counts in `O(s+256)` time with no heap
allocation.

For counts `[[k+1, k], [k+2, k+1]]` with `k = 2^19`, `A - B = 1` with
`B = 1099515822083`, and the result is `1.3121184906e-12` bits; dividing the
rounded probabilities gives `1.3121234960e-12` (relative error `3.8e-6`).
A private test checks unit gaps between products near `2^120` and `2^128`,
which convert to the same `f64`, within `1e-15` relative of `±1/(B ln 2)`.
Independent 120-digit fixtures (1,539) use `1e-12` absolute and, below
`1e-6` bits, `1e-12` relative tolerance; zeros, `-inf` and errors must match
exactly. Platform logarithms need not be bit-identical across targets.
