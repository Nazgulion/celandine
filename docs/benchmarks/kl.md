# Kullback–Leibler divergence: initial baseline

Measured 2026-12-03 on Linux x86-64 (kernel 6.8.0-149, glibc 2.35), Intel Core
i7-13700HX, Rust 1.90.0 (`1159e78c4`, LLVM 20.1.8), Criterion 0.7, optimized
bench profile, without custom RUSTFLAGS, CPU affinity or governor changes.
Other desktop processes were running at low load (load average about 1.1–1.5).

## Workloads and timing

Paired shapes match the total variation and Jensen–Shannon benchmarks, with the
left buffer as `P` (first argument) and the right as `Q` (second): `equal` is
two zero-filled buffers (D = 0); `disjoint` is zeros against ones (`+inf`);
`skewed` has ones every 100 positions in `P` and every two in `Q` (finite);
`mixed` uses independent xorshift64 streams (shifts 13/7/17, seeds
`0x123456789abcdef0` and `0xfedcba9876543210`, high byte of each state). Mixed
inputs up to 1024 bytes are infinite because `P` contains bytes `Q` lacks;
from 4096 bytes both cover all 256 values and the result is finite.

Forty byte-input cases cover every shape at 16, 64, 256, 1024, 4096, 16384,
65536, 1048576, 10485760 and 104857600 bytes per input; each counts both inputs
and evaluates the divergence. Six reuse cases evaluate prebuilt laws: the four
64 KiB shapes, counts `(2^64-2, 1)` against `(2^64-3, 2)` (`tiny_difference`)
and a full uniform table against one missing only byte 255
(`missing_last_byte`, so 255 terms precede the infinity). An empty-input error
completes the 47 latency cases. Inputs and prebuilt laws are built outside
timing.

Byte cases use flat sampling; other groups use Criterion's default selection.
All request ten samples, 100 ms warm-up and 500 ms measurement, extended for
slow calls. CSV selects fitted slope where available, otherwise mean, with 95%
confidence intervals. Throughput counts both inputs:
`2N/2^20 * 10^9/t` MiB/s for N bytes per input and latency t nanoseconds;
reuse rows leave it blank. Results describe this host, not a CI gate.

## Memory

The calibrated [probe](large-input-memory.md) runs 153 fresh processes: three
repetitions of an input control, the byte path and reuse of prebuilt laws, at
four shapes and 16 B, 64 KiB, 10 MiB and 100 MiB, plus three empty-input cases.
Both KL operations compare `P = data` with the overlapping view `Q = data[1..]`
of one resident buffer in both directions, so one direction may be infinite at
small sizes; empty input exercises the error path. `ngram_length=1` is an unused
placeholder; `support` is the support of `P`. Operation heap excludes the input
buffer and, for reuse, the prebuilt laws, which still contribute to RSS.

## Reproduce and inspect

```sh
python3 scripts/benchmark_kl.py
python3 scripts/measure_memory.py --kl
```

Run sequentially after validation. Parent commit: `dfd56dc`; manifest SHA-256
values identify the measured working-tree sources. After measurement only
comments changed: crate-level documentation in `src/lib.rs` and one benchmark
comment in `benches/kl.rs`. Archives normalize
checkout paths to `$REPO`.

- [Latency CSV](kl.csv) and [raw samples](kl-raw.tar.gz).
- [Memory CSV](kl-memory.csv) and [raw readings](kl-memory-raw.tar.gz).

## Results

Reusable laws, nanoseconds per call:

| Case | Result | Latency ns |
| --- | --- | ---: |
| equal (one byte value) | 0 | 66.786 |
| disjoint | `+inf` | 1.644 |
| skewed (two byte values) | finite | 92.078 |
| mixed (256 byte values) | finite | 5574.803 |
| `(2^64-2, 1)` vs `(2^64-3, 2)` | finite, tiny | 86.672 |
| missing byte 255 of 256 | `+inf` | 3517.715 |
| empty-input error | error | 1.443 |

Byte-input path (count both inputs, then evaluate), microseconds:

| Bytes per input | Equal | Disjoint | Skewed | Mixed |
| --- | ---: | ---: | ---: | ---: |
| 16 | 0.136 | 0.079 | 0.168 | 0.056 |
| 65,536 | 193.647 | 193.496 | 154.811 | 38.146 |
| 1,048,576 | 3113.003 | 3475.449 | 2611.840 | 518.664 |
| 104,857,600 | 312920.612 | 336636.125 | 244408.312 | 52337.098 |

At 100 MiB per input the combined throughput is 639, 594, 818 and 3821 MiB/s
for equal, disjoint, skewed and mixed inputs, matching the Jensen–Shannon byte
baseline (about 630, 630, 840 and 3880 MiB/s): counting dominates and is
slowest when one byte value repeats. The divergence itself costs one term per
byte observed in `P`, roughly 20 ns each when terms need a logarithm or series
(about 5.6 µs for a full 256-byte table, versus 3.7 µs for Jensen–Shannon and
0.2 µs for total variation). Reuse a `Distribution` when comparing one law
against many. The infinity is returned at the first unmatched byte, so
disjoint laws are cheapest, and small mixed byte cases (infinite) are faster
than equal ones.

All 153 memory runs, in all three repetitions, reported **zero operation heap
bytes and zero allocation calls**, for byte, reuse, empty and control
operations. At 100 MiB, KL operations had RSS 104,064–104,448 KiB and input
controls 104,256–104,448 KiB; at 10 MiB, 12,096–12,480 KiB against
11,904–12,480 KiB. The resident input dominates and the divergence adds no
measurable RSS. At 64 KiB and below, RSS was 2,112–2,496 KiB for every
operation. Isolated debug/release allocation tests separately check both forms,
errors, infinities and zeros.
