# celandine

<p align="center">
  <img src="pictures/celandine_001.png" alt="Yellow celandine flower with green leaves" width="240">
</p>

Entropy, information, complexity, and distance for finite sequences.

The library implements **empirical Shannon, Hartley, Rényi, collision, min-entropy,
and Tsallis entropy over bytes**, plus **fixed byte blocks, sliding byte windows, overlapping byte n-grams, counts, and
empirical joint byte laws, joint entropy, aligned-pair conditional entropy, self-information and empirical surprisal, mutual information, pointwise mutual information of byte pairs, block probabilities, block entropy, block-entropy profiles and conditional entropy by order**, and **total variation distance between byte
distributions**, plus **Jensen–Shannon divergence and distance**, **Kullback–Leibler divergence** and **Hellinger distance**, and **subword complexity and raw/normalized LZ76 complexity**, plus **normalized Jensen–Shannon statistical complexity**, and **optional compression measurements and ordered normalized compression distance**.
It is one Rust library crate, with no runtime dependencies by default and
no unsafe library code. Feature `compression-deflate` adds a pinned pure-Rust
zlib encoder; the compressor interface itself stays dependency-free. Single-byte entropy, implemented distribution comparisons, and n-gram
extraction allocate no heap memory; n-gram count tables allocate storage for observed blocks.
The broader project plan describes future work, not currently available APIs.

Open the [interactive HTML coverage matrix](https://nazgulion.github.io/celandine/project-matrix.html)
(served by GitHub Pages from [`docs/project-matrix.html`](docs/project-matrix.html))
for a searchable snapshot of implemented capabilities, validation evidence,
remaining gaps and proposed next increments. GitHub's file view shows only the
HTML source; download the file to explore it offline. Evidence links point to
the reviewed repository revision.

## What is implemented and why

| Component | What it does | Why it matters |
| --- | --- | --- |
| [Byte histogram](docs/distribution.md#byte-histogram-what-it-is-and-why-it-matters) | Counts occurrences of each byte exactly. | Gives metrics a reusable foundation with fixed storage. |
| [Empirical distribution](docs/distribution.md#empirical-distribution-what-it-is-and-why-it-matters) | Divides counts by sample size to obtain observed probabilities. | Makes frequency balance comparable and lets metrics share one histogram. |
| [Overlapping n-grams](docs/ngrams.md) | Extracts every complete block of a chosen byte length, counts repeated blocks, and derives their probabilities. | Reveals local patterns that single-byte frequencies discard. |
| [Fixed blocks](docs/transforms/blocks.md) | Partitions bytes into complete adjacent slices and exposes the incomplete tail. | Enables disjoint local measurements with explicit tail handling. |
| [Sliding windows](docs/transforms/windows.md) | Borrows complete byte slices at a positive width and stride. | Composes existing metrics into local measurements without copying data. |
| [Conditional entropy by order](docs/entropy/conditional_order.md) | Measures next-byte uncertainty given the preceding k bytes, using matched observations. | Reveals local predictability beyond frequency balance. |
| [Aligned-pair conditional entropy](docs/entropy/conditional.md) | Measures uncertainty in the first byte sequence given aligned observations from the second. | Reveals empirical predictability with explicit direction and group weighting. |
| [Self-information and surprisal](docs/information/surprisal.md) | Scores one outcome as -log2 of its probability, from a probability or a byte's exact empirical count. | Shows which bytes are rare and by how much; Shannon entropy is its frequency-weighted mean. |
| [Mutual information](docs/information/mutual.md) | Measures shared information in aligned byte observations, in bits per pair. | Detects empirical dependence using stable joint/marginal counts. |
| [Pointwise mutual information](docs/information/pointwise.md) | Scores one aligned byte pair as log2 of its joint probability over the product of its marginals, in bits. | Shows which pairs carry dependence and in which direction; mutual information is its probability-weighted mean. |
| [Joint distributions and entropy](docs/entropy/joint.md) | Counts position-aligned byte pairs, exposes both marginals and measures their joint uncertainty. | Distinguishes pairings hidden by separate histograms; rejects unequal lengths. |
| [Block-entropy profiles](docs/entropy/block_profile.md) | Lazily yields block entropy across positive lengths up to a caller-selected maximum, capped at input length. | Compares observed patterns at different scales while allowing bounded work. |
| [Block entropy](docs/entropy/block.md) | Computes Shannon entropy of overlapping n-byte block frequencies, in bits per block. | Distinguishes local arrangements with the same byte histogram. |
| [Shannon entropy](docs/entropy/shannon.md) | Averages symbol surprise, weighted by frequency, in bits or explicitly selected units. | Distinguishes balanced from uneven frequencies on the same support. |
| [Hartley entropy](docs/entropy/hartley.md) | Takes the logarithm of the observed support size. | Measures the number of possibilities and bounds Shannon entropy from above. |
| [Rényi entropy](docs/entropy/renyi.md) | Varies the emphasis on rare versus frequent symbols using an order parameter. | Shows how diversity changes across orders, unifying Hartley and Shannon. |
| [Collision entropy](docs/entropy/collision.md) | Takes the negative logarithm of the probability that two independent draws match. | Measures concentration and gives Rényi order two a dedicated API. |
| [Min-entropy](docs/entropy/min_entropy.md) | Takes the negative logarithm of the largest probability. | Isolates symbol dominance and gives the infinite-order limit a dedicated API. |
| [Tsallis entropy](docs/entropy/tsallis.md) | Measures diversity through probability powers with a fixed Shannon-bit scale. | Provides an order-dependent measure with a different composition rule and the Shannon limit at one. |
| [Total variation distance](docs/divergence/total_variation.md) | Compares byte relative frequencies across two nonempty samples. | Measures composition differences independently of sample length and ordering. |
| [Jensen–Shannon divergence](docs/divergence/jensen_shannon.md) | Compares two laws to their equal mixture, in bits. | Quantifies the mixture’s extra ideal coding cost, with finite results for disjoint supports. |
| [Kullback–Leibler divergence](docs/divergence/kl.md) | Measures D(P\|\|Q), the extra bits per symbol of describing reference law P with comparison law Q. | Prices a wrong model; asymmetric and infinite when Q misses a byte P observes. |
| [Hellinger distance](docs/divergence/hellinger.md) | Compares square-root byte probabilities; dimensionless, from 0 (same law) to 1 (no shared byte). | Supplies a symmetric metric that stays finite on disjoint supports and bounds total variation from both sides. |
| [Jensen–Shannon distance](docs/divergence/jensen_shannon_distance.md) | Takes the square root of Jensen–Shannon divergence. | Supplies a metric on probability laws, including the triangle inequality. |
| [Subword complexity](docs/complexity/subword.md) | Counts distinct contiguous blocks at a chosen byte length, with a lazy profile across lengths. | Reveals order-dependent pattern diversity without a probability model. |
| [Normalized Jensen–Shannon statistical complexity](docs/complexity/jensen_shannon.md) | Multiplies normalized byte entropy by normalized departure from uniformity on an explicit alphabet. | Distinguishes intermediate frequency laws from point masses and full-alphabet uniformity. |
| [LZ76 complexity](docs/complexity/lz76.md) | Counts exhaustive production phrases with overlapping copies. | Describes sequential novelty beyond byte frequencies. |
| [Explicit LZ76 scales](docs/complexity/lz76_normalized.md) | Computes phrase density c/N and asymptotic c·log_K(N)/N with a declared alphabet. | Makes normalization reproducible and supports parsing once for several scales. |
| [Compression measurements](docs/compression.md) | Counts complete encoded bytes and divides by input length; optional fixed zlib backend. | Measures encoder-specific compressibility, including overhead and sequential repetition. |
| [Normalized compression distance](docs/compression/ncd.md) | Compares separate and concatenated encoded sizes. | Reveals compressor-detected shared structure with inspectable components and explicit order effects. |
| [Validation workflow](CONTRIBUTING.md) | Checks known answers, properties, independent references, and allocations. | Detects mathematical mistakes and regressions. |
| [Dedicated fuzzing](docs/fuzzing.md) | Mutates byte inputs, counts, parameters, and block lengths with independent checks. | Finds unusual combinations and retains failures for regression testing. |
| [Continuous integration](.github/workflows/ci.yml) | Runs validation on pushes and pull requests. | Makes regressions visible automatically as the project grows. |
| [Benchmarks](docs/benchmarks.md) | Measure latency and throughput on fixed workloads. | Establish evidence for performance changes. |

Start with [counts and probabilities](docs/distribution.md), then read the
Shannon, Hartley, Rényi, collision, min-entropy, and Tsallis pages. Each metric page
includes a short history, explains the formula's symbols, and works through a small example
before the references.

## Optional compression

Enable `compression-deflate` in your dependency's `features` list, then:

```rust
use celandine::compression::{Zlib, compressed_length, compression_ratio};
assert_eq!(compressed_length(b"A", &Zlib).unwrap(), 9); // complete zlib bytes
assert_eq!(compression_ratio(b"A", &Zlib).unwrap(), 9.0); // 9 bytes / 1 byte
assert_eq!(compressed_length(b"", &Zlib).unwrap(), 8);
assert!(compression_ratio(b"", &Zlib).is_err()); // undefined denominator
```

`Zlib` fixes miniz_oxide 0.9.1, level 6, a fresh 32 KiB window, and no dictionary.
It counts output without retaining it. Headers and checksums are included;
short inputs may expand. This is a compressor-dependent complexity proxy.
Run `cargo run --locked --features compression-deflate --example compression`.
See the [definition and history](docs/compression.md),
[measured baseline](docs/benchmarks/compression.md), and
[fuzz evidence](docs/fuzzing/compression.md).

## Normalized compression distance

The dependency-free interface accepts any `Compressor`; enable `compression-deflate`
for this zlib example:

```rust
use celandine::compression::{Zlib, compression_distance_components, normalized_compression_distance};
let parts = compression_distance_components(b"", b"A", &Zlib).unwrap();
assert_eq!((parts.x, parts.y, parts.xy), (8, 9, 9));
assert_eq!(parts.normalized_distance().unwrap(), 1.0 / 9.0);
assert_eq!(normalized_compression_distance(b"", b"", &Zlib).unwrap(), 0.0);
```

NCD = `[C(xy) - min(C(x), C(y))] / max(C(x), C(y))`, a dimensionless proxy.
The order is left then right, with no separator. Results are not clamped or forced
symmetric; two zero compressed sizes cause an error. A temporary concatenation
buffer costs O(|x|+|y|) space when both inputs are nonempty. See the
[definition, history, examples, and limits](docs/compression/ncd.md).
Run `cargo run --locked --features compression-deflate --example ncd`.

## Public API

```rust
use celandine::distribution::{ByteHistogram, Distribution};
use celandine::entropy::{
    collision_entropy, collision_entropy_distribution,
    hartley_entropy, hartley_entropy_distribution, min_entropy,
    min_entropy_distribution, renyi_entropy,
    renyi_entropy_distribution, shannon, shannon_distribution,
    tsallis_entropy, tsallis_entropy_distribution,
};

assert_eq!(shannon(b"ABCD"), 2.0); // bits per symbol
assert_eq!(shannon(b"AAAA"), 0.0);
assert_eq!(shannon(b""), 0.0);     // explicit empty-input convention
assert_eq!(hartley_entropy(b"AAAB"), 1.0); // two observed symbols

let histogram = ByteHistogram::from_bytes(b"ABAB");
assert_eq!(histogram.count(b'A'), 2);
let distribution = Distribution::from_counts(histogram);
assert_eq!(distribution.sample_size(), 4);
assert_eq!(distribution.support_size(), 2);
assert_eq!(distribution.probability(b'A'), 0.5);
assert_eq!(shannon_distribution(&distribution), 1.0);
assert_eq!(hartley_entropy_distribution(&distribution), 1.0);
assert_eq!(renyi_entropy_distribution(&distribution, 2.0), Ok(1.0));
assert!((renyi_entropy(b"AAAB", 2.0).unwrap() - 0.6780719051126377).abs() < 1e-12);
assert!(renyi_entropy(b"AB", -1.0).is_err());
assert_eq!(collision_entropy_distribution(&distribution), 1.0);
assert!((collision_entropy(b"AAAB") - 0.6780719051126377).abs() < 1e-12);
assert_eq!(min_entropy_distribution(&distribution), 1.0);
assert!((min_entropy(b"AAAB") - 0.4150374992788438).abs() < 1e-12);
assert_eq!(tsallis_entropy_distribution(&distribution, 1.0), Ok(1.0));
assert!((tsallis_entropy(b"AAAB", 2.0).unwrap() - 0.375 / std::f64::consts::LN_2).abs() < 1e-12);
```

Use `Distribution::from_bytes(data)` when a separate histogram step is not
needed. `ByteHistogram::try_from_counts([usize; 256])` accepts existing counts
and rejects total overflow. Probability iteration returns all 256 entries in
byte order. Arbitrary floating-point probability vectors are not yet supported.

Shannon uses `f64` and defaults to base-2 logarithms. Empty input is an explicit
empty empirical state with entropy zero by convention. The result measures symbol
frequencies and ignores order. It is exact for the empirical law in mathematical
terms, with floating-point rounding; inference about an unknown source remains
an estimation problem.

The explicit-base APIs select units without recounting an existing distribution:

```rust
use celandine::distribution::Distribution;
use celandine::entropy::{shannon_with_base, shannon_distribution_with_base};

assert_eq!(shannon_with_base(b"ABCD", 2.0), Ok(2.0)); // bits per symbol
let d = Distribution::from_bytes(b"ABCD");
let nats = shannon_distribution_with_base(&d, std::f64::consts::E).unwrap();
assert!((nats - 1.3862943611198906).abs() < 1e-12);
assert!(shannon_with_base(b"", 1.0).is_err());
```

They compute `H_b = H_2 / log2(b)`, where `H_2` is entropy in bits and `b` is
finite and greater than one. Base `e` gives nats and base 10 gives decimal
information units, all per symbol. Invalid bases return `InvalidLogBase`, even
for empty input; valid empty/constant inputs return positive zero. These paths
allocate no heap memory. Values near base one can be large and amplify absolute
rounding error. See [the formula, history, worked example, and numerical
limits](docs/entropy/shannon_base.md).

Hartley uses the same units and empty-input convention as default Shannon, but
measures only the number of distinct observed bytes: `log2(support_size)`. Changing frequencies
while keeping support fixed leaves Hartley unchanged. It upper-bounds empirical
Shannon entropy and does not infer the full support of an unknown source.

Rényi uses an order parameter: order 0 is Hartley, order 1 is Shannon, and
positive infinity measures the surprise of the most frequent symbol. Entropy is
nonincreasing in order. Both APIs return `Result<f64, InvalidRenyiOrder>`:
negative or NaN orders are rejected even for empty input. Near-one and very
large orders use stable evaluation formulas without heap allocations.

Collision entropy is Rényi order two with a direct `f64` API:
`H2 = -log2(sum(p_i^2))`. The sum is the probability that two independent draws
with replacement give the same symbol. `AAAB` has matching probability `10/16`
and entropy `0.678072` bits per symbol. It measures frequency concentration and
ignores position; it does not count adjacent matches or assume the observed
sequence was generated independently.

Min-entropy is the infinite-order Rényi limit with a direct `f64` API:
`H_inf = -log2(p_max)`. It measures the surprise of the most likely symbol.
For `AAAB`, the largest probability is `3/4` and min-entropy is `0.415037` bits
per symbol. Keeping that maximum probability fixed leaves min-entropy unchanged,
even if the remaining frequencies change. It does not infer a source's behavior.

Tsallis uses finite `q>=0` and fixed **Shannon-bit scaling**:
`S_q = (1-sum(p_i^q))/(q-1)/ln(2)`. At `q=1` it returns Shannon; near one it
keeps the supplied order using stable evaluation. `AAAB` gives `0.541011` at
order two. Tsallis can exceed 8 in this scale and is not generally an average
code length. Both APIs return `Result<f64, InvalidTsallisOrder>`; negative and
nonfinite orders are rejected even for empty input.

### Comparing distributions

```rust
use celandine::distribution::Distribution;
use celandine::divergence::{total_variation_distance, total_variation_distance_distribution};

assert_eq!(total_variation_distance(b"AAAB", b"AB"), Ok(0.25));
let p = Distribution::from_bytes(b"AABB");
let q = Distribution::from_bytes(b"ABAB");
assert_eq!(total_variation_distance_distribution(&p, &q), Ok(0.0));
assert!(total_variation_distance(b"", b"AB").is_err());
```

Total variation is `TV(P,Q) = sum_i |p_i-q_i| / 2`, where `p_i` and `q_i` are
relative frequencies of byte `i`. It is dimensionless in `[0,1]`: zero for equal
laws, one for disjoint supports. `AAAB` versus `AB` gives `(1/4+1/4)/2 = 0.25`.
Sample lengths may differ. Either empty sample returns `EmptyDistribution`,
including two empty samples, because no empirical probability law exists.
Exact count arithmetic preserves small differences before the final `f64`
conversion. See the [definition, history, and limits](docs/divergence/total_variation.md).

Jensen–Shannon uses the equal mixture `M=(P+Q)/2`, with
`J(P,Q)=H(M)-(H(P)+H(Q))/2` in bits. Each law has weight one half even when sample
lengths differ. `A` versus `AB` gives `J=0.811278-0.5=0.311278`; the separately
named distance is `sqrt(J)=0.557923`. Both have mathematical range `[0,1]`, and
both reject either empty input. The distance uses square-root-bit units.

```rust
use celandine::divergence::{jensen_shannon_divergence, jensen_shannon_distance};
assert_eq!(jensen_shannon_divergence(b"A", b"B"), Ok(1.0));
assert_eq!(jensen_shannon_distance(b"AABB", b"ABAB"), Ok(0.0));
```

The corresponding `_distribution` APIs reuse count tables. See the
[divergence](docs/divergence/jensen_shannon.md) and
[distance](docs/divergence/jensen_shannon_distance.md) guides for references,
worked examples, and the stable evaluation used for nearly identical laws.

### Kullback–Leibler divergence

```rust
use celandine::divergence::kl_divergence;
// The FIRST argument is the reference law P, the SECOND the comparison law Q.
assert_eq!(kl_divergence(b"A", b"AB"), Ok(1.0));
assert_eq!(kl_divergence(b"AB", b"A"), Ok(f64::INFINITY));
assert_eq!(kl_divergence(b"AAAB", b"AAAAAABB"), Ok(0.0));
assert!(kl_divergence(b"AB", b"").is_err());
```

`D(P||Q) = sum p_i*log2(p_i/q_i)` bits over bytes with `p_i > 0`, equal to the
cross-entropy `H(P,Q)` minus `H(P)`: the extra bits per symbol paid for coding
data from P with a code optimal for Q. `AAAB` against `AB` gives
`(3/4)log2(3) - 1 = 0.188722` bits, but `AB` against `AAAB` gives `0.207519`:
the order matters. A byte P observes and Q never does makes the result `+inf`;
bytes only Q observes add no term. Equal or proportional laws give positive
zero, either empty side returns `EmptyDistribution` before any infinity, and
nothing is smoothed. `kl_divergence_distribution` reuses count tables in O(256)
time without allocation; exact count products keep tiny values such as
`3.4e-38` bits. See [definition and history](docs/divergence/kl.md),
[verification](docs/references/kl.md) and [measurements](docs/benchmarks/kl.md).

### Hellinger distance

```rust
use celandine::divergence::hellinger_distance;
let h = hellinger_distance(b"AAAB", b"AB").unwrap();
assert!((h - 0.184592).abs() < 1e-6);
assert_eq!(hellinger_distance(b"AB", b"AAAB"), Ok(h)); // symmetric
assert_eq!(hellinger_distance(b"AAAB", b"AAAAAABB"), Ok(0.0));
assert_eq!(hellinger_distance(b"AAA", b"BB"), Ok(1.0));
assert!(hellinger_distance(b"AB", b"").is_err());
```

`H(P,Q) = (1/sqrt 2)*sqrt(sum (sqrt p_i - sqrt q_i)^2)`, dimensionless in
`[0, 1]`; equivalently `H^2 = 1 - BC` with the Bhattacharyya coefficient
`BC = sum sqrt(p_i*q_i)`. `AAAB` against `AB` gives `sqrt(1 - cos 15°) =
0.184592` in either order. Equal or proportional laws give positive zero,
disjoint supports exactly one, and either empty side `EmptyDistribution`. Some
authors omit the `1/sqrt 2` (range `[0, sqrt 2]`) or report `H^2`. Total
variation satisfies `H^2 <= TV <= sqrt(2)*H*sqrt(1 - H^2/2)`.
`hellinger_distance_distribution` reuses count tables in O(256) time without
allocation; exact count differences keep tiny values such as `7.7e-20`, and
far-apart laws switch to the well-conditioned `sqrt(1 - BC)`, so results always
lie in `[0, 1]` without clamping. See
[definition and history](docs/divergence/hellinger.md),
[verification](docs/references/hellinger.md) and
[measurements](docs/benchmarks/hellinger.md).

### N-gram foundation

```rust
use celandine::transforms::ngrams;
use celandine::distribution::{ngram_counts, NgramDistribution};

let blocks: Vec<_> = ngrams(b"ABABA", 2).unwrap().collect();
assert_eq!(blocks, vec![b"AB", b"BA", b"AB", b"BA"]);
let counts = ngram_counts(b"ABABA", 2).unwrap();
assert_eq!(counts.total(), 4);
assert_eq!(counts.count(b"AB"), 2);
let d = NgramDistribution::from_counts(counts);
assert_eq!(d.probability(b"AB"), 0.5); // 2 of 4 block occurrences
```

`distribution::ngram_probabilities(data, n)` constructs a distribution directly.
For input length `L` and block length `n`, the number of occurrences is `m = L-n+1`
when `1 <= n <= L`, otherwise zero for valid `n`. A block's dimensionless
probability is its count divided by `m`. Length zero returns `InvalidNgramLength`;
empty results have no empirical law and probability queries return zero by convention.
Blocks overlap, borrow their source bytes, and use no padding or text decoding.
Count and probability tables iterate over observed blocks in lexicographic byte
order. These distributions describe observed local patterns and feed
`entropy::block_entropy_distribution`. See the [definition, rationale,
worked example, and limits](docs/ngrams.md).

### Conditional entropy by order

```rust
use celandine::entropy::{conditional_entropy_order, conditional_entropy_order_distribution};
use celandine::distribution::ngram_probabilities;
assert_eq!(conditional_entropy_order(b"ABABAB", 0), 1.0);
assert_eq!(conditional_entropy_order(b"ABABAB", 1), 0.0);
assert_eq!(conditional_entropy_order(b"AAB", 1), 1.0);
let pairs = ngram_probabilities(b"AABA", 2).unwrap();
assert!((conditional_entropy_order_distribution(&pairs) - 2.0/3.0).abs() < 1e-12);
```

`H = -sum [N(c,a)/m]*log2[N(c,a)/N(c)]` measures bits per predicted byte:
`N(c,a)` counts context `c` followed by byte `a`, `N(c)` counts that context
with a following byte, and `m` is the total number of such observations.
ABABAB has balanced byte frequencies, but each byte determines the next one.
Order zero equals Shannon entropy; empty or insufficient observations return
zero by convention. For reuse, pass `(order+1)`-grams. The first `order` bytes
provide context and are excluded as targets. See [definition and history](docs/entropy/conditional_order.md),
[verification](docs/references/conditional_order.md), and [performance](docs/benchmarks/conditional_order.md).

### Conditional entropy of aligned pairs

```rust
use celandine::entropy::conditional_entropy;
assert_eq!(conditional_entropy(b"ABCD", b"XXYY").unwrap(), 1.0);
assert_eq!(conditional_entropy(b"XXYY", b"ABCD").unwrap(), 0.0);
```

`conditional_entropy(x,y)` measures H(X|Y), in bits per first-coordinate byte.
For `ABCD`/`XXYY`, either conditioning value leaves two equally likely targets,
giving one bit. Reversing the inputs gives zero. The formula is
`-sum (c(a,b)/N)*log2(c(a,b)/c_y(b))`, where c counts aligned pairs, N counts
observations and c_y is the second marginal. It weights groups by frequency.
Equal lengths are required; empty/empty returns zero by convention.
`conditional_entropy_distribution` reuses a joint law without new allocation.
This differs from sequence-order conditioning and does not establish causation
or a source entropy rate. See [definition, history and limits](docs/entropy/conditional.md).

### Self-information and surprisal

```rust
use celandine::distribution::Distribution;
use celandine::information::{self_information, surprisal};
assert_eq!(self_information(0.25), Ok(2.0));
let d = Distribution::from_bytes(b"AAAB");
assert_eq!(surprisal(b'B', &d), Ok(2.0));
assert_eq!(surprisal(b'Z', &d), Ok(f64::INFINITY));
```

Self-information is `I(p) = -log2(p)` bits: probability 1/4 carries 2 bits.
`surprisal(b, d)` is `-log2(c_b/n)` from byte b's exact count c_b and sample
size n; in `AAAB`, B carries 2 bits, A `log2(4/3) = 0.415037` bits and an
unobserved byte `+inf`. Their frequency-weighted mean, 0.811278 bits, is the
Shannon entropy. Probabilities outside `[0, 1]` (or NaN) are rejected, never
clamped; empty distributions return `EmptyDistribution`. Certain outcomes give
positive zero. Majority counts use an exact integer complement, so tiny values
survive where `c_b/n` rounds to one. Both take O(1) time without allocation.
No smoothing or sequence aggregates are applied. See [definition and history](docs/information/surprisal.md),
[verification](docs/references/surprisal.md) and [measurements](docs/benchmarks/surprisal.md).

### Mutual information

```rust
use celandine::information::mutual_information;
assert_eq!(mutual_information(b"AABB", b"XYXY").unwrap(), 0.0);
assert!((mutual_information(b"AABB", b"XXYY").unwrap() - 1.0).abs() < 1e-12);
```

Mutual information is `sum p(a,b)*log2(p(a,b)/(p_x(a)*p_y(b)))`, in bits
per aligned pair. The first example has independent empirical coordinates;
the second shares one bit despite having the same separate histograms.
`mutual_information_distribution` reuses a `JointDistribution` without new heap
allocation. Unequal lengths are rejected; empty/empty gives zero by convention.
The calculation retains tiny departures from independence without subtracting
nearly equal entropies. It does not establish causation or source independence.
See [definition and history](docs/information/mutual.md),
[verification](docs/references/mutual.md) and [measurements](docs/benchmarks/mutual.md).

### Pointwise mutual information

```rust
use celandine::information::pointwise_mutual_information as pmi;
assert_eq!(pmi(b"AABB", b"XXYY", (b'A', b'X')), Ok(1.0));
assert_eq!(pmi(b"AABB", b"XYXY", (b'A', b'X')), Ok(0.0));
assert_eq!(pmi(b"AABB", b"XXYY", (b'A', b'Y')), Ok(f64::NEG_INFINITY));
let bits = pmi(b"AAAB", b"XXYX", (b'A', b'X')).unwrap();
assert!((bits - (8.0f64 / 9.0).log2()).abs() < 1e-12); // -0.169925
assert!(pmi(b"AABB", b"XXYY", (b'Z', b'X')).is_err()); // Z absent from x
```

`PMI(a,b) = log2(p(a,b)/(p_x(a)*p_y(b))) = log2(c(a,b)*N/(c_x(a)*c_y(b)))` in
bits, with `a` looked up in the first input and `b` in the second. Positive
values mean the pair co-occurs more often than independence predicts, negative
less often, zero (positive zero) exactly as often; both bytes observed but
never together give `-inf`. Errors come in order: `LengthMismatch`,
`EmptyDistribution`, then `UnobservedSymbol` when a queried byte is absent from
its coordinate (`0/0`). Values never exceed `min(-log2 p_x(a), -log2 p_y(b))`,
and `PMI_xy(a,b) = PMI_yx(b,a)`. `pointwise_mutual_information_distribution`
queries a reused `JointDistribution` in `O(s+256)` time without heap allocation;
exact `u128` count products keep tiny values such as `1.3e-12` bits. Normalized
and positive PMI are not provided. See
[definition and history](docs/information/pointwise.md),
[verification](docs/references/pointwise.md) and
[measurements](docs/benchmarks/pointwise.md).

### Joint distributions and entropy

```rust
use celandine::{distribution::joint_probabilities, entropy::joint_entropy};
let d = joint_probabilities(b"AABB", b"XYXY").unwrap();
assert_eq!(d.probability(b'A', b'X'), 0.25);
assert_eq!(d.marginal_x().probability(b'A'), 0.5);
assert_eq!(joint_entropy(b"AABB", b"XYXY").unwrap(), 2.0);
assert_eq!(joint_entropy(b"AABB", b"XXYY").unwrap(), 1.0);
```

Pair observations by position; unequal lengths return `LengthMismatch` without
truncation. Joint entropy is Shannon entropy of pair frequencies, in bits per
pair. Both empty inputs return zero by convention. The owned sparse table can
be reused through `joint_entropy_distribution`, while integer-derived marginals
feed existing byte metrics. The example has identical marginals but different
joint uncertainty. See [counts and probabilities](docs/joint-distributions.md),
[definition and history](docs/entropy/joint.md), [verification](docs/references/joint.md)
and [measurements](docs/benchmarks/joint.md).

### Block-entropy profiles

```rust
use celandine::entropy::block_entropy_profile;
let h: Vec<_> = block_entropy_profile(b"AABB", 4).collect();
assert_eq!(h[0], 1.0);
assert!((h[1] - 3.0_f64.log2()).abs() < 1e-12);
assert_eq!(&h[2..], &[1.0, 0.0]);
assert_eq!(block_entropy_profile(b"AABB", usize::MAX).len(), 4);
```

The profile yields `H_1, ..., H_min(max_order,L)` for input length `L`, where
`H_n` is overlapping-block Shannon entropy in bits per n-byte block. Zero limits
and empty inputs yield no entries. Construction and counting entries allocate
nothing; each consumed value has the scalar metric's cost. Reverse traversal,
cloning and skips are supported, with discarded orders left unevaluated.
Full profiles can be expensive; use a small maximum on large inputs.
See [definition, example and limits](docs/entropy/block_profile.md),
[verification](docs/references/block_profile.md), and [measurements](docs/benchmarks/block_profile.md).

### Block entropy

```rust
use celandine::entropy::{block_entropy, block_entropy_distribution};
use celandine::distribution::ngram_probabilities;
assert_eq!(block_entropy(b"ABABA", 2).unwrap(), 1.0); // AB=2, BA=2
assert_eq!(block_entropy(b"AABBA", 2).unwrap(), 2.0); // four distinct pairs
let d = ngram_probabilities(b"ABABA", 2).unwrap();
assert_eq!(block_entropy_distribution(&d), 1.0);
```

`H_n = -sum_g p_g*log2(p_g)` uses the fraction `p_g` of overlapping blocks equal
to `g`. Units are bits per n-byte block, without division by `n`. Zero length
is an error; no observations returns zero by convention. It measures the empirical
law, with no source entropy-rate claim. See [definition and history](docs/entropy/block.md),
[independent references](docs/references/block_entropy.md), and
[measurements](docs/benchmarks/block_entropy.md).

### Fixed blocks

```rust
use celandine::transforms::blocks;
let iter = blocks(b"ABCDEFGH", 3).unwrap();
assert_eq!(iter.remainder(), b"GH");
assert_eq!(iter.collect::<Vec<_>>(), vec![b"ABC", b"DEF"]);
```

For L input bytes and positive size b, there are `floor(L/b)` complete blocks
and `L mod b` tail bytes. Blocks are adjacent and borrow without allocation.
The original tail remains accessible through `.remainder()` even after consuming
or skipping blocks. Zero size returns `InvalidBlockSize`; oversized blocks leave
all input as remainder. Reverse iteration preserves the left-aligned partition.
Use `.map(shannon)` to measure each block's byte frequencies; this is distinct
from entropy over block-valued symbols. See the [definition and example](docs/transforms/blocks.md)
and run `cargo run --locked --example blocks`.

### Sliding windows

```rust
use celandine::transforms::windows;
let blocks: Vec<_> = windows(b"ABCDEFGH", 3, 2).unwrap().collect();
assert_eq!(blocks, vec![b"ABC", b"CDE", b"EFG"]);
```

For L input bytes, positive width w and step h select starts 0, h, 2h, with
`1 + floor((L-w)/h)` complete windows when w <= L, otherwise none. Parameters
count bytes. An incomplete tail is omitted; step may create overlaps or gaps.
Zero width or step returns `InvalidWindowParameters`, even for empty input.
The iterator borrows without allocation and supports exact length, reverse
traversal on the same grid, and constant-time skips. Compose with `.map(shannon)`
for local entropy; overlapping measurements share data. See the
[operation and worked examples](docs/transforms/windows.md) and run
`cargo run --locked --example windows`.

### Subword complexity

```rust
use celandine::complexity::{subword_complexity, subword_complexity_profile};
assert_eq!(subword_complexity(b"ABABA", 2), 2); // distinct AB and BA
assert_eq!(subword_complexity(b"AABB", 2), 3); // AA, AB, BB
assert_eq!(subword_complexity_profile(b"ABABA").collect::<Vec<_>>(), [1,2,2,2,2,1]);
```

`p_x(n)` counts distinct contiguous `n`-byte blocks in sample `x`, in units of
blocks. Occurrences overlap; repeats count once. The empty word gives `p(0)=1`,
including for empty input, while lengths exceeding the sample give zero.
This differs deliberately from the positive-length requirement for raw n-grams.
The lazy profile covers `0..=len`; `.take(9)` computes only lengths zero through
eight. Full profiles are for short samples: each interior length builds a new
count table, and long complete profiles can be expensive. Zero, one, full-length,
and oversized scalar cases allocate no heap. See the [definition, worked example,
history, and limits](docs/complexity/subword.md).

### Normalized Jensen–Shannon statistical complexity

```rust
use celandine::complexity::normalized_jensen_shannon_complexity as complexity;
assert_eq!(complexity(b"AAAA", 2), Ok(0.0));
assert_eq!(complexity(b"AABB", 2), Ok(0.0));
assert!((complexity(b"AAAB", 2).unwrap() - 0.127173305349489).abs() < 1e-14);
```

`C = (H(P)/log2(K)) * (J(P,U_K)/Jmax(K))` is dimensionless: H is byte entropy,
U_K is uniform over the declared K states, and Jmax is the point-mass divergence
against U_K. Choose K explicitly from 2 through 256, including unobserved states.
The alphabet contains all observed bytes; their numeric labels need not be below K.
Empty input, invalid K, or observed support larger than K is an error. K=256
uses the full byte alphabet. `AABB` has positive complexity for K=4 despite
being uniform for K=2. This frequency-based quantity ignores ordering and is
not a randomness or temporal-structure detector. The `_distribution` API reuses
counts without allocation. See the [definition, history, examples and limits](docs/complexity/jensen_shannon.md).

### LZ76 complexity

```rust
use celandine::complexity::lz76_complexity;
assert_eq!(lz76_complexity(b"AAAA"), 2);   // A | AAA, overlapping reproduction
assert_eq!(lz76_complexity(b"ABABAB"), 3); // A | B | ABAB
assert_eq!(lz76_complexity(b""), 0);
```

`c_76(x)` is the integer number of phrases in the exhaustive 1976 parsing of
sample `x`. Each phrase copies the longest match starting earlier and adds one
new byte if the input has not ended. Copies can overlap; a reproducible final
suffix still counts once. Units are phrases, not bits. This API performs no
normalization and does not estimate an unknown source's entropy rate.
It allocates no heap, but its scalar source scan has quadratic worst-case time:
large diverse inputs can be slow. See the [definition, history, worked examples,
and limits](docs/complexity/lz76.md) and [measured baseline](docs/benchmarks/lz76.md).

### Explicit LZ76 scales

```rust
use celandine::complexity::{Lz76Summary, lz76_phrase_density, lz76_complexity_asymptotic};
assert_eq!(lz76_phrase_density(b"ABAB"), 0.75);
assert_eq!(lz76_complexity_asymptotic(b"ABAB", 2), Ok(1.5));
let summary = Lz76Summary::from_bytes(b"ABAB");
assert_eq!(summary.asymptotic(4), Ok(0.75));
```

`ABAB` parses as `A | B | AB`: c=3 phrases, N=4 byte symbols. Density is
`c/N`; the asymptotic scale is `c*log_K(N)/N`, with K possible byte states,
including unobserved ones. Both are dimensionless. Density lies in [0,1]; the
asymptotic value can exceed one and is not an exact finite-sample entropy rate.
Empty input returns zero for valid K; a singleton has density one and asymptotic
zero. K must be 2..=256 and accommodate observed support. Reusable summaries
avoid parsing twice; all operations allocate no heap memory. See
[formulas, history and limits](docs/complexity/lz76_normalized.md),
[independent verification](docs/references/lz76_normalized.md), and
[performance](docs/benchmarks/lz76_normalized.md).

## Try it on sample data

```sh
cargo run --locked --example shannon
cargo run --locked --example hartley
cargo run --locked --example renyi
cargo run --locked --example collision
cargo run --locked --example min_entropy
cargo run --locked --example tsallis
cargo run --locked --example ngrams
cargo run --locked --example windows
cargo run --locked --example blocks
cargo run --locked --example statistical_complexity
cargo run --locked --example block_entropy
cargo run --locked --example conditional_order
cargo run --locked --example block_profile
cargo run --locked --example joint
cargo run --locked --example mutual
cargo run --locked --example pointwise
cargo run --locked --example conditional_pair
cargo run --locked --example surprisal
cargo run --locked --example total_variation
cargo run --locked --example jensen_shannon
cargo run --locked --example kl
cargo run --locked --example hellinger
cargo run --locked --example subword
cargo run --locked --example lz76
cargo run --locked --example lz76_normalized
```

Edit the samples in [examples/shannon.rs](examples/shannon.rs) and rerun to see
the results. For example, `AAAA` gives `0.000000`, `ABAB` gives `1.000000`, and
`ABCD` gives `2.000000` bits per symbol. This is a runnable library example;
the automated tests verify correctness independently of manual inspection.
The Shannon example reuses each histogram to compare bits, nats, and decimal
information units per symbol; `ABCD` also gives `1.386294` nats and `0.602060`
decimal units per symbol.

The [Hartley comparison example](examples/hartley.rs) counts each sample once
and displays both entropies. For `AAAB` it prints Shannon `0.811278` and Hartley
`1.000000`; for `AB` both are `1.000000` bits per symbol. Edit its samples to
explore how frequencies affect the two measures.

The [Rényi comparison example](examples/renyi.rs) reuses one histogram to show
orders 0, 0.5, 1, 2, and infinity. For `AAAB`, results decrease from 1.000000 at
zero to 0.678072 at two and 0.415037 at infinity. Edit its samples and orders to
explore the effect of frequency balance.

The [collision example](examples/collision.rs) prints the matching probability
and compares collision, Shannon, and Hartley entropy. Empty input has no matching
probability; the example labels that explicitly while showing the zero-entropy
convention. Edit its samples and rerun to explore frequency concentration.

The [min-entropy example](examples/min_entropy.rs) prints the largest probability
and compares min-entropy, collision, Shannon, and Hartley using one histogram.
Its final two samples share the same dominant probability but different remaining
frequencies, illustrating what min-entropy captures and what it ignores.

The [Tsallis example](examples/tsallis.rs) shows orders 0, 0.5, 1, 2, and 4,
explains the scaling, and prints additional values just below and above one.
For uniform `AB`, it prints `1.442695`, `1.000000`, and `0.721348` at orders
zero, one, and two: uniformity does not make Tsallis constant across orders.

The [n-gram example](examples/ngrams.rs) prints overlapping blocks, their counts,
and probabilities. `ABABA` at length two has four occurrences and two distinct
blocks, each with probability `0.5`. It also contrasts `AABB` with `ABAB`, handles
binary data, and explains empty results and zero-length rejection.

The [total variation example](examples/total_variation.rs) compares unequal sample
lengths, identical composition with different ordering, disjoint supports, binary
data, and empty-input errors.

The [Jensen–Shannon example](examples/jensen_shannon.rs) shows both outputs,
equal mixture weights with unequal sample lengths, binary data, and empty errors.

The [subword example](examples/subword.rs) shows complete short profiles, a bounded
prefix, empty-word behavior, and how `AABB` and `ABAB` differ despite equal byte counts.

The [LZ76 example](examples/lz76.rs) explains overlapping copying, prints worked
parses and counts, and shows why reversing a sample can change the result.

## Documentation

- [Mathematical conventions](docs/mathematical-conventions.md)
- [Byte counts and empirical probabilities explained](docs/distribution.md)
- [Overlapping n-grams, counts, and probabilities](docs/ngrams.md)
- [Shannon definition and interpretation](docs/entropy/shannon.md)
- [Shannon logarithm bases and units](docs/entropy/shannon_base.md)
- [Hartley definition and interpretation](docs/entropy/hartley.md)
- [Rényi definition and interpretation](docs/entropy/renyi.md)
- [Collision definition and interpretation](docs/entropy/collision.md)
- [Min-entropy definition and interpretation](docs/entropy/min_entropy.md)
- [Tsallis definition and interpretation](docs/entropy/tsallis.md)
- [Total variation definition and interpretation](docs/divergence/total_variation.md)
- [Total variation reference notes](docs/references/total_variation.md)
- [Total variation performance and memory baseline](docs/benchmarks/total_variation.md)
- [Jensen–Shannon divergence](docs/divergence/jensen_shannon.md) and [distance](docs/divergence/jensen_shannon_distance.md)
- [Jensen–Shannon references](docs/references/jensen_shannon.md) and [benchmarks](docs/benchmarks/jensen_shannon.md)
- [Subword complexity](docs/complexity/subword.md), [independent verification](docs/references/subword.md), and [performance](docs/benchmarks/subword.md)
- [LZ76 definition](docs/complexity/lz76.md), [verification](docs/references/lz76.md), and [performance](docs/benchmarks/lz76.md)
- [Self-information and surprisal](docs/information/surprisal.md), [verification](docs/references/surprisal.md), and [performance](docs/benchmarks/surprisal.md)
- [Kullback–Leibler divergence](docs/divergence/kl.md), [verification](docs/references/kl.md), and [performance](docs/benchmarks/kl.md)
- [Hellinger distance](docs/divergence/hellinger.md), [verification](docs/references/hellinger.md), and [performance](docs/benchmarks/hellinger.md)
- [Pointwise mutual information](docs/information/pointwise.md), [verification](docs/references/pointwise.md), and [performance](docs/benchmarks/pointwise.md)
- [Numerical behavior](docs/numerical-behavior.md)
- [Toolchain, platform, and compatibility policy](docs/support.md)
- [v0.1 readiness review](docs/releases/v0.1-readiness.md)
- [Fuzz targets, replay, and campaign workflow](docs/fuzzing.md)
- [Bibliography](docs/references.md), [Shannon reference notes](docs/references/shannon.md),
  [Hartley reference notes](docs/references/hartley.md),
  [Rényi reference notes](docs/references/renyi.md),
  [collision reference notes](docs/references/collision.md),
  [min-entropy reference notes](docs/references/min_entropy.md),
  and [Tsallis reference notes](docs/references/tsallis.md)
- [Shannon benchmark baseline](docs/benchmarks.md), [Hartley baseline](docs/benchmarks/hartley.md),
  [Rényi baseline](docs/benchmarks/renyi.md),
  [collision baseline](docs/benchmarks/collision.md),
  [min-entropy baseline](docs/benchmarks/min_entropy.md),
  and [Tsallis baseline](docs/benchmarks/tsallis.md)
- [N-gram baseline](docs/benchmarks/ngrams.md)
- [Shannon explicit-base baseline](docs/benchmarks/shannon_base.md)
- [100 MiB latency and peak-memory measurements](docs/benchmarks/large-input-memory.md)
- [Authoritative project plan](finite_sequence_information_complexity_project_plan.md)

## Development

Follow the [development and validation workflow](CONTRIBUTING.md) for every
iteration. It defines the standing requirements for new functionality, manual
examples, regression tests, independent references, and performance checks.

[Continuous integration](CONTRIBUTING.md#continuous-integration) runs the checks
on Ubuntu with Rust 1.90.0 and Python 3.12, including debug/release tests,
independent references, examples, and benchmark compilation. Timing baselines
remain separate local measurements. Dedicated fuzz seeds also replay on Rust
1.90.0; a separate pinned nightly job runs bounded AddressSanitizer campaigns.

Minimum supported Rust: **1.90**, edition 2024. The tested runtime target is
Linux x86-64 (`x86_64-unknown-linux-gnu`); see the [support policy](docs/support.md).
Python 3.10+ is used only to regenerate/check reference
fixtures; ordinary Rust tests need no Python interpreter. Criterion and proptest
are development dependencies only. The lockfile is retained for reproducibility.

```sh
cargo build --locked
cargo test --locked
cargo test --locked --all-features
cargo test --locked --release --test allocations
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo doc --locked --no-deps
python3 scripts/reference_shannon.py --check
python3 scripts/reference_shannon_base.py --check
python3 scripts/reference_hartley.py --check
python3 scripts/reference_renyi.py --check
python3 scripts/reference_collision.py --check
python3 scripts/reference_min_entropy.py --check
python3 scripts/reference_tsallis.py --check
python3 scripts/reference_ngrams.py --check
python3 scripts/reference_conditional_pair.py --check
python3 scripts/reference_surprisal.py --check
python3 scripts/reference_total_variation.py --check
python3 scripts/reference_jensen_shannon.py --check
python3 scripts/reference_kl.py --check
python3 scripts/reference_hellinger.py --check
python3 scripts/reference_pointwise.py --check
python3 scripts/reference_subword.py --check
python3 scripts/reference_lz76.py --check
python3 scripts/reference_lz76_normalized.py --check
python3 scripts/reference_compression.py --check
cargo bench --locked --bench shannon
cargo bench --locked --bench shannon_base
cargo bench --locked --bench hartley
cargo bench --locked --bench renyi
cargo bench --locked --bench collision
cargo bench --locked --bench min_entropy
cargo bench --locked --bench tsallis
cargo bench --locked --bench ngrams
cargo bench --locked --bench conditional_pair
cargo bench --locked --bench surprisal
cargo bench --locked --bench total_variation
cargo bench --locked --bench jensen_shannon
cargo bench --locked --bench kl
cargo bench --locked --bench hellinger
cargo bench --locked --bench pointwise
cargo bench --locked --bench subword
cargo bench --locked --bench lz76
cargo bench --locked --bench lz76_normalized
cargo bench --locked --features compression-deflate --bench compression
```

Property tests use fixed seeds and 256 cases per property (128 for the larger
compression inputs) for reproducible baseline validation. Regression cases produced by proptest should be retained.
The independent Python calculation uses exact rational counts and 80-digit
decimal logarithms for Shannon. Hartley independently counts sets and checks
all 257 possible byte-support sizes with 80-digit logarithms. Rust tests compare
with the default-unit fixtures to `1e-12` absolute tolerance in the documented units.
Rényi adds 345 fixtures from 120-digit direct calculations (with bounded limiting values for
the largest orders), including adjacent orders around one and extreme counts.
Collision adds 45 exact-rational reference fixtures and properties based on
explicit pair enumeration and exact integer complements at extreme counts.
Min-entropy adds 48 exact-rational reference fixtures, independent minimum-surprise
checks, and properties covering dominant symbols and extreme count tables.
Tsallis adds 532 reference fixtures, including bounded large-order references,
and properties for order monotonicity, differing pairs, and product composition.
N-grams add 433 exact-rational Python fixtures, exhaustive short binary inputs,
reversal/relabeling properties, and allocation checks for extraction and reuse.
Explicit Shannon bases add 144 independent 120-digit fixtures using exact `f64`
base values, invalid-base checks, unit-conversion properties, and allocation tests.
Their absolute error is checked at equivalent bit scale because values near
base one amplify absolute rounding error; ordinary fixtures also check relative
accuracy as described in the [numerical notes](docs/entropy/shannon_base.md).

Total variation adds 148 exact-rational fixtures, event-enumeration checks,
metric properties, and a dedicated fuzz target.

Jensen–Shannon adds 171 high-precision reference pairs, a dedicated fuzz target,
and separate divergence/distance benchmarks.

Subword complexity adds 264 exact independent profiles, exhaustive short binary
inputs, property tests, allocation checks, and a bounded full-profile fuzz target.

LZ76 adds 1,035 independently generated histories, an exhaustive minimum-production
oracle, property/allocation tests, and a dedicated fuzz target.

Compression adds hand-parsed stream checks, 27 independently decoded streams,
128 seeded materialized-stream comparisons, error/empty-input tests, and bounded
fuzzing. Default and all-feature configurations are validated separately.

Sliding windows add 1,728 independent positional fixtures, stateful iterator
properties, extreme-skip regression coverage, allocation checks, and dedicated
fuzz and performance measurements.

Fixed blocks add 325 independent partitions, reconstruction and remainder checks,
stateful properties, allocation tests, fuzzing, and latency/memory measurements.

Normalized Jensen–Shannon statistical complexity adds explicit alphabet semantics,
853 high-precision reference cases, a near-certainty regression, properties,
fuzzing and allocation/performance measurements.

Block entropy adds 1,254 high-precision cases, overlap/boundary and seeded
invariance checks, allocation checks, dedicated fuzzing and performance evidence.

Conditional entropy by order adds 2,419 high-precision matched-sample fixtures,
boundary and full-successor tests, properties, fuzzing and performance evidence.

Block-entropy profiles add 1,831 high-precision profile cases, stateful traversal
properties, allocation checks for laziness, fuzzing and bounded measurements.

Joint distributions and entropy add 1,387 independent paired fixtures, marginal
and entropy properties, full-alphabet tests, allocation checks and dedicated fuzzing.

Mutual information adds 1,389 high-precision cases, tiny-value relative checks,
exact independence tests, properties, allocation checks, fuzzing and measurements.

Explicit LZ76 scales add 7,224 independent cases, alphabet/finite-size properties,
allocation checks, a runnable example, fuzzing and measured summary reuse.

Aligned-pair conditional entropy adds 1,397 independent fixtures, direction and
weighted-group tests, tiny-value checks, allocation-free reuse, fuzzing and measurements.

Self-information and surprisal add 3,101 exact-rational 100-digit fixtures,
domain and positive-zero checks, Shannon-mean, monotonicity and additivity
properties, allocation checks, fuzzing and measurements.

Kullback–Leibler divergence adds 1,263 independent 160-digit fixtures, direction,
infinity and positive-zero checks, Gibbs, cross-entropy, scaling, permutation,
Pinsker and Jensen–Shannon properties, allocation checks, fuzzing and measurements.

Hellinger distance adds 1,302 independent 160-digit fixtures, bitwise symmetry,
zero and disjoint-one checks, triangle inequality, Bhattacharyya identity, total
variation sandwich, KL bound, scaling and permutation properties, allocation
checks, fuzzing and measurements.

Pointwise mutual information adds 1,539 independent 120-digit fixtures, error
precedence, `-inf` and positive-zero checks, tiny-value relative checks, the
mutual-information mean, upper-bound, swap, relabeling and scaling properties,
allocation checks, fuzzing and measurements.

The six byte entropy measures, aligned-pair conditional entropy, self-information and surprisal, mutual information and pointwise mutual information, joint entropy and reusable joint laws, block entropy and its lazy profiles, conditional entropy by order, n-gram primitives, fixed blocks, sliding windows, total variation,
Jensen–Shannon comparisons, Kullback–Leibler divergence, Hellinger distance, subword complexity, raw LZ76 complexity and explicit normalization scales, normalized Jensen–Shannon statistical complexity, and optional
compression measurements and ordered NCD are implemented, including explicit Shannon logarithm bases. The [v0.1 readiness review](docs/releases/v0.1-readiness.md)
records passing validation and remaining release-scope decisions. Dedicated fuzz
campaigns, 100 MiB entropy benchmarks, and controlled peak-memory measurements
now supplement the property tests. Publishing stays disabled until the remaining
release gates are resolved.
Development now prioritizes breadth across categories, with total variation and
Jensen–Shannon comparisons followed by subword and LZ76 complexity for sequence structure, then optional
compression length, ratio, ordered NCD, sliding windows, fixed blocks, statistical complexity, and block entropy.
Conditional entropy by order and block-entropy profiles are implemented. Joint
distributions, joint entropy, mutual information and named normalized LZ76 variants
are implemented, completing the agreed ten-increment list. Aligned-pair conditional
entropy, self-information, empirical surprisal, Kullback–Leibler divergence, Hellinger distance and pointwise mutual information are also implemented. Other metrics, a
CLI, and bindings remain future work.

## License

Licensed under the [MIT License](LICENSE).
