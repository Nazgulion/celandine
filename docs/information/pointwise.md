# Pointwise mutual information

Pointwise mutual information (PMI) scores one pair of aligned bytes: does byte
`a` in the first input occur at the same positions as byte `b` in the second
input more often, or less often, than their separate frequencies would predict
if the two inputs were unrelated? The answer is in bits. Mutual information is
the average of these scores over all observed pairs.

## Short history

Robert Fano's textbook *Transmission of Information: A Statistical Theory of
Communications* (MIT Press and Wiley, 1961) defined the mutual information
between two individual events, `I(x;y) = log(P(x|y)/P(x))`, the amount of
information one event provides about the other; averaging it over all event
pairs gives Shannon's mutual information. Kenneth Church and Patrick Hanks
popularized the quantity for word association in *Word Association Norms,
Mutual Information, and Lexicography* (Computational Linguistics 16(1), 22–29,
1990, [ACL Anthology](https://aclanthology.org/J90-1003/)), estimating
probabilities from co-occurrence counts in a large text corpus and citing
Fano for the definition. The name *pointwise* mutual information came later
into common use to distinguish the per-pair score from its average.

## Why it matters

Mutual information says whether two aligned sequences are dependent overall;
PMI says which particular pairs carry that dependence and in which direction.
A positive score marks a pair that co-occurs more than independence predicts
(an association), a negative score a pair that avoids each other, and zero a
pair whose co-occurrence is exactly what the marginal frequencies predict.
These are exact statements about the observed joint law, not tests of
significance or estimates of a source.

## Formula and units

```text
PMI(a,b) = log2( p(a,b) / (p_x(a) * p_y(b)) )
         = log2( c(a,b) * N / (c_x(a) * c_y(b)) )
I(X;Y)   = sum over observed pairs (a,b) of p(a,b) * PMI(a,b)
```

`x` and `y` are equal-length byte inputs paired position by position, and
`N` is the number of pairs. `c(a,b)` counts positions `i` with `x[i] = a` and
`y[i] = b`; `c_x(a)` counts `a` in `x` and `c_y(b)` counts `b` in `y`, so
`p(a,b) = c(a,b)/N`, `p_x(a) = c_x(a)/N` and `p_y(b) = c_y(b)/N`. The query is
the ordered pair `(a, b)`: `a` is always looked up in the first input and `b` in
the second. The denominator `p_x(a)*p_y(b)` is the joint probability that the
pair would have if the two inputs were independent with the same marginals.
Base 2 gives **bits** (per pair occurrence). Equivalently,
`PMI(a,b) = log2(p(a|b)/p_x(a))`: how much more likely `a` becomes once `b` is
seen.

## Worked example

`x = AAAB`, `y = XXYX` has N = 4 pairs: AX twice, AY once, BX once. Marginal
counts are `c_x(A) = 3`, `c_x(B) = 1`, `c_y(X) = 3`, `c_y(Y) = 1`.

```text
PMI(A,X) = log2(2*4/(3*3)) = log2(8/9) = -0.169925   (slightly avoided)
PMI(A,Y) = log2(1*4/(3*1)) = log2(4/3) =  0.415037   (associated)
PMI(B,X) = log2(1*4/(1*3)) = log2(4/3) =  0.415037
PMI(B,Y) = log2(0*4/(1*1)) = -inf                    (both occur, never together)
I(X;Y)   = (2/4)(-0.169925) + (1/4)(0.415037) + (1/4)(0.415037) = 0.122556 bits/pair
```

`Y` occurs only with `A`, so `PMI(A,Y)` reaches its upper bound
`-log2 p_x(A) = log2(4/3)`. For `AABB` against `XXYY`, `PMI(A,X) = log2 2 = 1`
bit; for `AABB` against `XYXY` every pair has PMI exactly 0.

```rust
use celandine::information::{
    pointwise_mutual_information as pmi, PointwiseMutualInformationError,
};
let bits = pmi(b"AAAB", b"XXYX", (b'A', b'Y'))?;
assert!((bits - (4.0f64 / 3.0).log2()).abs() < 1e-12);
assert!(pmi(b"AAAB", b"XXYX", (b'A', b'X'))? < 0.0);
assert_eq!(pmi(b"AAAB", b"XXYX", (b'B', b'Y'))?, f64::NEG_INFINITY);
assert_eq!(pmi(b"AABB", b"XYXY", (b'A', b'X'))?, 0.0);
// The pair follows the argument order: swap both together.
assert_eq!(pmi(b"XXYX", b"AAAB", (b'Y', b'A'))?, bits);
assert_eq!(
    pmi(b"AAAB", b"XXYX", (b'X', b'A')),
    Err(PointwiseMutualInformationError::UnobservedSymbol)
);
# Ok::<(), PointwiseMutualInformationError>(())
```

## Domain, range and edge cases

Errors are checked in this order. Unequal input lengths return
`LengthMismatch` before anything is counted (byte form only). An empty joint
law (two empty inputs or an empty reused law) returns `EmptyDistribution`,
whatever the query. If `a` never occurs in the first input, or `b` never in
the second, the ratio is `0/0` and the result is `UnobservedSymbol`; querying
`(X, A)` when `X` occurs only in the second input is such a case. If both bytes
occur but never at the same position, the result is negative infinity, the
limit `log2 0`. There are no parameters, smoothing or pseudo-counts.

Every other result is finite and satisfies

```text
-log2 N <= PMI(a,b) <= min(-log2 p_x(a), -log2 p_y(b))
```

with equality on the right exactly when one coordinate determines the other
for this pair (`c(a,b) = c_y(b)` or `c(a,b) = c_x(a)`). The upper bound is at
most `log2 N`, so values never exceed 64 bits on 64-bit targets. Exact empirical
independence for the pair (`c(a,b)*N = c_x(a)*c_y(b)`) returns positive zero,
including every pair of a law that factorizes. A singleton or constant input
gives zero for its observed pair. PMI is not symmetric in argument order alone:
`PMI_xy(a,b) = PMI_yx(b,a)`, so swap the pair with the inputs. Relabeling the
bytes of either coordinate (with the query) leaves it unchanged, as does
scaling every count. It is an exact property of the empirical law, not an
estimate of a source's PMI.

## Computation, complexity and numerical behavior

The byte form builds the sparse joint law (`O(N log(s+1))` time, `O(s)` heap
for s observed pairs) like the other joint APIs, then calls the reusable form.
`pointwise_mutual_information_distribution` derives the two marginal counts in
`O(s+256)` time, looks up the pair in `O(log(s+1))`, and allocates nothing, so
querying many pairs reuses one law without recounting.

The ratio is never formed from rounded probabilities. On supported targets
counts have at most 64 bits, so `c(a,b)*N` and `c_x(a)*c_y(b)` are exact `u128`
integers; equal products return exact zero. When the two products are within
a factor of about 1.5 (their difference is below half the denominator), the
result is `ln_1p(±|difference|/denominator)/ln 2`, with the difference formed
exactly in integers, so a tiny departure from independence keeps its sign and
relative accuracy. Otherwise it is `log2` of the rounded quotient, so exact
powers of two give exact integers (ratio 2 gives 1, ratio 1/4 gives -2).

For counts `[[k+1, k], [k+2, k+1]]` with `k = 2^19`, `c*N - c_x*c_y = 1` while
`c_x*c_y = 1099515822083`, so `PMI(0,0) = 1.3121184906e-12` bits. Dividing the
rounded probabilities gives `1.3121234960e-12`, wrong in the sixth digit. Tests
compare 1,539 independent 120-digit references with `1e-12` absolute and, below
`1e-6` bits, `1e-12` relative tolerance; zeros, infinities and errors must match
exactly. Platform logarithms need not be bit-identical across targets. See
[numerical behavior](../numerical-behavior.md).

## Limits and related APIs

A single pair's PMI is noisy in small samples: rare pairs can score high by
chance, and PMI favors rare events (one co-occurrence of two bytes seen once
each in N pairs scores `log2 N`). No smoothing, significance test or minimum
count is applied. Normalized PMI (dividing by `-log2 p(a,b)`) and positive PMI
(clipping negative values to zero) are common variants that are not provided.
Related APIs: [mutual information](mutual.md), the probability-weighted mean
of PMI; [self-information and surprisal](surprisal.md), which supply the upper
bounds `-log2 p_x(a)` and `-log2 p_y(b)`; and the
[joint distribution](../joint-distributions.md) that holds the counts. See
[references and verification](../references/pointwise.md).
