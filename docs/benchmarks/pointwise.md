# Pointwise mutual information: initial baseline

Measured 2026-12-03 on Linux x86-64 (kernel 6.8.0-149, glibc 2.35), Intel Core
i7-13700HX, Rust 1.90.0 (`1159e78c4`, LLVM 20.1.8), Criterion 0.7, optimized
bench profile, without custom RUSTFLAGS, CPU affinity or governor changes.
Other desktop processes were running at low load (load average about 1.0–1.1).
This establishes an initial baseline; it does not claim an optimization.

## Workloads and timing

The shared [paired-input generator](joint.md) creates two N-byte slices:
constant (0,0), cycling `(i mod 256, floor(i/256) mod 256)`, skewed
divisibility indicators for 100/127, or the top two bytes of xorshift64 (seed
0x123456789abcdef0, shifts 13/7/17). Generation is outside timing. Every query
is the first aligned pair `(x[0], y[0])`, which is always observed.

Forty byte API cases use all four shapes at N=16, 64, 256, 1024, 4096, 16384,
65536, 1048576, 10485760 and 104857600; each builds the joint law, answers one
query and drops the table. Four reuse cases query prebuilt 64 KiB laws. Four
more reuse cases cover a pair whose bytes never co-occur (`-inf`), the
near-independent law `[[k+1, k], [k+2, k+1]]` with `k = 2^16` (N=262148), a
diagonal 64 KiB law with 256 observed pairs, and an `UnobservedSymbol` query
on the skewed law. Empty and unequal-length byte calls complete the **50
latency cases**.

Byte cases use flat sampling; other groups use Criterion's default selection.
All request ten samples, 100 ms warm-up and 500 ms measurement, extended for
slow cases. CSV uses fitted slopes when available, otherwise means, with 95%
confidence intervals. Throughput counts both slices:
`2N/2^20 * 10^9/latency_ns` MiB/s. Reuse and edge rows have no throughput
because they do not scan the input slices.

## Results

Reusable laws, one query, nanoseconds:

| Law (observed pairs) | Result | Latency ns |
| --- | --- | ---: |
| constant 64 KiB (1) | 0 | 176.515 |
| skewed 64 KiB (4) | interior | 211.835 |
| absent pair, 8 observations (2) | `-inf` | 184.515 |
| unobserved byte, skewed 64 KiB (4) | error | 196.854 |
| near-independent, N=262148 (4) | about `8.4e-11` | 202.820 |
| diagonal 64 KiB (256) | 8 | 1163.686 |
| mixed 64 KiB (41,302) | interior | 220018.356 |
| cycling 64 KiB (65,536) | 0 | 267686.250 |

Byte-input path (count, query, drop), microseconds:

| Bytes per input | Constant | Cycling | Skewed | Mixed |
| --- | ---: | ---: | ---: | ---: |
| 16 | 0.225 | 0.493 | 0.261 | 0.516 |
| 65,536 | 119.530 | 4659.136 | 132.457 | 5090.187 |
| 1,048,576 | 1914.017 | 53980.672 | 2109.725 | 71701.707 |
| 104,857,600 | 195327.488 | 5274249.957 | 214402.960 | 6900226.170 |

At 100 MiB per input the combined throughput is 1024, 38, 933 and 29 MiB/s for
constant, cycling, skewed and mixed inputs, matching the aligned
conditional-entropy byte baseline on the same workloads (201, 5192, 220 and
6883 ms): building the sparse joint table dominates, and diverse inputs pay
for up to 65,536 tree entries. Empty and unequal-length calls took 8.983 and
7.499 ns.

A reused query derives both marginal histograms by visiting every observed
pair, so its cost grows with support: about 180–210 ns for a handful of pairs,
1.2 µs for 256 and 220–270 µs for the full 41,302–65,536-pair tables, where
these two scans dominate the `O(log s)` lookup and the logarithm. The tiny
near-independent value costs no more than an ordinary one. Reuse excludes
construction and must not be described as the time to analyze new input.
Callers querying many pairs of one large law pay the marginal scans each time;
no cached-marginal API is provided.

## Heap and process memory

The calibrated [probe](large-input-memory.md) recorded **153 fresh-process
readings**: four shapes at N=16, 65536, 10 MiB and 100 MiB, plus one empty case;
three operations per case and three repetitions. Operations are paired-input
controls, byte API evaluation of the first pair, and reuse after prebuilding the
law (outside the measured scope).

All reused queries, all controls and the empty byte call reported **zero
operation heap bytes and zero allocation calls**. Nonempty byte calls allocate
only the joint BTreeMap: at 100 MiB per slice the requested peak was 128 bytes /
1 allocation for constant and skewed shapes, 1,508,288 bytes / 10,699
allocations for cycling and 1,221,280 bytes / 8,768 allocations for mixed,
identical to the mutual-information and conditional-entropy byte paths. These
tree-layout observations depend on this toolchain and workload.

At 100 MiB per slice, byte and reuse RSS ranged from 206,784 to 208,512 KiB and
paired-input controls from 206,592 to 206,976 KiB; at 10 MiB, 22,464–24,192 KiB
against 22,272–22,656 KiB. RSS includes both resident inputs, runtime, stack and
allocator state; reuse also retains the prebuilt table. CSV `support` is the
number of observed pairs for reuse and zero (unreported) for byte calls and
controls; `ngram_length` is unused. Isolated debug/release allocation tests
check reuse, empty inputs and length errors separately from timing.

## Reproduction and retained evidence

```sh
python3 scripts/benchmark_pointwise.py
python3 scripts/measure_memory.py --pointwise
cargo test --locked --release --test allocations
```

Timing and memory ran sequentially after the fuzz campaign, without concurrent
project tests, fuzzing or other benchmarks. Parent commit: `f9408eb`; manifest
SHA-256 values identify the measured working-tree sources. Afterwards only
documentation changed (this page's source and a module comment in
`src/lib.rs`). Archives normalize checkout paths to `$REPO`.

- [Latency CSV](pointwise.csv) and [raw Criterion record](pointwise-raw.tar.gz):
  50 estimates, samples, logs and host/toolchain manifest.
- [Memory CSV](pointwise-memory.csv) and [raw memory record](pointwise-memory-raw.tar.gz):
  153 readings with commands, source hashes and host/toolchain metadata.

CI compiles the benchmark and checks the probe; shared-runner timing is not a
performance gate. Measurements supplement, but do not establish, mathematical
correctness.
