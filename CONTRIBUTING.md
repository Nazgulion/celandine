# Development and validation workflow

This is the project's standing workflow until explicitly changed. The
[project plan](finite_sequence_information_complexity_project_plan.md) remains
the authoritative specification. Work within the currently authorized milestone;
the roadmap does not authorize implementing later metrics automatically.

## Explore results

Run the small library examples:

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
cargo run --locked --example conditional_pair
cargo run --locked --example surprisal
cargo run --locked --example total_variation
cargo run --locked --example jensen_shannon
cargo run --locked --example kl
cargo run --locked --example hellinger
cargo run --locked --example pointwise
cargo run --locked --example subword
cargo run --locked --example lz76
cargo run --locked --example lz76_normalized
cargo run --locked --features compression-deflate --example compression
```

Edit the byte samples in `examples/shannon.rs`, `examples/hartley.rs`,
`examples/renyi.rs`, `examples/collision.rs`, `examples/min_entropy.rs`,
`examples/tsallis.rs`, `examples/ngrams.rs`, `examples/total_variation.rs`,
`examples/jensen_shannon.rs`, `examples/subword.rs`, or `examples/lz76.rs` and rerun to inspect other inputs.
The subword example counts distinct blocks and shows lazy profiles; LZ76 explains
exhaustive production counts and overlapping copies.
The entropy comparison examples reuse one histogram per sample; Rényi and
Tsallis also let you change the orders. The n-gram example lets you change the
block length and reuses its count table to show probabilities. The Shannon
example compares bits, nats, and decimal information units per symbol. The
total variation example compares byte compositions and explains empty errors.
Output appears immediately in the terminal. There is no file watcher or live
interface; each run computes the current samples once. Display formatting is
only for readability: the entropy calculation operates on the original bytes.

Maintain small runnable examples as functionality is added. Examples should use
the public library API, identify units, and make representative results easy to
inspect. Keep them separate from core algorithms. Manual output inspection
complements automated verification; plausible-looking numbers are not evidence
of mathematical correctness.

## Check each implementation iteration

From the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked
cargo test --locked --all-features
python3 scripts/reference_shannon.py --check
python3 scripts/reference_shannon_base.py --check
python3 scripts/reference_hartley.py --check
python3 scripts/reference_renyi.py --check
python3 scripts/reference_collision.py --check
python3 scripts/reference_min_entropy.py --check
python3 scripts/reference_tsallis.py --check
python3 scripts/reference_ngrams.py --check
python3 scripts/reference_windows.py --check
python3 scripts/reference_blocks.py --check
python3 scripts/reference_statistical_complexity.py --check
python3 scripts/reference_block_entropy.py --check
python3 scripts/reference_conditional_order.py --check
python3 scripts/reference_block_profile.py --check
python3 scripts/reference_joint.py --check
python3 scripts/reference_mutual.py --check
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
```

Test default and all-feature builds in debug and release. Default consumers must
retain an empty runtime dependency tree (`cargo tree --locked --edges normal
--no-default-features`). CI runs top-level examples with all features enabled;
optional examples and benches declare `required-features` in Cargo.toml.
The compression reference checker decodes live counted streams with Python C-zlib;
its oracle checks format validity and reported lengths rather than requiring
unrelated encoders to choose identical streams. This complements stored fixtures
for the mathematical metrics.

`cargo test` checks canonical results, mathematical properties, independent
reference fixtures, documentation examples, and the isolated allocation test.
Clippy also checks runnable examples and benchmarks. Run any added or modified
example explicitly, since compiling an example does not check its output:

```sh
cargo run --locked --example shannon
```

For documentation changes, check relevant examples and build the API docs:

```sh
RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps
RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps --all-features
```

Scope checks to the change: prose-only edits do not require new mathematical
tests or a fresh performance baseline. Report what was checked and any failures
or checks that could not run.

## Dedicated fuzz testing

Follow [the fuzzing workflow](docs/fuzzing.md) when changing covered public APIs.
Replay committed seeds and check the separate harness on the supported compiler:

```sh
python3 scripts/fuzz_seeds.py --check
cargo fmt --manifest-path fuzz/Cargo.toml -- --check
cargo clippy --manifest-path fuzz/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path fuzz/Cargo.toml --locked --lib
```

After installing the pinned fuzz tools documented there, run
`python3 scripts/fuzz_campaign.py --runs 100000` for byte entropy, count imports
with entropy parameters, n-gram operations, total variation/Jensen–Shannon/KL/Hellinger
comparisons, pointwise mutual information queries, bounded subword profiles, and LZ76 counts. Record the seed, limits, toolchain,
and results. Preserve/minimize failures and add normal independently justified
regression tests for defects. Fuzzing supplements numerical references and does
not replace performance measurements.

## Continuous integration

[CI](.github/workflows/ci.yml) runs the validation workflow automatically on
pushes and pull requests. It also supports a manual run from the repository's
Actions tab after the workflow reaches the default branch. This makes failures
visible without relying on contributors to remember each local command.

The initial job uses Ubuntu 24.04, Rust 1.90.0 with rustfmt and Clippy, and Python
3.12. It validates the supported Rust 1.90 minimum and Linux x86-64 runtime
baseline. See the [support policy](docs/support.md) for compatibility commitments
and the limits of additional compile-only platform checks.
The checkout and Python setup actions are pinned to release commit hashes.

It checks formatting and all-target lints, builds the library, runs debug and
release tests (including doctests, properties, and isolated allocation checks),
verifies independent fixtures, builds documentation with warnings treated as
errors, runs examples, and compiles the benchmark harnesses. For example, a
change that makes `H_2(AAAB)` disagree with its reference fails the test step and
marks the CI run as failed. Future `scripts/reference_*.py` scripts and top-level
`examples/*.rs` examples are picked up automatically. Keep these conventions when
adding a metric; new benchmark targets must also be declared in `Cargo.toml`.

Benchmark timing remains a separate measured workflow: shared runner load makes
CI timings unsuitable as stable performance baselines. Continue running the
relevant benchmarks locally when algorithms change. A passing CI run also does
not replace the mathematical review required by the project plan.

The workflow needs no project secrets and has read-only repository permissions.
The stable job also checks fuzz-harness formatting/lints and replays its seeds.
A separate pinned nightly job runs 10,000 ASan fuzz executions per target and
retains campaign logs, corpora, and failure artifacts for 14 days.
It reports check results; making them mandatory for merging requires a separate
repository ruleset or branch-protection setting. That setting is not changed by
adding the workflow. Inspect failed steps in the Actions tab and reproduce them
with the commands above; use `cargo bench --locked --no-run` to reproduce the
benchmark compilation check.

## Requirements for new functionality

For each new mathematical function, include:

- A short explanation following the educational documentation standard below.
- A precise definition, authoritative reference, units, input domain, output
  range, assumptions, and distinction between exact quantity and estimator.
- Explicit edge cases, validation behavior, numerical tolerance, and complexity.
- Hand-verifiable examples with independently derived expected answers.
- Property tests for applicable mathematical invariants, using reproducible
  seeds and retaining regression cases.
- Independent reference calculations; extend the fixture-generation/check
  workflow and document the commands for new metrics.
- A runnable public-API example with representative inputs and explained results.
- Benchmarks, and allocation checks where relevant to the function's contract.
- API documentation and a changelog entry.

When manual experimentation reveals a defect, add a regression test that fails
before the fix, then verify it passes afterward. Expected values must come from
the definition or an independent calculation, not be copied from the function
being tested. Do not add tests that merely restate implementation details.

## Educational documentation standard

Every implemented and future public concept must have a concise explanation
of what it does and why a reader would use it. Keep this beside its API/metric
documentation, and link it from the README's implemented-feature overview.
Follow the project plan's full documentation structure, adding these elements:

- **Definition:** one or two plain-language sentences describing the quantity
  or component before introducing specialist terminology.
- **Short history:** for named measures or algorithms, two or three sentences
  with the relevant author, date, original problem or contribution, and a
  primary/authoritative citation. For basic infrastructure, explain its
  statistical background or design rationale; do not invent an origin story.
- **Why it matters:** the concrete distinction it reveals or capability it
  enables, with the assumptions needed for that claim.
- **Formula explained:** define every symbol, index, operation, parameter, and
  unit needed to read the formula; explain in words what the calculation does.
  If there is no meaningful formula, describe the operation and invariants.
- **Worked example:** show a tiny input, intermediate counts/probabilities or
  other relevant steps, the result, and its interpretation. Use independently
  verified values consistent with the tests.
- **Limits:** distinguish what is measured from what cannot be inferred, and
  retain the existing edge-case, numerical, complexity, and reference sections.

Use the Shannon, Hartley, Rényi, collision, min-entropy, Tsallis, and distribution
pages as examples. Reuse the metric text in rustdoc where practical to avoid
divergent explanations. Add a brief plain-language introduction and formula legend to runnable examples so terminal
output is understandable on its own. Keep full history and references in the
documentation. Update explanations when behavior changes; this requirement
applies until the user explicitly changes it.

## Measure algorithm and performance changes

For the current entropy, n-gram, distance, subword, and LZ76 implementations:

```sh
cargo bench --locked --bench shannon
cargo bench --locked --bench shannon_base
cargo bench --locked --bench hartley
cargo bench --locked --bench renyi
cargo bench --locked --bench collision
cargo bench --locked --bench min_entropy
cargo bench --locked --bench tsallis
cargo bench --locked --bench ngrams
cargo bench --locked --bench total_variation
cargo bench --locked --bench jensen_shannon
cargo bench --locked --bench subword
cargo bench --locked --bench lz76
cargo bench --locked --bench lz76_normalized
cargo bench --locked --features compression-deflate --bench compression
cargo test --locked --release --test allocations
```

Run relevant benchmarks when adding a metric or changing an algorithm, its data
representation, or performance-sensitive code. Establish a baseline before
optimizing, record machine/toolchain details and measurement settings, and
compare the same workloads. Preserve baseline results; record new measurements
separately when evaluating changes. Follow the
[Shannon benchmark methodology](docs/benchmarks.md),
[Hartley baseline](docs/benchmarks/hartley.md),
[Rényi baseline](docs/benchmarks/renyi.md),
[collision baseline](docs/benchmarks/collision.md),
[min-entropy baseline](docs/benchmarks/min_entropy.md),
[Tsallis baseline](docs/benchmarks/tsallis.md),
[n-gram baseline](docs/benchmarks/ngrams.md),
[Shannon explicit-base baseline](docs/benchmarks/shannon_base.md),
[total variation baseline](docs/benchmarks/total_variation.md),
[Jensen–Shannon baseline](docs/benchmarks/jensen_shannon.md),
[subword baseline](docs/benchmarks/subword.md), and
[LZ76 baseline](docs/benchmarks/lz76.md).

Performance measurements do not establish mathematical correctness. Continue
to run correctness tests and check allocation promises. Example and prose-only
changes do not require repeating unchanged benchmarks.

For the large-input tier and independent peak-memory measurements, follow
[the workload and measurement definitions](docs/benchmarks/large-input-memory.md):

```sh
python3 scripts/benchmark_large_inputs.py
python3 scripts/measure_memory.py
```

Run these sequentially, preserve each generated result directory, and record
toolchain/host details. The first measures 10/100 MiB entropy latency; the second
measures requested operation heap and fresh-process RSS separately. CI runs only
`python3 scripts/measure_memory.py --smoke --repetitions 1` to verify the instrument
and workflow without treating shared-runner timing or RSS as a performance gate.

For optional zlib latency and heap/RSS measurements run, sequentially:

```sh
python3 scripts/benchmark_compression.py
python3 scripts/measure_memory.py --compression
```

See the [compression baseline](docs/benchmarks/compression.md). The compression
example explains byte units, the ratio formula, short-input expansion, and empty
input errors. The separate fuzz workspace enables the optional backend explicitly;
its dependency choices do not enable it for ordinary library consumers.

## Ordered normalized compression distance

Run `cargo run --locked --features compression-deflate --example ncd` and
`python3 scripts/reference_ncd.py --check`. The checker verifies 542 exact-rational
component triples plus 14 live zlib pairs through an independent C-zlib decoder.
Byte-pair tests cover raw order, empty inputs, backend errors, and buffer boundaries;
allocation checks cover concatenation and allocation-free component normalization.
Run `python3 scripts/fuzz_campaign.py --target ncd --runs 100000`, then measure
`python3 scripts/benchmark_ncd.py` and `python3 scripts/measure_memory.py --ncd`
sequentially. See [NCD performance](docs/benchmarks/ncd.md).

Run `python3 scripts/test_measure_memory.py` when changing the measurement
workflow. Its regression test protects historical workload definitions from
accidentally acquiring the NCD-specific paired control. CI runs it too.

## Sliding windows

Run `cargo run --locked --example windows` and
`python3 scripts/reference_windows.py --check`. The independent oracle enumerates
1,728 input/width/stride combinations; stateful tests mix front/back operations
and skips, including maximum machine integers. Retain the regression for fused
iteration and bounded extreme skips on Rust 1.90. Allocation checks cover valid
and invalid construction, traversal, clones and direct access.

Run `python3 scripts/fuzz_campaign.py --target windows --runs 100000`, then
`python3 scripts/benchmark_windows.py` and
`python3 scripts/measure_memory.py --windows` sequentially. See
[window performance](docs/benchmarks/windows.md) and
[fuzz evidence](docs/fuzzing/windows.md). Run the memory-workload regression check
when editing measurement scripts; historical operation sets must remain intact.

## Fixed blocks

Run `cargo run --locked --example blocks` and
`python3 scripts/reference_blocks.py --check`. The independent Python oracle
accumulates bytes into complete groups and preserves the unfinished tail (325
cases). Normal tests cover reconstruction, borrowing, tail stability, errors and
mixed iterator operations, including maximum skips. Run the allocation executable
in debug/release and `python3 scripts/fuzz_campaign.py --target blocks --runs 100000`.
Then measure `python3 scripts/benchmark_blocks.py` and
`python3 scripts/measure_memory.py --blocks` sequentially. See
[performance](docs/benchmarks/blocks.md) and [fuzz evidence](docs/fuzzing/blocks.md).

## Normalized Jensen–Shannon statistical complexity

Run `cargo run --locked --example statistical_complexity` and
`python3 scripts/reference_statistical_complexity.py --check`. The 853 fixtures
use 160-digit direct entropy mixtures, with relative checks on tiny nonzero
values. Preserve the near-certainty regression and explicit alphabet semantics.
Run `python3 scripts/fuzz_campaign.py --target statistical_complexity --runs 100000`,
then `python3 scripts/benchmark_statistical_complexity.py` and
`python3 scripts/measure_memory.py --statistical-complexity` sequentially.
See [references](docs/references/statistical_complexity.md),
[fuzzing](docs/fuzzing/statistical_complexity.md), and
[performance](docs/benchmarks/statistical_complexity.md).

## Block entropy

Run `cargo run --locked --example block_entropy` and
`python3 scripts/reference_block_entropy.py --check`. The 1,254 fixtures use
sorted blocks, run-length counts and 100-digit Decimal logarithms. Tests cover
finite boundaries, overlap, units, empty states, large support, rare transitions,
byte/reuse agreement, reversal and bijective byte renaming. Run the isolated
allocation executable and `python3 scripts/fuzz_campaign.py --target block_entropy --runs 100000`.
Then run `python3 scripts/benchmark_block_entropy.py` and
`python3 scripts/measure_memory.py --block-entropy` sequentially. See
[references](docs/references/block_entropy.md), [fuzzing](docs/fuzzing/block_entropy.md),
and [performance](docs/benchmarks/block_entropy.md).

## Conditional entropy by order

Run `cargo run --locked --example conditional_order` and
`python3 scripts/reference_conditional_order.py --check`. The 2,419 fixtures
compute a matched-sample chain rule with 100-digit Decimal arithmetic. Normal
tests cover boundaries, weights, all 256 successors, rare transitions, order
zero, maximum orders, target-entropy bounds, byte renaming and reuse.
Run isolated allocation checks and
`python3 scripts/fuzz_campaign.py --target conditional_order --runs 100000`.
Then measure `python3 scripts/benchmark_conditional_order.py` and
`python3 scripts/measure_memory.py --conditional-order` sequentially. See
[references](docs/references/conditional_order.md),
[fuzz evidence](docs/fuzzing/conditional_order.md), and
[performance](docs/benchmarks/conditional_order.md).

## Block-entropy profiles

Run `cargo run --locked --example block_profile` and
`python3 scripts/reference_block_profile.py --check`. The 1,831 profiles use
100-digit independent block entropies and explicit caps. Normal tests check
limits, scalar agreement and mixed front/back/skip/clone/count/last operations;
allocation checks ensure discarded orders are not evaluated. Run
`python3 scripts/fuzz_campaign.py --target block_profile --runs 100000`, then
`python3 scripts/benchmark_block_profile.py` and
`python3 scripts/measure_memory.py --block-profile` sequentially. Full-profile
workloads stay short; large inputs use bounded prefixes or selected entries.
See [references](docs/references/block_profile.md),
[fuzzing](docs/fuzzing/block_profile.md), and [performance](docs/benchmarks/block_profile.md).

## Joint distributions and entropy

Run `cargo run --locked --example joint` and `python3 scripts/reference_joint.py --check`.
The 1,387 independent fixtures verify aligned counts, boundaries and 100-digit
joint entropy. Normal tests add both marginals, all 65,536 pairs, rare events,
identities, permutations, scaling and byte/reuse bit agreement. Preserve empty
and error allocation checks plus allocation-free queries, marginals and reuse.
Run `python3 scripts/fuzz_campaign.py --target joint --runs 100000`, then
`python3 scripts/benchmark_joint.py` and `python3 scripts/measure_memory.py --joint`
sequentially. See [verification](docs/references/joint.md),
[fuzzing](docs/fuzzing/joint.md) and [performance](docs/benchmarks/joint.md).

## Mutual information

Run `cargo run --locked --example mutual` and `python3 scripts/reference_mutual.py --check`.
The 1,389 fixtures use independent high-precision entropy differences; tiny
nonzero results receive relative checks. Preserve exact independence, marginal
bounds, diagonal identity, count-product precision and allocation-free reuse.
Run `python3 scripts/fuzz_campaign.py --target mutual --runs 100000`, then
`python3 scripts/benchmark_mutual.py` and `python3 scripts/measure_memory.py --mutual`
sequentially. The memory-workload regression must protect the existing joint
case list. See [verification](docs/references/mutual.md),
[fuzzing](docs/fuzzing/mutual.md) and [performance](docs/benchmarks/mutual.md).

## Explicit LZ76 normalization

Run `cargo run --locked --example lz76_normalized` and
`python3 scripts/reference_lz76_normalized.py --check`. The 7,224 cases combine
independent substring-novelty parsing with 100-digit rescaling. Preserve declared
alphabet validation, finite values above one, empty/singleton conventions,
label invariance and bitwise scalar/summary agreement. Check allocations for
construction, cached queries and invalid domains. Run
`python3 scripts/fuzz_campaign.py --target lz76_normalized --runs 100000`, then
`python3 scripts/benchmark_lz76_normalized.py` and
`python3 scripts/measure_memory.py --lz76-normalized` sequentially. Diverse
inputs are bounded at 64 KiB; periodic workloads extend to 100 MiB. Reuse timings
exclude construction and must not claim input throughput. See
[verification](docs/references/lz76_normalized.md),
[fuzzing](docs/fuzzing/lz76_normalized.md), and
[performance](docs/benchmarks/lz76_normalized.md).

## Aligned-pair conditional entropy

Run `cargo run --locked --example conditional_pair` and
`python3 scripts/reference_conditional_pair.py --check`. The 1,397 fixtures use
100-digit H(X,Y)-H(Y), independently of the direct conditional-count evaluator.
Preserve direction, weighted groups, positive deterministic zeros, rare-context
relative checks, chain rules, and first-order matched-observation agreement.
Check allocation-free reuse and empty/error byte calls. Run
`python3 scripts/fuzz_campaign.py --target conditional_pair --runs 100000`, then
`python3 scripts/benchmark_conditional_pair.py` and
`python3 scripts/measure_memory.py --conditional-pair` sequentially. Historical
mutual and normalized-LZ76 workloads must remain intact. See
[verification](docs/references/conditional_pair.md),
[fuzzing](docs/fuzzing/conditional_pair.md), and
[performance](docs/benchmarks/conditional_pair.md).

## Self-information and surprisal

Run `cargo run --locked --example surprisal` and
`python3 scripts/reference_surprisal.py --check`. The 3,101 fixtures evaluate
`log2(1/p)` and `log2(n/c)` from exact rationals with 100-digit Decimal
logarithms, including every power of two down to 2^-1074, values just below one,
invalid probabilities and extreme count imbalance. Preserve rejection without
clamping, `-0.0` as zero, positive zero at certainty, `+inf` for impossible or
unobserved outcomes and the exact-complement path for majority counts. Retain the
Shannon-mean, monotonicity, dyadic and additivity properties and allocation-free
checks. Run `python3 scripts/fuzz_campaign.py --target surprisal --runs 100000`,
then `python3 scripts/benchmark_surprisal.py` and
`python3 scripts/measure_memory.py --surprisal` sequentially. Historical
conditional-pair and mutual workloads must remain intact. See
[verification](docs/references/surprisal.md), [fuzzing](docs/fuzzing/surprisal.md),
and [performance](docs/benchmarks/surprisal.md).

## Kullback–Leibler divergence

Run `cargo run --locked --example kl` and `python3 scripts/reference_kl.py --check`.
The 1,263 fixtures evaluate `sum p_i*ln(p_i/q_i)/ln 2` directly from exact
rationals with 160-digit Decimal logarithms, including empty-before-infinity
errors, zero-P bytes, missing bytes, unit count gaps near 2^62, proportional laws
of different sizes and `2^64-1` totals. Preserve the argument order (reference
law P first), `+inf` exactly when Q misses an observed byte, positive zero
exactly for equal laws, no smoothing and the nonnegative count-product terms.
Retain the Gibbs, cross-entropy, scaling, permutation, Pinsker and
Jensen–Shannon properties and allocation-free checks. Run
`python3 scripts/fuzz_campaign.py --target kl --runs 100000`, then
`python3 scripts/benchmark_kl.py` and `python3 scripts/measure_memory.py --kl`
sequentially. Historical surprisal and conditional-pair workloads must remain
intact. See [verification](docs/references/kl.md), [fuzzing](docs/fuzzing/kl.md),
and [performance](docs/benchmarks/kl.md).

## Hellinger distance

Run `cargo run --locked --example hellinger` and
`python3 scripts/reference_hellinger.py --check`. The 1,302 fixtures evaluate
`sqrt(sum (sqrt p_i - sqrt q_i)^2 / 2)` directly from exact rationals with
160-digit Decimal square roots, cross-checked against `1 - BC` and the total
variation sandwich, including disjoint and nested supports, unit count gaps
near 2^62, `H^2` straddling 1/2, a shared observation beside otherwise disjoint mass, sample sizes
that differ and `2^64-1` totals. Preserve the `1/sqrt 2` normalization, bitwise
symmetry, positive zero exactly for equal laws, exactly one for disjoint
supports, results within `[0, 1]` without clamping, the quotient terms from
exact count differences and the `sqrt(1 - BC)` branch for `H^2 > 1/2`. Retain the triangle, Bhattacharyya, TV-sandwich, KL-bound, scaling
and permutation properties and allocation-free checks. Run
`python3 scripts/fuzz_campaign.py --target hellinger --runs 100000`, then
`python3 scripts/benchmark_hellinger.py` and
`python3 scripts/measure_memory.py --hellinger` sequentially. Historical KL and
surprisal workloads must remain intact. See
[verification](docs/references/hellinger.md), [fuzzing](docs/fuzzing/hellinger.md),
and [performance](docs/benchmarks/hellinger.md).

## Pointwise mutual information

Run `cargo run --locked --example pointwise` and
`python3 scripts/reference_pointwise.py --check`. The 1,539 fixtures evaluate
`log2(c*N/(c_x*c_y))` from exact reduced rationals with 120-digit Decimal
logarithms, including every error class and its precedence (unpaired tails,
empty laws, bytes absent from either coordinate), `-inf` for absent pairs,
exact product laws, powers of two down to `-16`, pairs at the upper bound and
near-independent laws with `ad - bc = +/-1` up to `k = 2^19`. Preserve the query
orientation (`a` in the first input, `b` in the second), error order
`LengthMismatch`, `EmptyDistribution`, `UnobservedSymbol`, positive zero exactly
for `c*N = c_x*c_y`, `-inf` only when both bytes occur, no smoothing or
normalization, and the exact `u128` products with `ln_1p` of their integer
difference near one. Retain the mutual-information mean, upper-bound, swap,
relabeling, scaling and product-law properties, the private kernel test and
allocation-free reuse. Run
`python3 scripts/fuzz_campaign.py --target pointwise --runs 100000`, then
`python3 scripts/benchmark_pointwise.py` and
`python3 scripts/measure_memory.py --pointwise` sequentially. Historical
Hellinger, mutual, joint and conditional-pair workloads must remain intact. See
[verification](docs/references/pointwise.md), [fuzzing](docs/fuzzing/pointwise.md),
and [performance](docs/benchmarks/pointwise.md).
