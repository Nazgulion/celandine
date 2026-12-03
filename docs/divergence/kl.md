# Kullback–Leibler divergence

Kullback–Leibler (KL) divergence `D(P||Q)` measures how far a comparison law
`Q` is from a reference law `P`, in bits: the average extra cost of describing
data drawn from `P` as if it came from `Q`. **The first argument is the
reference law `P`; the second is the comparison law `Q`.** Swapping them asks a
different question and usually gives a different answer. Here both laws are
observed byte compositions; nothing about how the sequences arose is modelled.

## Short history

Solomon Kullback and Richard Leibler introduced the quantity in 1951 as the
*mean information for discrimination* in favour of one hypothesis against
another, `I(1:2)`, linking Shannon's information measure with Fisher's notion
of sufficient statistics (*On Information and Sufficiency*, Annals of
Mathematical Statistics 22(1), 79–86,
[DOI](https://doi.org/10.1214/aoms/1177729694)). Their paper reserved the word
*divergence* for the symmetric sum `I(1:2)+I(2:1)`; the directed quantity
implemented here is what is now called KL divergence or **relative entropy**,
the name used by Cover and Thomas, *Elements of Information Theory* (2nd ed.,
2006), section 2.3. Its link to Shannon (1948) is coding: it is cross-entropy
minus entropy. It is never negative by Gibbs' inequality, named after J. Willard
Gibbs, which Cover and Thomas prove as the information inequality (Theorem 2.6.3).

## Why it matters

KL divergence is the price of a wrong model. An ideal code built for `Q` spends
`log2(1/q_i)` bits on byte `i`; used on data with law `P` it averages the
cross-entropy `H(P,Q)`, which exceeds the best possible `H(P)` by exactly
`D(P||Q)` bits per symbol (Cover and Thomas, Theorem 5.4.3, ignoring the at most
one bit of integer-length rounding). The same quantity is the expected
log-likelihood ratio favouring `P` over `Q` when data come from `P`, the
exponent of hypothesis-testing error rates, and the term minimized by maximum
likelihood. It reveals mismatch that total variation compresses: a byte that
`Q` deems impossible but `P` observes makes the divergence infinite.

## Formula and units

```text
D(P||Q) = sum over bytes i with p_i > 0 of  p_i * log2(p_i / q_i)
        = H(P,Q) - H(P)
H(P,Q)  = -sum over i with p_i > 0 of p_i * log2(q_i)      (cross-entropy)
H(P)    = -sum over i with p_i > 0 of p_i * log2(p_i)      (Shannon entropy)
```

`i` ranges over the 256 byte labels; `p_i = a_i/n` and `q_i = b_i/m` are the
relative frequencies of byte `i`, from counts `a_i`, `b_i` and sample sizes `n`
(first argument) and `m` (second). Base-2 logarithms give **bits per symbol of
`P`**. Conventions follow Cover and Thomas: a term with `p_i = 0` contributes
zero whatever `q_i` is, and a term with `p_i > 0`, `q_i = 0` is `+inf`.

## Worked example

`P` from `AAAB` has `p = (3/4, 1/4)`; `Q` from `AB` has `q = (1/2, 1/2)`.

```text
D(P||Q) = 3/4*log2(3/2) + 1/4*log2(1/2) = 0.438722 - 0.25 = 0.188722 bits
        = H(P,Q) - H(P) = 1 - 0.811278
D(Q||P) = 1/2*log2(2/3) + 1/2*log2(2)   = 1 - log2(3)/2   = 0.207519 bits
```

Coding `AAAB`-like data with a one-bit-per-symbol code that is optimal for `AB`
wastes 0.189 bits per symbol; the reverse mistake costs 0.208 bits. `A` against
`AB` costs exactly 1 bit, while `AB` against `A` is infinite: `A`'s law never
produces `B`.

```rust
use celandine::divergence::{kl_divergence, EmptyDistribution};
let forward = kl_divergence(b"AAAB", b"AB")?;  // P = AAAB, Q = AB
let backward = kl_divergence(b"AB", b"AAAB")?; // P = AB,   Q = AAAB
assert!((forward - (0.75 * 3f64.log2() - 1.0)).abs() < 1e-12);
assert!((backward - (1.0 - 0.5 * 3f64.log2())).abs() < 1e-12);
assert_eq!(kl_divergence(b"AB", b"A")?, f64::INFINITY);
assert_eq!(kl_divergence(b"AAAB", b"AAAAAABB")?, 0.0);
assert_eq!(kl_divergence(b"", b"AB"), Err(EmptyDistribution));
# Ok::<(), EmptyDistribution>(())
```

## Domain, range and edge cases

Both samples must be nonempty; their lengths may differ. An empty input on
either side, including both, returns `EmptyDistribution`, and this check comes
first: `kl_divergence(b"AB", b"")` is an error, not infinity. The reusable form
applies the same rule to count tables, whose overflow is rejected on import.

The range is `[0, +inf]`. The result is `+inf` exactly when `P` observes a byte
that `Q` never does, even if every other byte matches; bytes only `Q` observes
add no term (they only lower `Q`'s other probabilities). It is positive zero
exactly when the laws are equal,
including proportional count tables with different sample sizes (`AAAB`
against `AAAAAABB`); every other pair gives a strictly positive value. Since
`p_i/q_i <= m`, finite values are at most `log2(m)`, below 64 bits on 64-bit
targets.

KL divergence is not a metric: it is asymmetric and does not satisfy the
triangle inequality. There are no parameters. It is the exact divergence of the
two empirical laws, not an estimate of the divergence between their sources.
Nothing is smoothed: a byte missing from a short `Q` sample yields `+inf` even
if the source could produce it. The plan's optional smoothed variant is not
provided; Jensen–Shannon divergence is always finite if that is needed.

## Computation, complexity and numerical behavior

The byte form counts both inputs (`O(len(p) + len(q))` time) and then calls the
reusable form, which takes `O(256)` time and constant auxiliary storage. No
path allocates heap memory.

Probabilities are never divided first. With exact `u128` products `A_i = a_i*m`
and `B_i = b_i*n`, `p_i/q_i = A_i/B_i` and `D = sum_i A_i*ln(A_i/B_i)/(n*m*ln 2)`.
Because `sum_i (B_i - A_i) = 0`, each observed byte instead contributes
`A_i*ln(A_i/B_i) - A_i + B_i`, which is never negative, and the bytes `P` does
not observe contribute their combined mass `n*m - sum B_i` exactly. For
`AAAB`/`AB`, `A = (6, 2)`, `B = (4, 4)`, `n*m = 8`: the terms 0.432791 and
0.613706 nats sum to 1.046497, and `1.046497/(8 ln 2) = 0.188722` bits.

Equal ratios give exact zero terms, so proportional tables return positive zero.
Near equality the shared kernel uses a power series in `d = A_i/B_i - 1` for
`|d| <= 1/4`, so tiny divergences are not lost to cancellation: with counts
`(2^62+1, 2^62-1)` against `(2^62, 2^62)`, both probabilities round to 0.5, yet
the result keeps `2^-124/(2 ln 2) = 3.39e-38` bits. Terms are combined with
compensated summation. Tests compare 1,263 independent 160-digit references
with `1e-12` absolute and, below `1e-6` bits, `1e-12` relative tolerance;
infinities and zeros must match exactly. Platform logarithms need not be
bit-identical across targets. See [numerical behavior](../numerical-behavior.md).

## Limits and related APIs

The result says how badly `Q`'s byte frequencies describe `P`'s, not why they
differ, and ignores byte order. It is dominated by bytes that are rare in `Q`
and can be infinite, so values from short or very differently sized samples
need care. Related APIs:
[total variation distance](total_variation.md), bounded by Pinsker's inequality
`TV <= sqrt(D*ln(2)/2)`; [Jensen–Shannon divergence](jensen_shannon.md), the
mean of `D(P||M)` and `D(Q||M)` for the mixture `M = (P+Q)/2`;
[Shannon entropy](../entropy/shannon.md); and
[mutual information](../information/mutual.md), the divergence of a joint law
from the product of its marginals. See [references and verification](../references/kl.md).
