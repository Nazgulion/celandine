# Self-information and surprisal: fuzz campaign

On 2026-12-02, **100,000 executions passed** in 4 reported seconds, without
sanitizer or assertion failures and with no saved artifacts. Final counters:
`cov=408`, `ft=1509`, RSS 254 MiB including the harness/sanitizer. These are not
line-coverage percentages; executions include initialization and repeated inputs.

The input starts with a little-endian f64 bit pattern, passed to
`self_information`, and a mode byte. Even modes count up to 4096 following bytes;
odd modes read up to 256 little-endian u64 counts, zero-padded, so totals can
reach `2^64-1` or overflow. Maximum input is 4105 bytes. Short inputs are
zero-padded rather than discarded.

The oracle classifies the probability independently (`FpCategory`, sign and
upper bound) and requires rejection exactly for NaN, infinities, negative values
and values above one, with `-0.0` accepted. Accepted values must be nonnegative,
`+inf` exactly at zero, positive zero exactly at one, within
`1e-11 * max(1,abs(reference))` of `-ln(p)/ln 2`, nonincreasing at the next
representable probability and one bit larger after exact halving.

For every byte of the law it requires `EmptyDistribution` for empty laws, `+inf`
for unobserved bytes and positive zero for certain bytes. Other values must be
positive, below 64 bits, close to `log2(n/c)` and to `self_information` of the
rounded probability, on the correct side of one bit for minority/majority
counts, and within `x/ln 2 <= I <= x/((1-x) ln 2)` for `x=(n-c)/n`. That
lower bound fails if a tiny majority value is lost to rounding. Surprisal must be
nonincreasing in count order, and the probability-weighted mean must match
Shannon entropy. Byte mode also checks counts against an independent tally.

Twenty-seven seeds cover zero, negative zero, one, one half, one quarter, the
neighbours of one, the smallest subnormal, NaN, both infinities, negative and
above-one values, empty/constant/extreme/near-certain/half-split/overflowing/
balanced/full count tables, empty/uniform/constant/binary bytes, and empty and
one-byte raw inputs. Stable replay now covers 327 generated seeds plus one
retained TV oracle regression across twenty targets. No production defect was found.

```sh
python3 scripts/fuzz_campaign.py --target surprisal --runs 100000
```

Settings: nightly-2025-10-25, cargo-fuzz 0.13.1, libfuzzer-sys 0.4.10,
AddressSanitizer, debug assertions and overflow checks; seed 20260920, one worker,
ten-second per-input timeout, 2048 MiB RSS limit.

- [Manifest](surprisal-manifest.json): versions, commands, source and seed hashes.
- [Campaign log](surprisal.log.gz).

Parent commit: `fb804aa`. SHA-256 values identify the tested working-tree code;
archived checkout paths use `$REPO`. CI includes a bounded 10,000-execution run.
Fuzzing supplements independent mathematical verification and does not prove
correctness for every input.
