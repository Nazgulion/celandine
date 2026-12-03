# Hellinger distance: fuzz campaign

On 2026-12-03, **100,000 executions passed** in 15 reported seconds, without
sanitizer or assertion failures and with no saved artifacts. Final counters:
`cov=730`, `ft=3520`, RSS 420 MiB including the harness/sanitizer. These are not
line-coverage percentages; executions include initialization and repeated inputs.
This campaign tested the final evaluation, which switches to `sqrt(1 - BC)` when
`H^2 > 1/2`, under an oracle that requires `H <= 1` exactly. Earlier runs on the
first evaluation are described below: two stopped on test-oracle defects, and
one passed with a `1 + 1e-15` allowance that the final evaluation no longer
needs.

The input layout matches total variation, Jensen–Shannon and KL. The first byte
modulo 3 selects a mode: 0 splits up to 4096 bytes at a little-endian u64
position into the first and second samples; 1 reads up to 256 interleaved
little-endian u64 count pairs `(a_i, b_i)`, zero-padded, so totals can reach
`2^64-1` or overflow; 2 divides those counts by 512. Maximum input is 4105 bytes.

The oracle requires count-overflow rejection exactly when a `u128` total exceeds
`usize::MAX`, bitwise symmetry of both forms, bitwise agreement of the byte and
reusable forms, and `EmptyDistribution` whenever either law is empty. Otherwise
the result must be non-NaN, sign-positive and at most `1`; zero exactly
when `a_i*m = b_i*n` for every byte, decided in integers; exactly one for
disjoint supports; and `H(P,P)` positive zero. Reversing the byte labels of
both tables and scaling either table by 3 must preserve the value (bitwise for
zero, else `1e-14` relative), and the triangle inequality must hold through
the relabelled law of `P`.

Two relative, two-sided bounds catch a lost or inflated tiny value: with the
triangular discrimination `T = sum (a_i*m - b_i*n)^2/((a_i*m + b_i*n)*n*m)`
from exact integer differences, `T/4 <= H^2 <= T/2`, because
`(sqrt p + sqrt q)^2` lies between `p + q` and `2(p + q)`. The total variation
sandwich `H^2 <= TV <= sqrt(2)*H*sqrt(1 - H^2/2)` is checked against
`total_variation_distance`, and the KL bound `D >= -2 ln(1 - H^2)` nats against
`kl_divergence`. `H^2` must also match `1 - BC` and the directly evaluated
`sum (sqrt p_i - sqrt q_i)^2 / 2` from rounded probabilities within `1e-11`
absolute tolerance.

## Oracle regressions discovered and corrected

The first campaign stopped at the KL bound: `D = 33.96421184749647` nats
against a computed bound of `33.96421185005573`. Independent 160-digit Python
gives both quantities as `33.96421184749647`: the first law was a point mass
inside the second's support, where `D = -2 ln BC` holds with equality, and
`1 - H^2` cancels when `H` is near one, so the bound inherited a `7.5e-11`
relative rounding error. `cargo fuzz tmin hellinger <artifact> -- -runs=10000`
reduced the 2402-byte input to 26 bytes, retained as
`fuzz/seeds/hellinger/regression-oracle-kl-bound.bin`: a point mass of
564010810343423 on byte 1 against counts `(18446742974231478784, 2)`, for which
`D = ln(18446742974231478786/2) = 43.668272315673725` nats exactly as the
library returns. The oracle now discounts `H^2` by eight units of relative
rounding before taking the logarithm.

The second campaign stopped when a scaled copy of a nearly disjoint law (from
the `near_disjoint` seed, shared probabilities `2.8e-17` and `6.3e-17`)
returned `1.0000000000000002` against `1.0` for the original: both round the
true value `1 - 2.1e-17`, and the oracle wrongly treated a result of one as exact. Minimized
to 42 bytes as `fuzz/seeds/hellinger/regression-oracle-near-one.bin`
(counts `(35528409985819058, 0)`, `(0, 15818809734569453)`, `(1, 1)`), it is
now compared with the relative tolerance; exactness of one is required only
for disjoint supports. For both seeds stable replay failed before the
correction and passed afterwards; a fresh full campaign including them passed
(`cov=727`, `ft=3498`, 18 s). That input also showed the first evaluation
exceeding one by an ulp. The library now takes `sqrt(1 - BC)` once
`H^2 > 1/2`, normal tests require this law and its scaled copy to stay at or
below one (they failed before the change), and the oracle bound is exactly one.

Twenty-six generated seeds reuse the fifteen total variation seeds (worked,
equal, disjoint, empty sides, maximum bytes, tiny and maximum-disjoint counts,
scaling, overflow, full support, bounded counts, short and empty raw inputs)
and add `A`/`AB`, nested `A`/`ABCD`, proportional samples, uniform on 128
against 256 bytes, counts differing by one at `2^62`, `2^64-1` totals with a
rare byte, swapped near-uniform pairs (where the TV upper bound is attained),
a single shared observation beside `2^64-2` disjoint mass, the nearly disjoint
law, a point mass against the uniform byte law and a missing last byte. Stable
replay now covers 379 generated seeds plus three retained oracle regressions
across twenty-two targets. Apart from the ulp overshoot above, no production
defect was found.

```sh
python3 scripts/fuzz_campaign.py --target hellinger --runs 100000
```

Settings: nightly-2025-10-25, cargo-fuzz 0.13.1, libfuzzer-sys 0.4.10,
AddressSanitizer, debug assertions and overflow checks; seed 20260920, one worker,
ten-second per-input timeout, 2048 MiB RSS limit.

- [Manifest](hellinger-manifest.json): versions, commands, source and seed hashes.
- [Campaign log](hellinger.log.gz).
- [Oracle failure evidence](hellinger-oracle-failures.tar.gz): for each
  failure, the original artifact, initial log and manifest, minimization log,
  minimized seed, and stable replay before and after the correction.

Parent commit: `25e6b98`. SHA-256 values identify the tested working-tree code
of the final campaign; archived checkout paths use `$REPO`, and toolchain and
scratch paths `$CARGO_HOME`, `$HOME` and `$SCRATCH`. CI includes a bounded
10,000-execution run. Fuzzing supplements independent mathematical
verification and does not prove correctness for every input.
