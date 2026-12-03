# Pointwise mutual information: fuzz campaign

On 2026-12-03, **100,000 executions passed** in 27 reported seconds, without
sanitizer or assertion failures and with no saved artifacts. Final counters:
`cov=534`, `ft=2243`, corpus 226 inputs, RSS 468 MiB including the
harness/sanitizer. These are not line-coverage percentages; executions include
initialization and repeated inputs.

The header has a mode byte, a little-endian u64 split and two query bytes;
short headers are zero-padded. Mode bit 0 reduces the split modulo payload
length plus one, or uses the midpoint. Mode bits 1–2 choose the query: the raw
bytes; the bytes at one aligned position, so the pair is observed; or the first
byte at one position and the second at another, so both bytes are observed but
may never co-occur. Payloads are bounded at 1024 bytes (at most 1035 input
bytes, 512 pairs). Unequal splits exercise `LengthMismatch`, including empty
sides.

The oracle counts `c(a,b)`, `c_x(a)`, `c_y(b)` and N directly from the slices,
independently of the joint table, and requires: `LengthMismatch` for any query
on unequal lengths; `EmptyDistribution` for empty inputs; `UnobservedSymbol`
exactly when `c_x(a) = 0` or `c_y(b) = 0`; `-inf` exactly when `c(a,b) = 0`
otherwise; and for observed pairs, positive zero exactly when
`c*N = c_x*c_y` in `u128`, with the sign of every other value matching the sign
of the integer difference. With `t = (c*N - c_x*c_y)/(c_x*c_y)`, the value in
nats must satisfy `t/(1+t) <= ln(1+t) <= t` within a relative `1e-12`, which
catches a lost or inflated tiny value, and match `log2` of the rounded ratio
within `1e-11 * max(1, |value|)`. It must lie between `-log2 N` and
`min(-log2 p_x(a), -log2 p_y(b))`, with equality when `c = c_y` or `c = c_x`.
Byte and reusable forms, the swapped query on swapped inputs and bijectively
relabeled inputs (`!a` in x, a 3-bit rotation in y) must agree bit for bit;
doubling the sample must preserve the value. For laws with at most 128
observed pairs, the probability-weighted mean of PMI over all observed pairs
must match `mutual_information_distribution`.

Twenty-three seeds cover empty and short inputs, the worked examples, an
absent pair, independence, unobserved bytes in either coordinate, a swapped
query, a weighted law, the upper bound, unequal lengths with either side
empty, a rare pair at `log2 512`, binary labels, near-independent laws with
`c*N - c_x*c_y = ±1`, the ratio one half, a 3x3 product law, all byte labels
with position-derived queries, and the midpoint split. Stable replay now covers
402 generated seeds plus three retained oracle regression seeds across
twenty-three targets. No production defect was found.

```sh
python3 scripts/fuzz_campaign.py --target pointwise --runs 100000
```

Settings: nightly-2025-10-25, cargo-fuzz 0.13.1, libfuzzer-sys 0.4.10,
AddressSanitizer, debug assertions and overflow checks; seed 20260920, one
worker, `-max_len=1035`, ten-second per-input timeout, 2048 MiB RSS limit.

- [Manifest](pointwise-manifest.json): versions, commands, source and seed hashes.
- [Campaign log](pointwise.log.gz).

Parent commit: `f9408eb`. SHA-256 values identify the tested working-tree
code; afterwards only a module documentation comment in `src/lib.rs`
changed. Archived checkout paths use `$REPO`. CI includes a bounded 10,000-execution
run. Fuzzing supplements independent mathematical verification and does not
prove correctness for every input.
