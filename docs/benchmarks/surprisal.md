# Self-information and surprisal: initial baseline

Measured 2026-12-02 on Linux x86-64 (kernel 6.8.0-149, glibc 2.35), Intel Core
i7-13700HX, Rust 1.90.0 (`1159e78c4`, LLVM 20.1.8), Criterion 0.7, optimized
bench profile, without custom RUSTFLAGS, CPU affinity or governor changes.
Other desktop processes were running at low load.

## Workloads and timing

Single-input shapes match the other byte benchmarks: constant zero bytes,
uniform `i mod 256`, skewed divisibility indicators for 100, or the top byte of
each xorshift64 state (seed `0x123456789abcdef0`, shifts 13/7/17). Inputs and
prebuilt laws are generated outside timing.

Forty byte-input cases cover every shape at N=16, 64, 256, 1024, 4096, 16384,
65536, 1048576, 10485760 and 104857600. Each counts the bytes into a
`Distribution` and then scores byte 0, so it measures the end-to-end cost from a
slice. Six reuse cases score one byte in a prebuilt law: a minority byte (skewed,
c/n near 0.01), the majority byte of the same law, an absent byte, the only byte
of a constant law, the majority byte of counts `[2^60-1, 1]`, and all 256 bytes
of the mixed law summed. Six scalar `self_information` cases use p = 1, 1/2,
0.1, `1-2^-53`, the subnormal `2^-1074` and 0. An empty-law error and a NaN
probability error complete the 54 latency cases.

Byte cases use flat sampling; other groups use Criterion's default selection.
All request ten samples, 100 ms warm-up and 500 ms measurement, extended for
slow calls. CSV selects fitted slope where available, otherwise mean, with 95%
confidence intervals. Throughput for byte cases is `N/2^20 * 10^9/t` MiB/s for
latency t nanoseconds; scalar and reuse rows leave it blank because they do not
scan input. Results describe this host, not a shared-runner performance gate.

## Memory

The calibrated [probe](large-input-memory.md) runs 153 fresh processes: three
repetitions of an input control, the byte path (count, then score all 256 bytes
by count and through `self_information` of the rounded probability) and reuse of
a prebuilt law (the same 512 scores), at four shapes and 16 B, 64 KiB, 10 MiB
and 100 MiB, plus three empty-input cases. `ngram_length=1` is an unused
placeholder; `support` is the observed byte support for metric rows. Operation
heap excludes the input buffer and, for reuse, the prebuilt law, which still
contributes to RSS. Input pages are written and read before the operation.

## Reproduce and inspect

```sh
python3 scripts/benchmark_surprisal.py
python3 scripts/measure_memory.py --surprisal
```

Run sequentially after validation. Parent commit: `fb804aa`; manifest SHA-256
values identify the measured working-tree sources. Archives normalize checkout
paths to `$REPO`.

- [Latency CSV](surprisal.csv) and [raw samples](surprisal-raw.tar.gz).
- [Memory CSV](surprisal-memory.csv) and [raw readings](surprisal-memory-raw.tar.gz).

## Results

Scalar calls, nanoseconds per call:

| Case | Latency ns |
| --- | ---: |
| `self_information(1)` | 3.212 |
| `self_information(0.5)` | 4.683 |
| `self_information(0.1)` | 4.739 |
| `self_information(1-2^-53)` | 3.803 |
| `self_information(2^-1074)` | 43.227 |
| `self_information(0)` | 1.387 |
| surprisal, minority byte | 16.464 |
| surprisal, majority byte | 5.262 |
| surprisal, absent byte | 1.418 |
| surprisal, certain byte | 0.878 |
| surprisal, `[2^60-1, 1]` majority | 3.212 |
| surprisal, all 256 bytes of the mixed law | 3913.692 |
| empty-law error | 1.115 |
| NaN probability error | 1.322 |

Byte-input path (count, then score one byte), microseconds:

| Bytes | Constant | Uniform | Skewed | Mixed |
| --- | ---: | ---: | ---: | ---: |
| 16 | 0.037 | 0.031 | 0.037 | 0.021 |
| 65,536 | 97.186 | 13.797 | 95.561 | 15.219 |
| 1,048,576 | 1578.070 | 190.338 | 1539.336 | 241.797 |
| 104,857,600 | 156945.827 | 20102.271 | 156458.868 | 25747.195 |

Scoring is constant time: the byte path is entirely histogram counting, about
5 GiB/s for uniform and 3.9 GiB/s for mixed bytes but about 640 MiB/s when one
byte value dominates (constant and skewed), as for the other single-byte
metrics. Reuse a `Distribution` to score many bytes. Early returns make absent,
certain and empty cases cheapest. The subnormal `self_information` case reflects
the platform logarithm's slow path. A minority-byte surprisal (16 ns) measured
about twice `self_information` of the same rounded probability (about 8 ns in a
separate check); the cause in the shared count kernel was not investigated and
does not affect O(1) cost or accuracy.

All 153 memory runs, in all three repetitions, reported **zero operation heap
bytes and zero allocation calls**, for byte, reuse, empty and control operations.
At 100 MiB, metric operations had RSS 104,256–104,640 KiB and input controls
103,872–104,640 KiB: the resident input dominates and scoring adds no measurable
RSS. Below 64 KiB, RSS was 2,112–2,688 KiB for every operation. Isolated
debug/release allocation tests separately check both functions, empty laws and
invalid probabilities.
