# Kullback–Leibler divergence: fuzz campaign

On 2026-12-03, **100,000 executions passed** in 19 reported seconds, without
sanitizer or assertion failures and with no saved artifacts. Final counters:
`cov=732`, `ft=3589`, RSS 412 MiB including the harness/sanitizer. These are not
line-coverage percentages; executions include initialization and repeated inputs.

The input layout matches total variation and Jensen–Shannon. The first byte
modulo 3 selects a mode: 0 splits up to 4096 bytes at a little-endian u64
position into the reference sample `P` (first argument) and the comparison
sample `Q` (second); 1 reads up to 256 interleaved little-endian u64 count
pairs `(a_i, b_i)`, zero-padded, so totals can reach `2^64-1` or overflow; 2
divides those counts by 512. Maximum input is 4105 bytes.

The oracle requires count-overflow rejection exactly when a `u128` total exceeds
`usize::MAX`, bitwise agreement of the byte and reusable forms, and
`EmptyDistribution` in both directions whenever either law is empty, before
any infinity. Otherwise the result must be non-NaN and nonnegative, `+inf`
exactly when some byte has `a_i > 0` and `b_i = 0`, and zero exactly when
`a_i*m = b_i*n` for every byte, decided in integers; `D(P||P)` must be positive
zero. Reversing the byte labels of both tables and scaling either table by 3
must preserve the value (exactly for zero and infinity, else `1e-12` relative).

Finite values must satisfy `D <= log2(m)` and two relative bounds computed from
exact integer differences: Pinsker's `D >= 2*TV^2/ln 2` with
`total_variation_distance`, and `D <= log2(1 + chi^2)` with
`chi^2 = sum (a_i*m - b_i*n)^2/(b_i*n*n*m)` over bytes with `b_i > 0`. Both
fail if a tiny divergence is lost or inflated. The value must also match a
directly evaluated signed sum `p_i*log2(p_i/q_i)` within `1e-11` absolute
tolerance and, when mixture counts fit, the identity
`J(P,Q) = D(P||M)/2 + D(Q||M)/2` with exact mixture counts `a_i*m + b_i*n`.

Twenty-six seeds reuse the fifteen total variation seeds (worked, equal,
disjoint, empty sides, maximum bytes, tiny and maximum-disjoint counts,
scaling, overflow, full support, bounded counts, short and empty raw inputs)
and add the reversed worked pair, one bit, an infinite pair, zero-`P` bytes,
proportional samples, counts differing by one at `2^62`, a missing last byte,
`2^64-1` totals with a rare byte and with an infinity, the `5/4` ratio boundary
and a point mass against the uniform byte law. Stable replay now covers 353
generated seeds plus one retained TV oracle regression across twenty-one
targets. No production defect was found.

```sh
python3 scripts/fuzz_campaign.py --target kl --runs 100000
```

Settings: nightly-2025-10-25, cargo-fuzz 0.13.1, libfuzzer-sys 0.4.10,
AddressSanitizer, debug assertions and overflow checks; seed 20260920, one worker,
ten-second per-input timeout, 2048 MiB RSS limit.

- [Manifest](kl-manifest.json): versions, commands, source and seed hashes.
- [Campaign log](kl.log.gz).

Parent commit: `dfd56dc`. SHA-256 values identify the tested working-tree code
(only crate-level documentation comments in `src/lib.rs` changed afterwards);
archived checkout paths use `$REPO`. CI includes a bounded 10,000-execution run.
Fuzzing supplements independent mathematical verification and does not prove
correctness for every input.
