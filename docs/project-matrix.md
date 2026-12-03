# Celandine — capabilities and coverage

What Celandine can measure today, the evidence behind each capability, and the gaps to
close next. This page summarizes the repository and the authoritative
[project plan](../finite_sequence_information_complexity_project_plan.md); it is a
capability inventory, not a line-coverage percentage. All links are relative, so they
always point at the revision you are viewing.

**Snapshot:** 3 December 2026, after the four v0.2 completion increments (self-information
and surprisal, KL divergence, Hellinger distance, pointwise mutual information). All ten
agreed breadth increments are also complete.

## At a glance

| Measure | Value |
| --- | ---: |
| Implemented capability groups | 33 |
| Partial | 1 |
| Proposed next | 3 |
| Planned | 10 |
| Research | 10 |
| Dedicated fuzz targets | 23 (402 generated + 3 retained seeds) |
| Default runtime dependencies | 0 (optional fixed zlib backend) |
| Crate | Rust library, bytes first, MIT; `v0.1.0` manifest, publishing disabled |

## Proposed next increments

Proposed, not yet scheduled. Each increment still needs its own definition, validation
and review.

**Recommended first: Bhattacharyya coefficient and distance.** Measure the overlap of two
byte laws as `BC = Σ √(p_i q_i)` and its log distance. This finishes the plan's divergence
family; Hellinger distance already evaluates the coefficient from exact count products, so
the remaining decisions are the distance convention and disjoint-support behavior.

| # | Capability | Status | Why | Next step | Plan section |
| ---: | --- | --- | --- | --- | --- |
| 1 | [Bhattacharyya coefficient & distance](#bhattacharyya-coefficient--distance) | ➡️ Proposed next | Completes the plan's divergence family; Hellinger already computes the coefficient internally. | Define BC = Σ√(p_i q_i) and D_B = −ln BC, with +∞ for disjoint supports; reuse the exact-product arithmetic now used by Hellinger. | 9 · 8.6 |
| 2 | [Validated probability-vector import](#validated-probability-vector-import) | ➡️ Proposed next | Unblocks KL, Hellinger and surprisal on supplied (not only observed) laws. | Decide finite/nonnegative checks, explicit tolerance and whether count-only v0.1 scope is retained. | 6 · 5.2 |
| 3 | [Public context extraction & counts](#public-context-extraction--counts) | ◐ Partial | Turns machinery already powering conditional entropy into a reusable public transform. | Expose a documented context/target transform and count representation; define boundaries and reuse. | 6 · 5.5 / 15 · 14.4 |
| 4 | [Conditional mutual information](#conditional-mutual-information) | ➡️ Proposed next | Natural next information measure after mutual information and PMI. | Add triple/tuple laws, then define sampling and stable nonnegative evaluation. | 8 · 7.5 |

## Coverage matrix

✓ = linked evidence exists for the implemented scope (evidence may be shared across related
APIs). — = no implementation evidence claimed. Statuses: ✅ Implemented, ◐ Partial, ➡️ Proposed next, ○ Planned, 🔬 Research.
Each capability's API, formula, worked example and limits are in
[Capability details](#capability-details).

### Foundations

| Capability | Status | What it lets you do | Tests | Ref. | Example | Fuzz | Perf. | Docs |
| --- | --- | --- | :---: | :---: | :---: | :---: | :---: | :---: |
| [Byte counts & distributions](#byte-counts--distributions) | ✅ Implemented | Count byte frequencies once and reuse the empirical law across metrics. | [✓](../tests/canonical.rs) | [✓](../scripts/reference_shannon.py) | [✓](../examples/shannon.rs) | [✓](../docs/fuzzing/initial-campaign.md) | [✓](../docs/benchmarks.md) | [✓](../docs/distribution.md) |
| [N-gram counts & laws](#n-gram-counts--laws) | ✅ Implemented | Measure the frequency of overlapping patterns, preserving local order. | [✓](../tests/ngrams.rs) | [✓](../scripts/reference_ngrams.py) | [✓](../examples/ngrams.rs) | [✓](../docs/fuzzing/initial-campaign.md) | [✓](../docs/benchmarks/ngrams.md) | [✓](../docs/ngrams.md) |
| [Joint laws & marginals](#joint-laws--marginals) | ✅ Implemented | Count aligned byte pairs and retrieve each coordinate’s marginal distribution. | [✓](../tests/joint.rs) | [✓](../scripts/reference_joint.py) | [✓](../examples/joint.rs) | [✓](../docs/fuzzing/joint.md) | [✓](../docs/benchmarks/joint.md) | [✓](../docs/joint-distributions.md) |
| [Validated probability-vector import](#validated-probability-vector-import) | ➡️ Proposed next | Construct a law directly from probabilities rather than integer observations. | — | — | — | — | — | — |
| [Public conditional distributions](#public-conditional-distributions) | ○ Planned | Expose reusable P(next\|context) or P(X\|Y) laws. | — | — | — | — | — | — |

### Byte entropy

| Capability | Status | What it lets you do | Tests | Ref. | Example | Fuzz | Perf. | Docs |
| --- | --- | --- | :---: | :---: | :---: | :---: | :---: | :---: |
| [Shannon entropy](#shannon-entropy) | ✅ Implemented | Measure average symbol uncertainty from observed frequencies. | [✓](../tests/canonical.rs) | [✓](../scripts/reference_shannon.py) | [✓](../examples/shannon.rs) | [✓](../docs/fuzzing/initial-campaign.md) | [✓](../docs/benchmarks.md) | [✓](../docs/entropy/shannon.md) |
| [Explicit Shannon log bases](#explicit-shannon-log-bases) | ✅ Implemented | Choose bits, nats or decimal information units without changing the empirical law. | [✓](../tests/shannon_base.rs) | [✓](../scripts/reference_shannon_base.py) | [✓](../examples/shannon.rs) | [✓](../docs/fuzzing/initial-campaign.md) | [✓](../docs/benchmarks/shannon_base.md) | [✓](../docs/entropy/shannon_base.md) |
| [Hartley entropy](#hartley-entropy) | ✅ Implemented | Measure observed support diversity regardless of frequency imbalance. | [✓](../tests/hartley.rs) | [✓](../scripts/reference_hartley.py) | [✓](../examples/hartley.rs) | [✓](../docs/fuzzing/initial-campaign.md) | [✓](../docs/benchmarks/hartley.md) | [✓](../docs/entropy/hartley.md) |
| [Rényi entropy](#rényi-entropy) | ✅ Implemented | Tune sensitivity to common or rare observed symbols using an explicit order. | [✓](../tests/renyi.rs) | [✓](../scripts/reference_renyi.py) | [✓](../examples/renyi.rs) | [✓](../docs/fuzzing/initial-campaign.md) | [✓](../docs/benchmarks/renyi.md) | [✓](../docs/entropy/renyi.md) |
| [Collision entropy](#collision-entropy) | ✅ Implemented | Quantify the chance that two draws from the empirical law agree. | [✓](../tests/collision.rs) | [✓](../scripts/reference_collision.py) | [✓](../examples/collision.rs) | [✓](../docs/fuzzing/initial-campaign.md) | [✓](../docs/benchmarks/collision.md) | [✓](../docs/entropy/collision.md) |
| [Min-entropy](#min-entropy) | ✅ Implemented | Measure uncertainty governed by the most frequent symbol. | [✓](../tests/min_entropy.rs) | [✓](../scripts/reference_min_entropy.py) | [✓](../examples/min_entropy.rs) | [✓](../docs/fuzzing/initial-campaign.md) | [✓](../docs/benchmarks/min_entropy.md) | [✓](../docs/entropy/min_entropy.md) |
| [Tsallis entropy](#tsallis-entropy) | ✅ Implemented | Explore a generalized entropy family with an explicit order and scale. | [✓](../tests/tsallis.rs) | [✓](../scripts/reference_tsallis.py) | [✓](../examples/tsallis.rs) | [✓](../docs/fuzzing/initial-campaign.md) | [✓](../docs/benchmarks/tsallis.md) | [✓](../docs/entropy/tsallis.md) |
| [Standalone normalized Shannon entropy](#standalone-normalized-shannon-entropy) | ○ Planned | Scale uncertainty against a deliberately chosen alphabet. | — | — | — | — | — | — |

### Information

| Capability | Status | What it lets you do | Tests | Ref. | Example | Fuzz | Perf. | Docs |
| --- | --- | --- | :---: | :---: | :---: | :---: | :---: | :---: |
| [Joint entropy](#joint-entropy) | ✅ Implemented | Measure combined uncertainty in two aligned byte observations. | [✓](../tests/joint.rs) | [✓](../scripts/reference_joint.py) | [✓](../examples/joint.rs) | [✓](../docs/fuzzing/joint.md) | [✓](../docs/benchmarks/joint.md) | [✓](../docs/entropy/joint.md) |
| [Mutual information](#mutual-information) | ✅ Implemented | Measure shared information between two aligned byte sequences. | [✓](../tests/mutual.rs) | [✓](../scripts/reference_mutual.py) | [✓](../examples/mutual.rs) | [✓](../docs/fuzzing/mutual.md) | [✓](../docs/benchmarks/mutual.md) | [✓](../docs/information/mutual.md) |
| [Conditional entropy of aligned pairs](#conditional-entropy-of-aligned-pairs) | ✅ Implemented | Measure uncertainty in the first byte sequence after observing the second. | [✓](../tests/conditional_pair.rs) | [✓](../scripts/reference_conditional_pair.py) | [✓](../examples/conditional_pair.rs) | [✓](../docs/fuzzing/conditional_pair.md) | [✓](../docs/benchmarks/conditional_pair.md) | [✓](../docs/entropy/conditional.md) |
| [Self-information & surprisal](#self-information--surprisal) | ✅ Implemented | Measure the surprise of one probability or one byte under an empirical law. | [✓](../tests/surprisal.rs) | [✓](../scripts/reference_surprisal.py) | [✓](../examples/surprisal.rs) | [✓](../docs/fuzzing/surprisal.md) | [✓](../docs/benchmarks/surprisal.md) | [✓](../docs/information/surprisal.md) |
| [Pointwise mutual information](#pointwise-mutual-information) | ✅ Implemented | Inspect which aligned byte pairs carry association, and in which direction. | [✓](../tests/pointwise.rs) | [✓](../scripts/reference_pointwise.py) | [✓](../examples/pointwise.rs) | [✓](../docs/fuzzing/pointwise.md) | [✓](../docs/benchmarks/pointwise.md) | [✓](../docs/information/pointwise.md) |
| [Conditional mutual information](#conditional-mutual-information) | ➡️ Proposed next | Measure shared information after a third variable is known. | — | — | — | — | — | — |
| [Total correlation](#total-correlation) | ○ Planned | Measure dependence shared across several variables. | — | — | — | — | — | — |

### Divergence & distance

| Capability | Status | What it lets you do | Tests | Ref. | Example | Fuzz | Perf. | Docs |
| --- | --- | --- | :---: | :---: | :---: | :---: | :---: | :---: |
| [Total variation distance](#total-variation-distance) | ✅ Implemented | Compare how different two byte-frequency laws are. | [✓](../tests/total_variation.rs) | [✓](../scripts/reference_total_variation.py) | [✓](../examples/total_variation.rs) | [✓](../docs/fuzzing/total-variation.md) | [✓](../docs/benchmarks/total_variation.md) | [✓](../docs/divergence/total_variation.md) |
| [Jensen–Shannon divergence](#jensenshannon-divergence) | ✅ Implemented | Compare two laws through an equal-weight mixture. | [✓](../tests/jensen_shannon.rs) | [✓](../scripts/reference_jensen_shannon.py) | [✓](../examples/jensen_shannon.rs) | [✓](../docs/fuzzing/jensen-shannon.md) | [✓](../docs/benchmarks/jensen_shannon.md) | [✓](../docs/divergence/jensen_shannon.md) |
| [Jensen–Shannon distance](#jensenshannon-distance) | ✅ Implemented | Use the square root of JS divergence as a symmetric distribution distance. | [✓](../tests/jensen_shannon.rs) | [✓](../scripts/reference_jensen_shannon.py) | [✓](../examples/jensen_shannon.rs) | [✓](../docs/fuzzing/jensen-shannon.md) | [✓](../docs/benchmarks/jensen_shannon.md) | [✓](../docs/divergence/jensen_shannon_distance.md) |
| [KL divergence](#kl-divergence) | ✅ Implemented | Measure directed discrepancy D(P‖Q) from a reference byte law. | [✓](../tests/kl.rs) | [✓](../scripts/reference_kl.py) | [✓](../examples/kl.rs) | [✓](../docs/fuzzing/kl.md) | [✓](../docs/benchmarks/kl.md) | [✓](../docs/divergence/kl.md) |
| [Hellinger distance](#hellinger-distance) | ✅ Implemented | Compare laws through square-root probabilities with a bounded symmetric metric. | [✓](../tests/hellinger.rs) | [✓](../scripts/reference_hellinger.py) | [✓](../examples/hellinger.rs) | [✓](../docs/fuzzing/hellinger.md) | [✓](../docs/benchmarks/hellinger.md) | [✓](../docs/divergence/hellinger.md) |
| [Bhattacharyya coefficient & distance](#bhattacharyya-coefficient--distance) | ➡️ Proposed next | Compare distribution overlap through square-root products. | — | — | — | — | — | — |

### Sequence information

| Capability | Status | What it lets you do | Tests | Ref. | Example | Fuzz | Perf. | Docs |
| --- | --- | --- | :---: | :---: | :---: | :---: | :---: | :---: |
| [Block entropy](#block-entropy) | ✅ Implemented | Measure uncertainty of observed overlapping byte patterns. | [✓](../tests/block_entropy.rs) | [✓](../scripts/reference_block_entropy.py) | [✓](../examples/block_entropy.rs) | [✓](../docs/fuzzing/block_entropy.md) | [✓](../docs/benchmarks/block_entropy.md) | [✓](../docs/entropy/block.md) |
| [Conditional entropy by order](#conditional-entropy-by-order) | ✅ Implemented | Measure next-byte uncertainty after the preceding k bytes are known. | [✓](../tests/conditional_order.rs) | [✓](../scripts/reference_conditional_order.py) | [✓](../examples/conditional_order.rs) | [✓](../docs/fuzzing/conditional_order.md) | [✓](../docs/benchmarks/conditional_order.md) | [✓](../docs/entropy/conditional_order.md) |
| [Block-entropy profiles](#block-entropy-profiles) | ✅ Implemented | Inspect how empirical block uncertainty changes with block length. | [✓](../tests/block_profile.rs) | [✓](../scripts/reference_block_profile.py) | [✓](../examples/block_profile.rs) | [✓](../docs/fuzzing/block_profile.md) | [✓](../docs/benchmarks/block_profile.md) | [✓](../docs/entropy/block_profile.md) |
| [Named entropy-rate estimators](#named-entropy-rate-estimators) | 🔬 Research | Estimate a generating process’s rate under explicit assumptions. | — | — | — | — | — | — |
| [Excess-entropy estimator](#excess-entropy-estimator) | 🔬 Research | Estimate stored or predictive structure beyond a per-symbol rate. | — | — | — | — | — | — |

### Sequence complexity

| Capability | Status | What it lets you do | Tests | Ref. | Example | Fuzz | Perf. | Docs |
| --- | --- | --- | :---: | :---: | :---: | :---: | :---: | :---: |
| [Subword complexity & profiles](#subword-complexity--profiles) | ✅ Implemented | Count distinct contiguous patterns at each selected length. | [✓](../tests/subword.rs) | [✓](../scripts/reference_subword.py) | [✓](../examples/subword.rs) | [✓](../docs/fuzzing/subword.md) | [✓](../docs/benchmarks/subword.md) | [✓](../docs/complexity/subword.md) |
| [Raw LZ76 complexity](#raw-lz76-complexity) | ✅ Implemented | Count sequential novelty through exhaustive production phrases. | [✓](../tests/lz76.rs) | [✓](../scripts/reference_lz76.py) | [✓](../examples/lz76.rs) | [✓](../docs/fuzzing/lz76.md) | [✓](../docs/benchmarks/lz76.md) | [✓](../docs/complexity/lz76.md) |
| [Explicit LZ76 normalization](#explicit-lz76-normalization) | ✅ Implemented | Compare phrase density and a declared-alphabet asymptotic scale, reusing one parse. | [✓](../tests/lz76_normalized.rs) | [✓](../scripts/reference_lz76_normalized.py) | [✓](../examples/lz76_normalized.rs) | [✓](../docs/fuzzing/lz76_normalized.md) | [✓](../docs/benchmarks/lz76_normalized.md) | [✓](../docs/complexity/lz76_normalized.md) |
| [Linguistic complexity](#linguistic-complexity) | 🔬 Research | Compare observed substring diversity with an explicit finite maximum. | — | — | — | — | — | — |
| [Topological-entropy estimate](#topological-entropy-estimate) | 🔬 Research | Estimate pattern-growth behavior over a chosen length range. | — | — | — | — | — | — |
| [Additional LZ76 normalizations](#additional-lz76-normalizations) | 🔬 Research | Explore finite-maximum or shuffled-surrogate reference scales. | — | — | — | — | — | — |

### Statistical complexity

| Capability | Status | What it lets you do | Tests | Ref. | Example | Fuzz | Perf. | Docs |
| --- | --- | --- | :---: | :---: | :---: | :---: | :---: | :---: |
| [Normalized JS statistical complexity](#normalized-js-statistical-complexity) | ✅ Implemented | Combine byte-frequency diversity with departure from uniformity. | [✓](../tests/statistical_complexity.rs) | [✓](../scripts/reference_statistical_complexity.py) | [✓](../examples/statistical_complexity.rs) | [✓](../docs/fuzzing/statistical_complexity.md) | [✓](../docs/benchmarks/statistical_complexity.md) | [✓](../docs/complexity/jensen_shannon.md) |
| [Approximate & sample entropy](#approximate--sample-entropy) | 🔬 Research | Explore time-series regularity measures outside the current byte-frequency model. | — | — | — | — | — | — |
| [Permutation entropy](#permutation-entropy) | 🔬 Research | Measure patterns of order in numeric observations. | — | — | — | — | — | — |

### Transforms

| Capability | Status | What it lets you do | Tests | Ref. | Example | Fuzz | Perf. | Docs |
| --- | --- | --- | :---: | :---: | :---: | :---: | :---: | :---: |
| [Overlapping n-grams](#overlapping-n-grams) | ✅ Implemented | Borrow every complete pattern of a positive byte length. | [✓](../tests/ngrams.rs) | [✓](../scripts/reference_ngrams.py) | [✓](../examples/ngrams.rs) | [✓](../docs/fuzzing/initial-campaign.md) | [✓](../docs/benchmarks/ngrams.md) | [✓](../docs/ngrams.md) |
| [Sliding windows](#sliding-windows) | ✅ Implemented | Compose existing metrics over byte windows with an explicit stride. | [✓](../tests/windows.rs) | [✓](../scripts/reference_windows.py) | [✓](../examples/windows.rs) | [✓](../docs/fuzzing/windows.md) | [✓](../docs/benchmarks/windows.md) | [✓](../docs/transforms/windows.md) |
| [Fixed blocks & remainder](#fixed-blocks--remainder) | ✅ Implemented | Partition input into complete adjacent blocks and retain the unfinished tail. | [✓](../tests/blocks.rs) | [✓](../scripts/reference_blocks.py) | [✓](../examples/blocks.rs) | [✓](../docs/fuzzing/blocks.md) | [✓](../docs/benchmarks/blocks.md) | [✓](../docs/transforms/blocks.md) |
| [Public context extraction & counts](#public-context-extraction--counts) | ◐ Partial | Context counts already power conditional entropy internally; reusable public context APIs are missing. | — | — | — | — | — | — |

### Compression

| Capability | Status | What it lets you do | Tests | Ref. | Example | Fuzz | Perf. | Docs |
| --- | --- | --- | :---: | :---: | :---: | :---: | :---: | :---: |
| [Compressor interface, length & ratio](#compressor-interface-length--ratio) | ✅ Implemented | Measure backend-specific encoded size and size relative to input. | [✓](../tests/compression.rs) | [✓](../scripts/reference_compression.py) | [✓](../examples/compression.rs) | [✓](../docs/fuzzing/compression.md) | [✓](../docs/benchmarks/compression.md) | [✓](../docs/compression.md) |
| [Optional zlib / DEFLATE](#optional-zlib--deflate) | ✅ Implemented | Use the supplied deterministic pure-Rust compression backend. | [✓](../tests/compression.rs) | [✓](../scripts/reference_compression.py) | [✓](../examples/compression.rs) | [✓](../docs/fuzzing/compression.md) | [✓](../docs/benchmarks/compression.md) | [✓](../docs/compression.md) |
| [Ordered normalized compression distance](#ordered-normalized-compression-distance) | ✅ Implemented | Compare separate and concatenated stream sizes with inspectable components. | [✓](../tests/ncd.rs) | [✓](../scripts/reference_ncd.py) | [✓](../examples/ncd.rs) | [✓](../docs/fuzzing/ncd.md) | [✓](../docs/benchmarks/ncd.md) | [✓](../docs/compression/ncd.md) |
| [Additional compression backends](#additional-compression-backends) | ○ Planned | Compare results across optional zstd, LZ4 or Brotli engines. | — | — | — | — | — | — |
| [Symmetric NCD variant](#symmetric-ncd-variant) | ○ Planned | Combine both concatenation orders with a declared convention. | — | — | — | — | — | — |
| [Calibrated compression proxies](#calibrated-compression-proxies) | 🔬 Research | Explore overhead, dictionary effects and explicitly named complexity proxies. | — | — | — | — | — | — |

### Infrastructure & ecosystem

| Capability | Status | What it lets you do | Tests | Ref. | Example | Fuzz | Perf. | Docs |
| --- | --- | --- | :---: | :---: | :---: | :---: | :---: | :---: |
| [Incremental counts & streaming](#incremental-counts--streaming) | ○ Planned | Accumulate observations across chunks without retaining the whole sample. | — | — | — | — | — | — |
| [Generic discrete symbols](#generic-discrete-symbols) | ○ Planned | Support characters, token IDs and other finite symbol types. | — | — | — | — | — | — |
| [Further performance optimization](#further-performance-optimization) | ○ Planned | Improve measured bottlenecks while retaining scalar reference behavior. | — | — | — | — | — | — |
| [Analysis context, batches & metadata](#analysis-context-batches--metadata) | ○ Planned | Reuse work across multi-metric profiles and batch/distance-matrix analysis. | — | — | — | — | — | — |
| [CLI, Python, C ABI & WASM](#cli-python-c-abi--wasm) | ○ Planned | Expose the Rust library through separate interfaces. | — | — | — | — | — | — |

### Research backlog

| Capability | Status | What it lets you do | Tests | Ref. | Example | Fuzz | Perf. | Docs |
| --- | --- | --- | :---: | :---: | :---: | :---: | :---: | :---: |
| [Finite-sample entropy corrections](#finite-sample-entropy-corrections) | 🔬 Research | Study source-entropy bias on short observations. | — | — | — | — | — | — |
| [Further information & complexity families](#further-information--complexity-families) | 🔬 Research | Cross entropy, Rényi/Tsallis divergences, transfer entropy, grammar complexity and related research. | — | — | — | — | — | — |

## Capability details

### Foundations — details

#### Byte counts & distributions

**Status:** ✅ Implemented. Count byte frequencies once and reuse the empirical law across metrics.

- **API:** `ByteHistogram · Distribution`
- **Formula:** p(b) = count(b)/N; b is a byte label and N the sample size. Probabilities are dimensionless.
- **Example:** AAAB → A:3, B:1 → probabilities 0.75, 0.25; support size 2.
- **Limits:** Checked integer-count import; no arbitrary floating probability-vector constructor. Empty state is explicit.

#### N-gram counts & laws

**Status:** ✅ Implemented. Measure the frequency of overlapping patterns, preserving local order.

- **API:** `ngram_counts · ngram_probabilities · NgramDistribution`
- **Formula:** Count each length-n byte block starting at positions 0 through L−n; divide by L−n+1 when n≤L.
- **Example:** ABABA, n=2 → AB:2, BA:2 → each probability 1/2.
- **Limits:** Positive n; count tables allocate and borrow input. This is not a public conditional-law object.

#### Joint laws & marginals

**Status:** ✅ Implemented. Count aligned byte pairs and retrieve each coordinate’s marginal distribution.

- **API:** `joint_counts · joint_probabilities · JointDistribution`
- **Formula:** p(a,b) = paired_count(a,b)/N; sum over one coordinate to obtain the other marginal.
- **Example:** AABB paired with XYXY → AX, AY, BX, BY each have probability 1/4.
- **Limits:** Equal input lengths required. Supports byte pairs, not arbitrary tuples.

#### Validated probability-vector import

**Status:** ➡️ Proposed next. Construct a law directly from probabilities rather than integer observations.

- **Next step:** Decide finite/nonnegative checks, explicit tolerance and whether count-only v0.1 scope is retained.
- **Why:** Unblocks KL, Hellinger and surprisal on supplied (not only observed) laws.
- **Plan section:** 6 · 5.2

#### Public conditional distributions

**Status:** ○ Planned. Expose reusable P(next|context) or P(X|Y) laws.

- **Next step:** Define query/ownership contracts; reuse joint and context machinery without hidden normalization.
- **Plan section:** 3 / 6 · 5.5

### Byte entropy — details

#### Shannon entropy

**Status:** ✅ Implemented. Measure average symbol uncertainty from observed frequencies.

- **API:** `shannon · shannon_distribution`
- **Formula:** H = −Σ pᵢ log₂ pᵢ, in bits per symbol; pᵢ is a nonzero observed symbol probability.
- **Example:** ABCD → four probabilities 1/4 → H=2 bits/symbol.
- **Limits:** Ignores ordering; exact empirical quantity evaluated with f64, not exact source entropy. Empty input returns zero.

#### Explicit Shannon log bases

**Status:** ✅ Implemented. Choose bits, nats or decimal information units without changing the empirical law.

- **API:** `shannon_with_base · shannon_distribution_with_base`
- **Formula:** H_b = H₂/log₂(b); b is a finite logarithm base greater than one.
- **Example:** ABCD → 2 bits, or 2 ln(2) ≈ 1.386294 nats per symbol.
- **Limits:** This changes units; it does not normalize entropy to [0,1].

#### Hartley entropy

**Status:** ✅ Implemented. Measure observed support diversity regardless of frequency imbalance.

- **API:** `hartley_entropy · hartley_entropy_distribution`
- **Formula:** H₀ = log₂(k), where k is the number of observed distinct symbols; bits/symbol.
- **Example:** AAAB → support {A,B}, k=2 → H₀=1 bit/symbol.
- **Limits:** Observed support only; empty input returns zero by convention.

#### Rényi entropy

**Status:** ✅ Implemented. Tune sensitivity to common or rare observed symbols using an explicit order.

- **API:** `renyi_entropy · renyi_entropy_distribution`
- **Formula:** Hα = log₂(Σ pᵢ^α)/(1−α), in bits/symbol; α=1 uses Shannon, α=∞ uses min-entropy.
- **Example:** ABAB → p=(1/2,1/2) → Hα=1 bit/symbol for every supported order.
- **Limits:** Nonnegative orders, including +∞; invalid orders error. Stable treatment near one.

#### Collision entropy

**Status:** ✅ Implemented. Quantify the chance that two draws from the empirical law agree.

- **API:** `collision_entropy · collision_entropy_distribution`
- **Formula:** H₂ = −log₂(Σ pᵢ²), in bits/symbol. The sum is the collision probability.
- **Example:** AAAB → (3/4)²+(1/4)²=5/8 → H₂≈0.678072 bits/symbol.
- **Limits:** Dedicated Rényi order-two API; not a cryptographic security certificate.

#### Min-entropy

**Status:** ✅ Implemented. Measure uncertainty governed by the most frequent symbol.

- **API:** `min_entropy · min_entropy_distribution`
- **Formula:** H∞ = −log₂(max pᵢ), in bits/symbol.
- **Example:** AAAB → maximum probability 3/4 → H∞≈0.415037 bits/symbol.
- **Limits:** An empirical concentration measure; no claim about adversarial source entropy.

#### Tsallis entropy

**Status:** ✅ Implemented. Explore a generalized entropy family with an explicit order and scale.

- **API:** `tsallis_entropy · tsallis_entropy_distribution`
- **Formula:** S_q = (1−Σ pᵢ^q)/((q−1) ln 2); q=1 uses Shannon. Fixed Shannon-bit scaling.
- **Example:** ABAB, q=2 → (1−1/2)/ln 2≈0.721348 in the documented scale.
- **Limits:** Finite q≥0; not generally an additive information length or a normalized score.

#### Standalone normalized Shannon entropy

**Status:** ○ Planned. Scale uncertainty against a deliberately chosen alphabet.

- **Next step:** Choose observed versus declared alphabet semantics; do not confuse log-base conversion or the JS product with this API.
- **Plan section:** 7 · 6.1

### Information — details

#### Joint entropy

**Status:** ✅ Implemented. Measure combined uncertainty in two aligned byte observations.

- **API:** `joint_entropy · joint_entropy_distribution`
- **Formula:** H(X,Y) = −Σ p(a,b) log₂ p(a,b), in bits per pair.
- **Example:** AABB and XYXY produce four equally likely pairs → 2 bits/pair.
- **Limits:** Equal lengths required; empty/empty returns zero. Does not imply independence.

#### Mutual information

**Status:** ✅ Implemented. Measure shared information between two aligned byte sequences.

- **API:** `mutual_information · mutual_information_distribution`
- **Formula:** I(X;Y) = Σ p(a,b) log₂[p(a,b)/(p_X(a)p_Y(b))], in bits per pair.
- **Example:** ABAB paired with ABAB → 1 bit/pair; AABB with XYXY → 0.
- **Limits:** Stable count-based evaluation near independence. Empirical dependence is not causation.

#### Conditional entropy of aligned pairs

**Status:** ✅ Implemented. Measure uncertainty in the first byte sequence after observing the second.

- **API:** `conditional_entropy · conditional_entropy_distribution`
- **Formula:** H(X|Y) = −Σ [c(a,b)/N] log₂[c(a,b)/c_y(b)]; c counts pairs, N observations, c_y second-coordinate counts. Bits per X observation.
- **Example:** ABCD / XXYY → two equally likely targets per given byte → 1 bit; reversing inputs → 0. AAAABC / XXXXYY → weighted uncertainty 1/3 bit.
- **Limits:** Equal lengths required. Empty/empty and deterministic X-given-Y laws return positive zero. Stable direct count evaluation; reusable joint laws allocate no new heap memory. Distinct from sequence-order conditioning.

#### Self-information & surprisal

**Status:** ✅ Implemented. Measure the surprise of one probability or one byte under an empirical law.

- **API:** `self_information · surprisal`
- **Formula:** I = −log₂(p), in bits; surprisal uses p = c/n from exact counts.
- **Example:** Under AAAB: A → log₂(4/3) ≈ 0.415 bits, B → 2 bits, absent Z → +∞.
- **Limits:** p=0 gives +∞, p=1 positive zero; invalid probabilities and empty laws are errors. Aggregates are not provided.

#### Pointwise mutual information

**Status:** ✅ Implemented. Inspect which aligned byte pairs carry association, and in which direction.

- **API:** `pointwise_mutual_information · pointwise_mutual_information_distribution`
- **Formula:** PMI(a,b) = log₂[c(a,b)·N/(c_X(a)·c_Y(b))], in bits for one pair.
- **Example:** AABB with XXYY: (A,X) → 1 bit, (A,Y) → −∞; AABB with XYXY: (A,X) → 0.
- **Limits:** −∞ for pairs that never co-occur; error when a queried byte is absent from its coordinate. Each query rescans the joint law.

#### Conditional mutual information

**Status:** ➡️ Proposed next. Measure shared information after a third variable is known.

- **Next step:** Add triple/tuple laws, then define sampling and stable nonnegative evaluation.
- **Why:** Natural next information measure after mutual information and PMI.
- **Plan section:** 8 · 7.5

#### Total correlation

**Status:** ○ Planned. Measure dependence shared across several variables.

- **Next step:** Establish multivariate joint distributions before implementing the aggregate.
- **Plan section:** 8 · 7.7

### Divergence & distance — details

#### Total variation distance

**Status:** ✅ Implemented. Compare how different two byte-frequency laws are.

- **API:** `total_variation_distance · total_variation_distance_distribution`
- **Formula:** TV(P,Q) = ½Σ |pᵢ−qᵢ|; dimensionless, from zero to one.
- **Example:** AAAA versus BBBB → disjoint support → distance 1.
- **Limits:** Nonempty distributions required. Same frequencies give zero even when order differs.

#### Jensen–Shannon divergence

**Status:** ✅ Implemented. Compare two laws through an equal-weight mixture.

- **API:** `jensen_shannon_divergence · …_distribution`
- **Formula:** J(P,Q) = H((P+Q)/2) − [H(P)+H(Q)]/2; base-two units are bits.
- **Example:** AAAA versus BBBB → mixture (1/2,1/2) → divergence 1 bit.
- **Limits:** Equal weights, nonempty laws, range [0,1] up to rounding. Distinct from its square-root distance.

#### Jensen–Shannon distance

**Status:** ✅ Implemented. Use the square root of JS divergence as a symmetric distribution distance.

- **API:** `jensen_shannon_distance · …_distribution`
- **Formula:** d_JS(P,Q) = √J(P,Q); units are square-root bits for the base-two convention.
- **Example:** AAAA versus BBBB → √1=1; identical empirical laws → 0.
- **Limits:** Nonempty laws required. A frequency comparison, not an order-sensitive sequence comparison.

#### KL divergence

**Status:** ✅ Implemented. Measure directed discrepancy D(P‖Q) from a reference byte law.

- **API:** `kl_divergence · kl_divergence_distribution`
- **Formula:** D(P‖Q) = Σ p_i log₂(p_i/q_i) over bytes with p_i > 0, in bits; P is the first argument.
- **Example:** D(AAAB‖AB) = ¾·log₂3 − 1 ≈ 0.189; D(AB‖A) = +∞.
- **Limits:** Asymmetric; +∞ when Q misses a byte P observes; no smoothing. Exact zero for proportional laws.

#### Hellinger distance

**Status:** ✅ Implemented. Compare laws through square-root probabilities with a bounded symmetric metric.

- **API:** `hellinger_distance · hellinger_distance_distribution`
- **Formula:** H = (1/√2)·√Σ(√p_i − √q_i)², dimensionless in [0, 1]; H² = 1 − BC.
- **Example:** Equal laws → 0; AA vs BB → 1; A vs AB → √(1 − √½) ≈ 0.541.
- **Limits:** Two-branch evaluation keeps results in [0, 1] without clamping; bitwise symmetric.

#### Bhattacharyya coefficient & distance

**Status:** ➡️ Proposed next. Compare distribution overlap through square-root products.

- **Next step:** Define BC = Σ√(p_i q_i) and D_B = −ln BC, with +∞ for disjoint supports; reuse the exact-product arithmetic now used by Hellinger.
- **Why:** Completes the plan's divergence family; Hellinger already computes the coefficient internally.
- **Plan section:** 9 · 8.6

### Sequence information — details

#### Block entropy

**Status:** ✅ Implemented. Measure uncertainty of observed overlapping byte patterns.

- **API:** `block_entropy · block_entropy_distribution`
- **Formula:** H_n = −Σ p(g) log₂ p(g), in bits per n-byte block; g ranges over distinct blocks.
- **Example:** ABABA, n=2 → AB and BA each appear twice → 1 bit/block.
- **Limits:** Positive block length. Not divided by n; finite overlapping observations may be biased as source estimates.

#### Conditional entropy by order

**Status:** ✅ Implemented. Measure next-byte uncertainty after the preceding k bytes are known.

- **API:** `conditional_entropy_order · …_distribution`
- **Formula:** −Σ [N(c,a)/m] log₂[N(c,a)/N(c)], in bits per predicted byte; c is a k-byte context.
- **Example:** ABABAB, k=1 → A always leads to B, B to A → zero bits/predicted byte.
- **Limits:** Uses matched contexts and targets. This is not conditional_entropy(x,y) for two aligned sequences.

#### Block-entropy profiles

**Status:** ✅ Implemented. Inspect how empirical block uncertainty changes with block length.

- **API:** `block_entropy_profile(data, max_order)`
- **Formula:** Lazily yield H₁,…,H_min(max_order,L), each in bits per block; L is byte length.
- **Example:** ABAB, cap=2 → [1, 0.918296…] because its pairs occur with probabilities 2/3 and 1/3.
- **Limits:** Capped lazy iterator. Finite boundary effects matter; differences are not automatically source entropy rates.

#### Named entropy-rate estimators

**Status:** 🔬 Research. Estimate a generating process’s rate under explicit assumptions.

- **Next step:** Select block, Markov or LZ estimator conventions; evaluate finite-size bias and source assumptions.
- **Plan section:** 10 · 9.3

#### Excess-entropy estimator

**Status:** 🔬 Research. Estimate stored or predictive structure beyond a per-symbol rate.

- **Next step:** Resolve the precise finite estimator and truncation; independently verify the plan’s conceptual formula before implementation.
- **Plan section:** 10 · 9.5

### Sequence complexity — details

#### Subword complexity & profiles

**Status:** ✅ Implemented. Count distinct contiguous patterns at each selected length.

- **API:** `subword_complexity · subword_complexity_profile`
- **Formula:** p_x(n) = number of distinct length-n substrings; units are distinct blocks.
- **Example:** ABABA → profile for n=0…5: [1,2,2,2,2,1].
- **Limits:** Empty word counts as one. Full profiles can be expensive and need not increase with length.

#### Raw LZ76 complexity

**Status:** ✅ Implemented. Count sequential novelty through exhaustive production phrases.

- **API:** `lz76_complexity`
- **Formula:** c₇₆(x) = number of exhaustive phrases, allowing overlapping copying and counting a final reproducible suffix.
- **Example:** AAAA → A | AAA → 2 phrases; ABAB → A | B | AB → 3.
- **Limits:** Allocation-free scalar parser; O(N²) worst-case work. Not LZ78 or Kolmogorov complexity.

#### Explicit LZ76 normalization

**Status:** ✅ Implemented. Compare phrase density and a declared-alphabet asymptotic scale, reusing one parse.

- **API:** `lz76_phrase_density · lz76_complexity_asymptotic · Lz76Summary`
- **Formula:** Density=c/N; asymptotic=c·log_K(N)/N. N is byte length, c phrase count, K declared alphabet size. Both dimensionless.
- **Example:** ABAB → c=3, N=4 → density 0.75; K=2 asymptotic score 1.5.
- **Limits:** K=2…256 must accommodate observed support. Asymptotic values can exceed one. Not an exact source entropy rate.

#### Linguistic complexity

**Status:** 🔬 Research. Compare observed substring diversity with an explicit finite maximum.

- **Next step:** Choose the literature variant, finite-length denominator, alphabet and empty conventions.
- **Plan section:** 11 · 10.4

#### Topological-entropy estimate

**Status:** 🔬 Research. Estimate pattern-growth behavior over a chosen length range.

- **Next step:** Choose fitting/range conventions and document why a finite string cannot determine the exact asymptotic quantity.
- **Plan section:** 11 · 10.5

#### Additional LZ76 normalizations

**Status:** 🔬 Research. Explore finite-maximum or shuffled-surrogate reference scales.

- **Next step:** Select a specific method; require explicit seed/RNG for stochastic references. Existing density/asymptotic APIs remain distinct.
- **Plan section:** 11 · 10.2 / 36

### Statistical complexity — details

#### Normalized JS statistical complexity

**Status:** ✅ Implemented. Combine byte-frequency diversity with departure from uniformity.

- **API:** `normalized_jensen_shannon_complexity · …_distribution`
- **Formula:** C=(H(P)/log₂K)·(J(P,U_K)/J_max(K)); U_K is uniform over K possible byte states. Dimensionless.
- **Example:** AAAB with K=2 → C≈0.127173; constant or full-alphabet uniform laws → zero.
- **Limits:** K is explicit. Operates on byte frequencies, not ordinal patterns or temporal organization.

#### Approximate & sample entropy

**Status:** 🔬 Research. Explore time-series regularity measures outside the current byte-frequency model.

- **Next step:** Decide numeric versus symbolic input domain, distance/tolerance and self-match conventions first.
- **Plan section:** 14 · 13.1–13.2

#### Permutation entropy

**Status:** 🔬 Research. Measure patterns of order in numeric observations.

- **Next step:** Set numeric-sequence scope, embedding and tie handling; do not infer ordinal semantics from arbitrary byte labels.
- **Plan section:** 14 · 13.3

### Transforms — details

#### Overlapping n-grams

**Status:** ✅ Implemented. Borrow every complete pattern of a positive byte length.

- **API:** `transforms::ngrams`
- **Formula:** Slide a length-n slice by one byte; no padding or wrapping.
- **Example:** ABCD, n=2 → AB, BC, CD.
- **Limits:** Borrowed zero-copy extraction; n=0 errors. Large n gives no complete windows.

#### Sliding windows

**Status:** ✅ Implemented. Compose existing metrics over byte windows with an explicit stride.

- **API:** `transforms::windows`
- **Formula:** Borrow complete width-w windows starting at 0,s,2s,…; w and stride s are positive byte counts.
- **Example:** ABCDE, width=3, step=2 → ABC, CDE.
- **Limits:** No partial tails. Window extraction is implemented; callers compose metrics through iteration.

#### Fixed blocks & remainder

**Status:** ✅ Implemented. Partition input into complete adjacent blocks and retain the unfinished tail.

- **API:** `transforms::blocks`
- **Formula:** Borrow non-overlapping blocks of positive width w; keep the original remainder separately.
- **Example:** ABCDE, width=2 → AB, CD; remainder E.
- **Limits:** No padding; remainder remains inspectable during mixed-direction traversal.

#### Public context extraction & counts

**Status:** ◐ Partial. Context counts already power conditional entropy internally; reusable public context APIs are missing.

- **Next step:** Expose a documented context/target transform and count representation; define boundaries and reuse.
- **Why:** Turns machinery already powering conditional entropy into a reusable public transform.
- **Plan section:** 6 · 5.5 / 15 · 14.4

### Compression — details

#### Compressor interface, length & ratio

**Status:** ✅ Implemented. Measure backend-specific encoded size and size relative to input.

- **API:** `Compressor · compressed_length · compression_ratio`
- **Formula:** C(x) is fresh complete stream bytes; ratio R=C(x)/|x| is dimensionless.
- **Example:** A literal encoder with one header byte gives C(AB)=3 bytes and R=3/2=1.5.
- **Limits:** Custom backends need no feature. Ratio errors on empty input; framing is retained. A compression proxy, not true K(x).

#### Optional zlib / DEFLATE

**Status:** ✅ Implemented. Use the supplied deterministic pure-Rust compression backend.

- **API:** `Zlib; feature compression-deflate`
- **Formula:** Encode a complete fresh zlib stream at fixed level 6; return its byte length.
- **Example:** The empty input encodes to 8 bytes with this fixed backend.
- **Limits:** Opt-in pinned miniz_oxide backend; core remains dependency-free by default. Short-stream overhead matters.

#### Ordered normalized compression distance

**Status:** ✅ Implemented. Compare separate and concatenated stream sizes with inspectable components.

- **API:** `normalized_compression_distance · compression_distance_components`
- **Formula:** NCD=[C(xy)−min(C(x),C(y))]/max(C(x),C(y)); dimensionless; xy is ordered raw concatenation.
- **Example:** Literal encoder with one header byte: C(AB)=C(CD)=3, C(ABCD)=5 → NCD=2/3.
- **Limits:** May be asymmetric, negative or above one. No general metric guarantee; symmetric variant is not implemented.

#### Additional compression backends

**Status:** ○ Planned. Compare results across optional zstd, LZ4 or Brotli engines.

- **Next step:** Define deterministic settings and feature boundaries; add independent stream checks and measurements.
- **Plan section:** 12 · 11.1

#### Symmetric NCD variant

**Status:** ○ Planned. Combine both concatenation orders with a declared convention.

- **Next step:** Choose averaging/min/max semantics explicitly; do not silently alter the ordered API.
- **Plan section:** 13 · 12.2

#### Calibrated compression proxies

**Status:** 🔬 Research. Explore overhead, dictionary effects and explicitly named complexity proxies.

- **Next step:** Study framing/context calibration before offering additional scalings; avoid implicit overhead subtraction.
- **Plan section:** 12 · 11.4–11.5

### Infrastructure & ecosystem — details

#### Incremental counts & streaming

**Status:** ○ Planned. Accumulate observations across chunks without retaining the whole sample.

- **Next step:** Start with checked count accumulation/merge; test chunk boundaries before adding streaming n-grams.
- **Plan section:** 22

#### Generic discrete symbols

**Status:** ○ Planned. Support characters, token IDs and other finite symbol types.

- **Next step:** Keep the optimized byte path; define generic counts and test their equivalence.
- **Plan section:** 23

#### Further performance optimization

**Status:** ○ Planned. Improve measured bottlenecks while retaining scalar reference behavior.

- **Next step:** Profile first; prioritize expensive diverse-input LZ parsing. SIMD/parallelism need workload evidence.
- **Plan section:** 21

#### Analysis context, batches & metadata

**Status:** ○ Planned. Reuse work across multi-metric profiles and batch/distance-matrix analysis.

- **Next step:** Design convenience APIs after lower-level contracts stabilize; keep each metric independently callable.
- **Plan section:** 16 / 17 / 27 / 30 · v0.8

#### CLI, Python, C ABI & WASM

**Status:** ○ Planned. Expose the Rust library through separate interfaces.

- **Next step:** Select a consumer layer after Rust contracts stabilize; isolate dependencies and preserve mathematical semantics.
- **Plan section:** 28–29

### Research backlog — details

#### Finite-sample entropy corrections

**Status:** 🔬 Research. Study source-entropy bias on short observations.

- **Next step:** Evaluate explicitly named Miller–Madow, Bayesian or other estimators against independent references.
- **Plan section:** 31 · 30.1

#### Further information & complexity families

**Status:** 🔬 Research. Cross entropy, Rényi/Tsallis divergences, transfer entropy, grammar complexity and related research.

- **Next step:** Select one mathematically justified quantity and supported input domain before implementation; the backlog is not an implementation commitment.
- **Plan section:** 32

## Known limits

- **Empirical quantities are not source guarantees.** Frequency-based metrics describe the
  observed law. LZ and compressor scores do not certify randomness or compute true
  Kolmogorov complexity.
- **Context support is only partial.** Order-based conditional entropy uses context counts
  internally; a general public context transform or conditional-distribution API is still
  missing.
- **Coverage has practical limits.** Linux x86-64 is the tested runtime baseline. Diverse-input
  LZ parsing remains quadratic; high-order profiles can be costly.

## Delivery and release readiness

Feature breadth and package publication are separate milestones.

**Established development coverage**

- [x] Rust 1.90, edition 2024; no unsafe code in the library.
- [x] Default and all-feature debug and release tests; Clippy, rustdoc and runnable examples.
- [x] Independent references, retained fuzz campaigns and measured performance evidence.
- [x] Isolated allocation checks, heap/RSS probes and package verification.
- [x] MIT-only license, mathematical conventions and support policy.

See the [validation workflow](../CONTRIBUTING.md) and [support boundaries](../docs/support.md).
Evidence is historical and scoped to the linked revisions and workloads; this page does not
show live CI status.

**Still needed before a formal release**

- [ ] Refresh the [historical readiness audit](releases/v0.1-readiness.md): joint laws and later
  breadth features are now implemented.
- [ ] Resolve foundation scope: probability-vector imports, public context APIs and generic
  counts versus a byte/count-only release.
- [ ] Finalize the release changelog and verify a clean release commit and its CI results.
- [ ] Authorize tagging and publishing separately. The [manifest](../Cargo.toml) still declares
  `publish = false`.

Windows/macOS runtime validation, broader platform support, a CLI and bindings remain future
work. Roadmap versions are planning labels, not shipped releases.

**Completed increments:** NCD · windows · fixed blocks · JS complexity · block entropy ·
conditional order · block profiles · joint laws and entropy · mutual information · LZ76
scales · surprisal · KL · Hellinger · PMI.

See also: [README](../README.md) · [project plan](../finite_sequence_information_complexity_project_plan.md)
· [mathematical conventions](mathematical-conventions.md).
