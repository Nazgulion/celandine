# Mathematical conventions

The library implements empirical, single-symbol Shannon, Hartley, Rényi, collision,
min-entropy, and Tsallis entropy for finite byte sequences, plus overlapping
byte n-grams, their counts, empirical block probabilities, and total variation
and Jensen–Shannon comparisons between byte distributions. The project plan
is the architectural specification; later metrics remain future work.

## Units and arithmetic

Default Shannon, Hartley, Rényi, collision, and min-entropy use base-2 logarithms and
are reported in **bits per symbol**. Tsallis uses the fixed Shannon-bit scaling
defined below; its values are not generally average code lengths. All probability
and entropy arithmetic uses `f64`. Explicit Shannon-base APIs select other
information units as described below; there is no normalized-entropy API yet.
Counts and sample sizes use `usize`.

## Counts and empirical probabilities

For a sequence of length `n > 0`, let `c[b]` be the number of occurrences of byte
`b`. The empirical probability is `p[b] = c[b] / n`. The alphabet has 256 possible
values; the observed support consists only of bytes with positive counts.
Sample size, support size, and alphabet cardinality are different quantities.

`ByteHistogram` owns `[usize; 256]` and its total. Fields are private and immutable
through the public API. The total equals the integer sum of the counts.
Construction from a slice cannot overflow: no count exceeds the slice length.
Construction from an existing count array checks the sum and returns
`CountOverflow` if it exceeds `usize::MAX`.

`Distribution` owns one histogram. It derives probabilities lazily, retaining
the exact counts and sample size, without storing another table or recounting
the original sequence. Its probability iterator covers **all 256 bytes in byte
order**, including zero entries. Support size counts positive integer counts.
For nonempty input the probabilities sum to one mathematically; the floating
sum can differ slightly from one.

## Empty and constant inputs

The following entropy conventions refer to single-byte distributions. For
overlapping n-gram empty states and block entropy, see their sections below.

An empty histogram/distribution has sample size zero, support size zero, and
returns zero for each probability query. This is an **empty empirical state**,
not a normalized probability distribution: there is no empirical law when no
observations exist. All implemented entropies return positive `0.0` for this state
by API convention, after validating any order parameter. This does not define a
probability law on an empty sample or assert that `log2(0)` is zero. Callers needing to distinguish
missing data must check `sample_size()` or `is_empty()` first.

Every nonempty constant sequence has one probability equal to one and entropy
exactly positive `0.0`. Zero-probability terms contribute zero, using the
continuous extension `0 log2(0) = 0`; the implementation never evaluates `log2(0)`.

## Hartley support convention

For a nonempty empirical distribution, Hartley entropy is `H0 = log2(k)`, where
`k` is the number of strictly positive integer counts. Unobserved byte values do
not contribute. Frequencies and sample size do not affect the result once the
observed support is fixed. No probability conversion or numerical threshold is
used to decide support, including for very large counts.

The result is in bits per symbol, with `0 <= H0 <= 8`. It is the Shannon entropy
of a uniform law on the observed support and the order-zero Rényi entropy of the
empirical law. For nonempty input, `H_Shannon <= H0`, with equality when the
observed frequencies are uniform (subject to floating-point tolerance).

This measures observed possibilities, not a known theoretical alphabet or an
unknown source's full support. A finite sample can miss possible source symbols.
The empty-state extension is shared with Shannon, not derived from the formula.

## Validation and normalization

Only integer counts and byte slices can construct this milestone's empirical
distribution. Arbitrary floating-point probability vectors are deliberately
not accepted. Negative, NaN, infinite, or non-unit-mass probability vectors
therefore cannot enter the API. Validation is by construction, with checked
count totals, rather than approximate floating-point acceptance.

Dividing counts by their sample size is the explicit definition of an empirical
law, not repair of an invalid probability vector. There is no automatic
renormalization, smoothing, clamping, or discarded invalid value. An eventual
probability-vector API must separately specify an explicit finite tolerance,
reject negative/nonfinite entries and invalid mass, and expose any normalization
as an explicit operation. That API is deferred.

## Tolerance and reproducibility

Default-unit tests compare entropy with absolute tolerance `1e-12` in the documented units
and probability sums with absolute tolerance `1e-12`. These are test acceptance thresholds for the
256-symbol `f64` path, not changes to the mathematical definition or rigorous
error bounds for every platform. No runtime tolerance is used to alter output.
See [numerical behavior](numerical-behavior.md) for precision limitations.

Explicit Shannon-base tests convert absolute errors back to bit scale before
applying that tolerance, because bases near one amplify absolute errors in the
selected units. Their independent fixtures also check relative accuracy for
count totals at most `2^53`; see the explicit-base numerical notes.

Counting and summation order are deterministic. Repeated calls in the same
binary/runtime produce identical results. Bitwise equality across platforms,
compiler versions, or math-library implementations is not promised.

## Meaning of the result

These mathematical quantities are exact for the empirical law; their numerical
values are evaluated approximately in floating point. Used to infer an unknown
source's Shannon entropy, the empirical Shannon result is the plug-in estimator,
with finite-sample bias. Hartley uses only observed support and cannot recover
unseen source symbols. None measures temporal dependence or an unknown
source's entropy rate. Permuting input preserves their computed results.

## Rényi orders

`renyi_entropy(data, alpha)` and `renyi_entropy_distribution(distribution, alpha)`
accept every finite nonnegative `f64` order and positive infinity. Negative zero
is order zero. Negative orders (including negative infinity) and NaN return
`InvalidRenyiOrder`, even for empty or constant data. Validation precedes counting
in the byte entry point. Valid calls return `Ok(f64)` in bits per symbol.

For finite positive `alpha != 1`, use
`H_alpha = log2(sum(p_i^alpha)) / (1 - alpha)` over positive empirical counts.
Order zero uses exact observed support (Hartley); order one delegates to Shannon;
positive infinity uses `-log2(max(p_i))`. Zero-count symbols never contribute,
including at order zero; no `0^0` is evaluated. Empty and singleton support return
positive zero for every valid order, under the existing empty-state convention.

Mathematically, entropy is nonincreasing in order and lies between zero and
`log2(support) <= 8`. Uniform empirical distributions have that upper-bound value
for every order. No near-one interval is replaced with Shannon: only exact order
one delegates. The numerical formulas are detailed in `numerical-behavior.md`.
Negative-order entropy and arbitrary probability-vector input remain out of scope.

## Collision entropy

`collision_entropy(data)` and `collision_entropy_distribution(distribution)`
return `f64` in bits per symbol. They evaluate Rényi entropy at the fixed valid
order two: `H2 = -log2(sum_i p_i^2)`. No parameter validation or `Result` is
needed at these entry points. Empty input returns positive zero by convention;
a nonempty constant sequence returns positive zero mathematically.

For a nonempty empirical law, `sum_i p_i^2` is the probability that two independent
draws with replacement have equal symbols. Equivalently, among all `n*n` ordered
pairs of sample positions, including pairing a position with itself, exactly
`sum_i c_i*c_i` have equal symbols. This is not adjacent-pair counting and not
sampling without replacement. The API returns entropy, not the matching probability.
The draws are a mathematical interpretation of the empirical law, not an
assumption that the original observations were independent.

Collision entropy is exact for the empirical law up to floating-point rounding;
it is a plug-in estimate when used to infer a source quantity. No correction for
finite-sample bias or unseen symbols is applied. For nonempty input,
`0 <= H2 <= H_Shannon <= H0 <= 8`, with equality throughout for uniform frequencies.
The implementation shares Rényi's order-two numerical behavior and does not
recount an existing distribution or allocate memory.

## Min-entropy

`min_entropy(data)` and `min_entropy_distribution(distribution)` return `f64`
in bits per symbol: `H_inf = -log2(p_max)`, where `p_max = max_i c_i / n` for a
nonempty sample. They use the positive-infinite-order Rényi limit with no user
parameter. Empty input returns positive zero by convention, without defining a
maximum empirical probability; constant input returns positive zero mathematically.

`p_max` is the greatest probability of a correct fixed-symbol guess for one draw
from the empirical law. Its negative logarithm is the minimum surprise among
observed symbols. Tied maxima give the same result; no symbol label is selected
or returned. Other frequencies matter only through the total and largest count.
The result ignores order and does not infer conditional uncertainty, entropy
rate, or an unknown source's probabilities. No independence assumption is made
about the observations.

For nonempty input, `0 <= H_inf <= H2 <= H_Shannon <= H0 <= 8`. Uniform empirical
frequencies give `log2(support_size)` for all these measures. The function reuses
the stable Rényi infinity calculation and retains its floating-point contract.

## Tsallis orders and scale

`tsallis_entropy(data, q)` and `tsallis_entropy_distribution(distribution, q)`
accept finite nonnegative `f64` orders. Negative zero is order zero. Negative
orders, NaN, and both infinities return `InvalidTsallisOrder` before empty or
constant handling, and before counting in the byte API. Valid calls return
`Result<f64, InvalidTsallisOrder>`.

For nonempty input and `q != 1`, define
`S_q = (1 - sum_i p_i^q) / (q - 1) / ln(2)` over positive empirical counts.
The constant `1/ln(2)` is fixed across orders: the `q -> 1` limit is base-2
Shannon entropy. We call this **Shannon-bit scaling**. The unscaled formula in
the plan has a natural-log Shannon limit; its allowed convention choice is made
explicit here. This is not division by the maximum entropy or a repair of the
probability distribution. Other generalized-logarithm scalings are not used.

At exact `q=1`, delegate to Shannon, including its numerical limitations. At
`q=0`, return `(k-1)/ln(2)` for observed support `k>0`; unobserved symbols are
excluded and `0^0` is never evaluated. Empty and constant inputs return positive
zero for every valid order. Empty input has no empirical law and is handled
before the formula. Infinite-order Tsallis limits are outside this API.

For support `k>=1`, the maximum is the uniform-law value
`U_q(k) = (1-k^(1-q))/(q-1)/ln(2)` when `q!=1`, and `U_1(k)=log2(k)`.
Thus `0 <= S_q <= U_q(k) <= 255/ln(2)` for byte distributions with `q>=0`.
This is not an 8-bit bound. Entropy is nonincreasing in `q`, and uniform laws
usually have different values at different orders. Rounding can slightly violate
bounds; results are not clamped. At `q=2`, the value is the probability of two
independent draws differing, divided by `ln(2)`, not collision entropy itself.

For independent product laws `P` and `Q`, this scaling gives
`S_q(P*Q) = S_q(P) + S_q(Q) + (1-q)*ln(2)*S_q(P)*S_q(Q)`.
This composition rule illustrates why Tsallis is generally not an additive
average code length. The implemented quantity concerns the empirical law and
ignores sequence order; it assumes no source model or independence of input bytes.

## Overlapping n-grams

`transforms::ngrams(data, n)` returns borrowed contiguous byte blocks at step
one. `distribution::ngram_counts` and `distribution::ngram_probabilities` tally
these same occurrences. With input length `L`, the total is `m = L-n+1` for
`1 <= n <= L`, otherwise zero for valid `n`. The positive block length is
retained even when no blocks exist. Length zero returns `InvalidNgramLength`
from all three functions, before observing input, including empty input.

No padding, wrapping, text decoding, or boundary markers are applied. At `n=1`
counts agree with the existing byte histogram. At `n=L>0` there is one block.
All larger lengths, including `usize::MAX`, yield empty results without overflow.
For `ABABA`, length two yields `AB, BA, AB, BA`; counts are two each and the
probabilities are `2/4 = 0.5`. Occurrences overlap and need not be independent.

`NgramCounts` owns a sorted tree of borrowed block keys and exact positive
`usize` counts. Its sum equals `m <= L`. `NgramDistribution` owns these counts
and derives dimensionless `f64` probabilities as `count/m` without a second
stored table. Both iterate over observed blocks only, in lexicographic byte
order. Queries for absent or wrong-length blocks return zero. An empty state
has zero support, no iterator entries, and probability queries return positive
zero; it is not a normalized law. The source must outlive both representations.

Extraction, count reuse, and table queries allocate no memory. Nonempty count
construction allocates tree storage proportional to distinct observed blocks.
These APIs describe empirical block statistics and do not add entropy metrics.
See [the n-gram guide](ngrams.md) for references, costs, and limits.

## Explicit Shannon logarithm bases

`shannon_with_base(data, base)` and `shannon_distribution_with_base(d, base)`
return `Result<f64, InvalidLogBase>`. A base must be finite and strictly greater
than one. NaN, infinities, zero, negative values, one, and positive values below
one are rejected before counting or evaluating entropy, including empty input.
Bases below one are excluded because their logarithms are decreasing and give
negative entropy for nonconstant distributions. No invalid base is substituted.

For a valid base `b`, `H_b = -sum_i p_i log_b(p_i) = H_2/log2(b)`. Here `p_i`
is the observed probability of byte `i`, and `H_2` is default Shannon in bits.
The subscript 2 here denotes the logarithm base, not a Rényi order. Base 2 gives
bits, base `e` gives nats, and base 10 gives decimal information units, all per
symbol. `ABCD` has four probabilities of `1/4`, giving 2 bits, approximately
1.386294 nats, or 0.602060 decimal units per symbol. For support `k > 0`, the
range is `0 <= H_b <= log2(k)/log2(b)` up to rounding, rather than a fixed 8-bit bound.

The two default Shannon APIs are unchanged. Explicit base 2 agrees bit-for-bit
with them; other bases divide that same result by `log2(base)`. Empty and constant
inputs return positive zero after base validation. Other entropy families retain
their current scales. See [Shannon units](entropy/shannon_base.md) for historical
context, validation, complexity, and numerical limits.

## Total variation distance

`divergence::total_variation_distance(x, y)` and
`divergence::total_variation_distance_distribution(p, q)` return
`Result<f64, EmptyDistribution>`. Both laws must be nonempty; either empty input,
including both, is an error. The byte wrapper validates before counting.
Different positive sample sizes are allowed; bytes are compared by shared label,
not paired by position. Arbitrary probability vectors are not accepted.

The dimensionless distance is `TV(P,Q) = sum_i |p_i-q_i| / 2`, in `[0,1]`.
`AAAB` and `AB` have probabilities `(3/4,1/4)` and `(1/2,1/2)`, hence TV is
`(1/4+1/4)/2 = 0.25`. Equal laws return positive zero; disjoint supports give one.
No smoothing, clamping, or source-model inference is applied. Integer products
and differences precede floating conversion; see the [metric guide](divergence/total_variation.md)
for the formula's terms, historical context, exactness, costs, and limits.

## Jensen–Shannon divergence and distance

For nonempty byte laws `P,Q`, let `M=(P+Q)/2`. Equal-weight divergence is
`J=(KL(P||M)+KL(Q||M))/2=H(M)-(H(P)+H(Q))/2` in bits, using base-2 logs.
A zero numerator contributes zero. Each law has weight one half, independently
of sample length. Distance is the separately named `sqrt(J)` in square-root-bit
units. Both have mathematical range `[0,1]`; equal laws return positive zero
and disjoint supports one. The distance, rather than the divergence, is a metric
on laws. Input order is discarded, so neither is a metric distinguishing sequences.

Both byte and `_distribution` APIs return `Result<f64, EmptyDistribution>` and
reject either empty sample, including two empties. The shared error's display
message now says “comparison requires two nonempty distributions”; its public
type/path and total variation's mathematical behavior are unchanged. No smoothing,
pooling by sample size or adjustable weights/bases is introduced. Directed KL
divergence is a separate API, described below.

For `A` versus `AB`, the mixture is `(3/4,1/4)`, so divergence is
`0.8112781244591328-0.5=0.31127812445913283` bits and distance is about
`0.5579230452841438`. See the [divergence guide](divergence/jensen_shannon.md)
and [distance guide](divergence/jensen_shannon_distance.md) for history, formula
terms, costs, and rounding limits.

## Subword complexity

`complexity::subword_complexity(x, n)` returns the exact integer number of
contiguous, overlapping, distinct n-byte blocks of sample `x`. Repeated blocks
count once. The empty word gives `p_x(0)=1` even for empty input; `n > len(x)`
gives zero. Every `usize` is valid. Raw n-gram APIs still reject zero lengths.
For `ABABA`, length-two occurrences are `AB,BA,AB,BA`, so the result is 2 blocks.

`subword_complexity_profile(x)` lazily yields lengths `0..=len(x)`, including
`[1]` for empty input. Its entries are counts, not bits or estimates of a source.
Finite profiles need not increase; byte reversal and bijective relabeling preserve
counts but arbitrary reordering need not. Full profiles can be expensive;
bound the consumed prefix for large inputs. See the [metric guide](complexity/subword.md)
for history, formula terms, exact bounds, algorithmic costs, and limitations.

## LZ76 complexity

`complexity::lz76_complexity(x)` counts components of the exhaustive Lempel–Ziv
1976 production history. At each start, copy the longest match beginning earlier,
then add one new byte unless the input ends. Overlapping copies are allowed.
Count any remaining reproducible suffix once; append no sentinel or empty phrase.
`AAAA` gives `A | AAA`, hence 2 phrases. Empty input gives 0, one byte gives 1,
and nonempty length `N` gives an exact integer in `1..=N` (at least 2 for `N>=2`).

The result is a raw phrase count, without normalization or source inference.
Bijective byte renaming preserves it; reversal need not (`AAB` gives 2, `BAA` 3).
The scalar implementation uses no heap and quadratic worst-case time. See the
[metric guide](complexity/lz76.md) for formula terms, history, examples, and limits.

## Compression measurements

C(x) is a fresh complete stream length in bytes; R(x) = C(x)/|x| is dimensionless.
The stream includes framing, checksums, and finalization. Empty length is delegated
to the backend; empty ratio errors before compression. Ratios can exceed one.
No overhead subtraction or normalization is implicit. Generic failures preserve
the backend's error. Optional `Zlib` fixes miniz_oxide 0.9.1, level 6, default
strategy, a 32 KiB window, and no preset/shared dictionary. See the
[definition, worked examples, limits, and references](compression.md).

## Ordered NCD

NCD(x,y) = [C(xy)-min(C(x),C(y))]/max(C(x),C(y)), in dimensionless units,
uses fresh complete streams and raw left-then-right concatenation. Empty inputs
are encoded normally; two zero individual compressed sizes error. Signed integer
differences precede floating conversion; results are not clamped, symmetrized or
forced to zero for identical inputs. Components expose C(x), C(y), C(xy). See
[the definition, error conventions and limits](compression/ncd.md).

## Sliding windows

`windows(data, size, step)` selects complete byte slices at starts k*step for
nonnegative integer k. Both parameters must be positive; size zero takes error
precedence. Empty/undersized input yields none. Reverse traversal preserves the
forward grid, duplicate occurrences remain, and no tail is padded. See the
[formula, units and worked examples](transforms/windows.md).

## Fixed blocks

`blocks(data, b)` requires positive b bytes, yields floor(L/b) complete adjacent
blocks, and exposes the original L mod b suffix through `.remainder()`. Zero size
is an error even on empty input. Reversing preserves the forward partition;
consuming or skipping never changes that original tail. See the
[definition and worked examples](transforms/blocks.md).

## Normalized Jensen–Shannon statistical complexity

`C = (H(P)/log2(K))*(J(P,U_K)/Jmax(K))` uses explicit K in 2..=256, including
unobserved states. Validation checks K, nonempty input, then support <=K. It is
dimensionless, frequency-based, and separately normalizes both factors, not the
maximum product. See the [complete convention](complexity/jensen_shannon.md).

## Overlapping block entropy

`block_entropy(data,n)` applies Shannon entropy to overlapping complete n-byte
blocks; `block_entropy_distribution` reuses their count table. Units are bits
per block, without dividing by n. Zero n is invalid even for empty input;
no observations or one distinct block returns positive zero. Single-byte blocks
agree with Shannon. There is no padding, wraparound, smoothing or source-rate
claim. Different n use different observation sets, so finite empirical H_n is
not necessarily monotonic and adjacent differences are not automatically
conditional entropy. See [the definition and worked example](entropy/block.md).

## Conditional entropy by sequence order

For order k, use targets at positions k through L-1 and their preceding k-byte
contexts. Both joint and context counts come from these same L-k observations;
exclude a terminal context with no following byte. The result is the weighted
conditional Shannon entropy in bits per predicted byte. Order zero equals
byte Shannon; no observations or deterministic observed transitions give
positive zero. Every usize order is accepted, including maximum values.
Reuse takes `(k+1)`-grams and infers k. There is no smoothing or source-rate
claim; finite estimates need not decrease across orders with changing target
sets. See [formula and examples](entropy/conditional_order.md).

## Block-entropy profiles

`block_entropy_profile(data,max_order)` yields H_1 through H_r, with
r=min(max_order,input length). Units at length n are bits per n-byte block.
An empty input or zero maximum gives an empty iterator; there is no H_0 or
unobserved-length tail. This does not change the scalar empty/oversized zero
convention. Each value uses the existing scalar byte API exactly. The finite
profile need not be monotonic or concave, and adjacent differences are not
generally conditional entropy. See [definition and iterator contract](entropy/block_profile.md).

## Joint byte observations

Joint APIs pair equal-length inputs position by position, without truncation,
padding or implicit independence. `LengthMismatch` precedes counting when
lengths differ. N is the number of pairs, not combined byte length; marginals
sum the same exact joint counts. Empty/empty is an empty empirical state with
zero query probabilities and entropy zero by convention. Joint entropy uses
base two, bits per pair, with observed support at most 65,536. See
[joint distributions](joint-distributions.md) and [joint entropy](entropy/joint.md).

## Mutual information

Mutual information uses the same aligned equal-length sample as the joint law:
`I=sum p(a,b)*log2(p(a,b)/(p_x(a)*p_y(b)))`, in bits per pair. Empty/empty
returns zero; unequal lengths return `LengthMismatch`. A positive joint cell
always has positive marginals; zero joint cells contribute zero to the defining
sum. No normalization, smoothing, bias correction or source model is implicit.
See [the definition](information/mutual.md) for bounds and limitations.

## Explicit LZ76 scales

[Named normalization conventions](complexity/lz76_normalized.md) use the same
exhaustive count c and length N: density c/N, asymptotic c*log_K(N)/N.
Both are dimensionless. Empty inputs return zero for valid K; a singleton has
density one and asymptotic zero. K is a declared cardinality in 2..=256 with
observed support at most K, not a bound on numeric byte labels. Validate K range
before support, including empty input. Constant strings retain their raw two
phrases. Asymptotic results may exceed one; no clamp or inferred alphabet is used.
A summary owns exact length/count/support and reuses them for O(1) queries.

## Conditional entropy of aligned pairs

`entropy::conditional_entropy(x,y)` is H(X|Y), targeting the first coordinate
and conditioning on the second, in bits per target-byte observation. For pair
counts c(a,b), total N and second marginal m(b), sum
`-(c(a,b)/N)*log2(c(a,b)/m(b))` over observed pairs. The reused joint law preserves
its construction order. Equal lengths are required; mismatch errors precede
counting, and empty/empty returns positive zero. Deterministic X-given-Y groups
contribute zero, while nonempty groups receive their empirical frequency weights.
The quantity is generally asymmetric and bounded by H(X), mathematically at
most 8 bits. See [the definition](entropy/conditional.md); this is separate from
next-byte conditional entropy by sequence order.

## Self-information and surprisal

`information::self_information(p)` is `-log2(p)` in bits for finite p in
`[0, 1]`. NaN, infinities, negative values and values above one return
`InvalidProbability`; nothing is clamped. Zero, including `-0.0`, returns
`+inf` and one returns positive zero. `information::surprisal(b, d)` is
`-log2(c_b/n)` for byte count c_b and sample size n of an empirical byte law:
an empty law returns `EmptyDistribution`, an unobserved byte `+inf`, a byte
observed every time positive zero. Shannon entropy equals the probability-weighted
mean surprisal over observed bytes. No smoothing, pseudo-counts or sequence
aggregates (mean, total or maximum surprisal) are implied. See
[the definition](information/surprisal.md).

## Kullback–Leibler divergence

`divergence::kl_divergence(p, q)` and `divergence::kl_divergence_distribution(p, q)`
return `D(P||Q) = sum over bytes with p_i > 0 of p_i*log2(p_i/q_i)` in bits,
as `Result<f64, EmptyDistribution>`. The first argument is the reference law
`P`, the second the comparison law `Q`; the quantity is asymmetric. Either
empty input, including both, is an error, checked before support. A byte with
`p_i > 0` and `q_i = 0` makes the result `+inf`; bytes with `p_i = 0`
contribute nothing even when `q_i > 0`. Equal laws, including proportional count
tables of different sizes, return positive zero; other finite values are
positive and at most `log2(m)` for comparison sample size m. `AAAB` against
`AB` gives `(3/4)log2(3) - 1 = 0.188722` bits; `AB` against `AAAB` gives
`0.207519`. No smoothing, pseudo-counts or symmetrization is applied; the
plan's smoothed variant is deferred. See [the definition](divergence/kl.md).

## Hellinger distance

`divergence::hellinger_distance(x, y)` and
`divergence::hellinger_distance_distribution(p, q)` return
`H(P,Q) = (1/sqrt 2)*sqrt(sum over all 256 bytes of (sqrt p_i - sqrt q_i)^2)`
as `Result<f64, EmptyDistribution>`. The value is dimensionless (not bits), in
`[0, 1]`, symmetric bit for bit, and a metric. It equals `sqrt(1 - BC)` with
the Bhattacharyya coefficient `BC = sum sqrt(p_i*q_i)`. Either empty input,
including both, is an error. Equal laws, including proportional count tables of
different sizes, return positive zero; disjoint supports return exactly one,
decided by an overlap check. Every value lies in `[0, 1]` without clamping;
laws whose shared mass is below double resolution round to one.
`AAAB` against `AB` gives `sqrt(1 - cos(pi/12)) = 0.184592`. The `1/sqrt 2`
factor follows the project plan; texts that omit it report `sqrt(2)*H` in
`[0, sqrt 2]`, and some call `H^2` the Hellinger distance. Bhattacharyya
coefficient and distance APIs are not provided. See
[the definition](divergence/hellinger.md).

## Pointwise mutual information

`information::pointwise_mutual_information(x, y, (a, b))` and
`information::pointwise_mutual_information_distribution(d, (a, b))` return
`PMI(a,b) = log2(p(a,b)/(p_x(a)*p_y(b))) = log2(c(a,b)*N/(c_x(a)*c_y(b)))` in
bits for the aligned joint law, as `Result<f64, PointwiseMutualInformationError>`.
The query is ordered: `a` is looked up in the first coordinate and `b` in the
second, so `PMI_xy(a,b) = PMI_yx(b,a)`. Errors are checked in order:
`LengthMismatch` (byte form, before counting), `EmptyDistribution`, then
`UnobservedSymbol` when `c_x(a) = 0` or `c_y(b) = 0`, where the ratio is `0/0`.
A pair never observed together although both bytes occur returns `-inf`.
Exact independence for the pair (`c*N = c_x*c_y`) returns positive zero; other
values are finite, nonzero and satisfy
`-log2 N <= PMI <= min(-log2 p_x(a), -log2 p_y(b))`, with equality on the right
when `c = c_x` or `c = c_y`. Mutual information is the probability-weighted
mean of PMI over observed pairs. No smoothing, minimum count, normalized PMI
or positive PMI is implied. See [the definition](information/pointwise.md).
