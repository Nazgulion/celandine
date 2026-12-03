# Hellinger distance: initial baseline

Measured 2026-12-03 on Linux x86-64 (kernel 6.8.0-149, glibc 2.35), Intel Core
i7-13700HX, Rust 1.90.0 (`1159e78c4`, LLVM 20.1.8), Criterion 0.7, optimized
bench profile, without custom RUSTFLAGS, CPU affinity or governor changes.
Other desktop processes were running at low load (load average about 0.8–0.9).

## Workloads and timing

Paired shapes match the total variation, Jensen–Shannon and KL benchmarks, with
the left buffer as the first argument and the right as the second: `equal` is
two zero-filled buffers (H = 0); `disjoint` is zeros against ones (H = 1);
`skewed` has ones every 100 positions on the left and every two on the right;
`mixed` uses independent xorshift64 streams (shifts 13/7/17, seeds
`0x123456789abcdef0` and `0xfedcba9876543210`, high byte of each state). From
4096 bytes both mixed inputs cover all 256 values.

Forty byte-input cases cover every shape at 16, 64, 256, 1024, 4096, 16384,
65536, 1048576, 10485760 and 104857600 bytes per input; each counts both inputs
and evaluates the distance. Six reuse cases evaluate prebuilt laws: the four
64 KiB shapes, counts `(2^64-2, 1)` against `(2^64-3, 2)` (`tiny_difference`)
and the ramp `1..=256` against its reverse (`full_support_ramp`, 256 terms with
square roots). An empty-input error completes the 47 latency cases. Inputs and
prebuilt laws are built outside timing.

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
Both Hellinger operations compare `data` with the overlapping view `data[1..]`
of one resident buffer in both argument orders; empty input exercises the
error path. `ngram_length=1` is an unused placeholder; `support` is the support
of the first law. Operation heap excludes the input buffer and, for reuse, the
prebuilt laws, which still contribute to RSS.

## Reproduce and inspect

```sh
python3 scripts/benchmark_hellinger.py
python3 scripts/measure_memory.py --hellinger
```

Run sequentially after validation. Parent commit: `25e6b98`; manifest SHA-256
values identify the measured working-tree sources. Only documentation changed
afterwards. Archives normalize checkout paths to `$REPO`.

- [Latency CSV](hellinger.csv) and [raw samples](hellinger-raw.tar.gz).
- [Memory CSV](hellinger-memory.csv) and [raw readings](hellinger-memory-raw.tar.gz).

## Results

These measurements use the final evaluation, which also accumulates the
Bhattacharyya coefficient and uses `sqrt(1 - BC)` when `H^2 > 1/2`. A first
baseline of the difference-only evaluation (same host and settings, values in
parentheses below) is superseded; its archives were replaced.

Reusable laws, nanoseconds per call:

| Case | Result | Latency ns (first evaluation) |
| --- | --- | ---: |
| equal (one byte value) | 0 | 218.890 (237.179) |
| disjoint | 1 | 228.264 (250.029) |
| skewed (two byte values) | interior | 233.260 (251.113) |
| mixed (256 byte values) | interior | 1899.881 (1245.187) |
| `(2^64-2, 1)` vs `(2^64-3, 2)` | tiny | 233.481 (251.099) |
| ramp vs reversed ramp (256 terms) | interior | 1906.132 (1224.961) |
| empty-input error | error | 1.370 (1.507) |

Byte-input path (count both inputs, then evaluate), microseconds:

| Bytes per input | Equal | Disjoint | Skewed | Mixed |
| --- | ---: | ---: | ---: | ---: |
| 16 | 0.295 | 0.301 | 0.303 | 0.431 |
| 65,536 | 198.931 | 194.134 | 145.928 | 33.813 |
| 1,048,576 | 3136.953 | 3113.832 | 2335.998 | 484.569 |
| 104,857,600 | 307513.532 | 310932.479 | 235943.956 | 52067.137 |

At 100 MiB per input the combined throughput is 650, 643, 848 and 3841 MiB/s
for equal, disjoint, skewed and mixed inputs (first evaluation: 644, 644, 851
and 3927), matching the KL and Jensen–Shannon byte baselines (about 640, 594,
818 and 3821 MiB/s for KL): counting dominates and is slowest when one byte
value repeats. Evaluation always scans all 256 labels, forming two `u128`
products per label, so every reuse call costs at least about 220 ns, even for
equal or disjoint laws; KL skips bytes absent from `P` and can stop at an
infinity. Each byte whose probabilities differ adds a division and two square
roots, and each byte seen in both samples one more product and square root for
`BC`: about 1.9 µs for a full table (1.2 µs before `BC` was added), versus
5.6 µs for KL, 3.7 µs for Jensen–Shannon and 0.2 µs for total variation. The
extra 0.7 µs buys a result that never exceeds one. Reuse a `Distribution` when
comparing one law against many.

All 153 memory runs, in all three repetitions, reported **zero operation heap
bytes and zero allocation calls**, for byte, reuse, empty and control
operations. At 100 MiB, Hellinger operations had RSS 104,256–104,448 KiB and
input controls 104,064–104,640 KiB; at 10 MiB, 12,096–12,480 KiB against
11,904–12,480 KiB. The resident input dominates and the distance adds no
measurable RSS. At 64 KiB and below, RSS was 2,112–2,496 KiB for every
operation. Isolated debug/release allocation tests separately check both forms,
both argument orders and errors.
