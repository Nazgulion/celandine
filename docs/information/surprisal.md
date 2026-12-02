# Self-information and surprisal

Self-information measures how surprising one outcome is: the rarer the outcome,
the more bits it carries. `self_information(p)` takes a probability directly;
`surprisal(b, d)` takes a byte and an empirical byte distribution and uses the
byte's exact count. Shannon entropy is the average of these values.

## Short history

Hartley (1928) proposed measuring information logarithmically, as `n*log s` for
n selections from s equally likely symbols, so one selection carries `log s`,
the logarithm of the reciprocal of its probability 1/s
([DOI](https://doi.org/10.1002/j.1538-7305.1928.tb01236.x)). Shannon (1948)
extended this to unequal probabilities: entropy `H=-sum p_i*log p_i` is the
expected value of `log(1/p_i)`. His section 7 shows that `log(1/p)/N` of a long
typical sequence approaches H, and his section 9 code assigns about `log2(1/p)`
binary digits to a message of probability p
([paper](https://people.math.harvard.edu/~ctm/home/text/others/shannon/entropy/entropy.pdf)).
The name *surprisal* is usually credited to Myron Tribus, who used it in his
1961 textbook *Thermostatics and Thermodynamics* (D. Van Nostrand); some
historical accounts trace an earlier use to a 1951 report by Edward W. Samson.
The attribution does not affect the definition.

## Why it matters

It scores individual outcomes rather than a whole law: which bytes are rare
under the observed frequencies, and by how much. It is the per-outcome quantity
behind entropy, ideal code lengths and log-loss, so the same numbers explain an
entropy value term by term. The score is relative to the given probability law;
it does not say whether a byte is rare in any other sample or source.

## Formula and units

```text
I(p) = -log2(p) = log2(1/p)               self_information(p)
I(b) = -log2(c_b/n) = log2(n/c_b)         surprisal(b, d)
H    = sum over observed b of (c_b/n) * I(b)
```

p is a probability in `[0, 1]`; b is a byte value, c_b its exact count in the
distribution d and n the sample size (sum of all 256 counts). Base 2 gives
**bits** per outcome: probability 1/2 carries 1 bit and 1/4 carries 2 bits.
For independent events, `I(p*q) = I(p) + I(q)`: surprises add.

## Worked example

`AAAB` has counts A=3, B=1, n=4. A has probability 3/4 and surprisal
`log2(4/3) = 0.415037` bits; B has probability 1/4 and surprisal 2 bits; an
absent byte such as Z has probability 0 and surprisal `+inf`. The Shannon
entropy is the weighted mean `(3/4)*0.415037 + (1/4)*2 = 0.811278` bits/byte.

## Domain, range and edge cases

`self_information` accepts finite p with `0 <= p <= 1`; NaN, infinities,
negative values and values above one return `InvalidProbability`. Nothing is
clamped or renormalized. `-0.0` is accepted as zero. Results lie in `[0, +inf]`:
`p = 1` returns positive zero and `p = 0` returns `+inf`, the mathematical limit
for an impossible outcome. Subnormal p gives large finite values; the smallest,
`5e-324 = 2^-1074`, gives exactly 1074 bits.

`surprisal` returns `EmptyDistribution` for a distribution with no observations.
An unobserved byte returns `+inf`; a byte observed every time returns positive
zero. Every other byte has a finite positive value of at most 64 bits on 64-bit
targets, because counts and totals are `usize`.

These are exact empirical quantities for the given law, not estimates. There
are no parameters, smoothing or pseudo-counts: an unseen byte is infinitely
surprising under the observed frequencies even if it is merely rare in the
source. Mean, total and maximum surprisal over a sequence are not provided.

## Computation and numerical behavior

Both functions take `O(1)` time with no heap allocation. `self_information`
evaluates `-log2(p)`; exact powers of two give exact integers. `surprisal`
works from integer counts, not from the rounded probability. For a majority
byte (`c_b > n/2`) it evaluates `-log1p(-(n-c_b)/n)/ln 2`, forming the
complement `n-c_b` exactly in integers. For counts `[2^60-1, 1]`, `c/n` rounds
to 1.0 and `self_information` of that probability is zero, while `surprisal`
retains the true value of about `1.25e-18` bits. Minority bytes use
`log2(c_b/n)` directly, so dyadic probabilities are exact (1/4 gives 2 bits).

Results agree with `self_information(d.probability(b))` to about one rounding
error wherever `c_b/n` is not rounded to one. Tests compare against 100-digit
references with 1e-12 absolute tolerance and 1e-12 relative tolerance for values
below 1e-6 bits. Platform logarithms need not be bit-identical across targets.
