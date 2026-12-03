#!/usr/bin/env python3
"""Independent Kullback-Leibler divergence D(P||Q) from exact rationals at 160 digits.

The first count table of each case is the reference law P, the second the
comparison law Q. Every term p*ln(p/q) is formed from exact Fraction
probabilities and ratios, converted to Decimal and summed with its sign, then
divided by ln 2. Neither the nonnegative rearrangement, the power series nor the
integer cross products used by the Rust evaluation appear here. Equal laws are
decided exactly in rationals. Python standard library only.
"""
import argparse
from decimal import Decimal, localcontext
from fractions import Fraction
import math
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[1]
MAX = 2**64 - 1  # usize::MAX on the supported 64-bit targets.
PRECISION = 160


def dec(value):
    return Decimal(value.numerator) / Decimal(value.denominator)


def law(counts):
    n = sum(counts.values())
    return {b: Fraction(c, n) for b, c in counts.items() if c}


def kl(p_counts, q_counts):
    """D(P||Q) in bits: None for an empty law, 'inf' if Q misses a byte of P."""
    if not sum(p_counts.values()) or not sum(q_counts.values()):
        return None  # Empty laws are errors, checked before support.
    p, q = law(p_counts), law(q_counts)
    if any(b not in q for b in p):
        return "inf"
    if p == q:
        return Decimal(0)
    # Bytes with p=0 contribute nothing, whatever q is.
    total = sum((dec(pb) * dec(pb / q[b]).ln() for b, pb in p.items()), Decimal(0))
    return total / Decimal(2).ln()


def entropy(probabilities):
    return -sum((dec(x) * dec(x).ln() for x in probabilities.values()), Decimal(0)) / Decimal(2).ln()


def cross_checks(p_counts, q_counts, value):
    """Identities checked on small supports: cross-entropy, Pinsker and Jensen-Shannon."""
    p, q = law(p_counts), law(q_counts)
    labels = set(p) | set(q)
    tv = sum((abs(p.get(b, 0) - q.get(b, 0)) for b in labels), Fraction()) / 2
    ln2 = Decimal(2).ln()
    if value != "inf":
        # Pinsker: TV <= sqrt(D ln2 / 2), i.e. D >= 2 TV^2 / ln 2, strict unless equal.
        assert value >= 2 * dec(tv * tv) / ln2 * (1 - Decimal("1e-120"))
        assert (value == 0) == (tv == 0)
        if len(labels) <= 16:
            cross = -sum((dec(pb) * dec(q[b]).ln() for b, pb in p.items()), Decimal(0)) / ln2
            assert abs(cross - entropy(p) - value) <= Decimal("1e-140")
    if len(labels) <= 16:
        # J(P,Q) = H(M) - (H(P)+H(Q))/2 = D(P||M)/2 + D(Q||M)/2 with exact mixture M.
        mixture = {b: (p.get(b, 0) + q.get(b, 0)) / 2 for b in labels}
        js = entropy(mixture) - (entropy(p) + entropy(q)) / 2
        scale = math.lcm(*(x.denominator for x in mixture.values()))
        m_counts = {b: int(x * scale) for b, x in mixture.items()}  # Exact counts for M.
        assert kl(p_counts, m_counts) != "inf" and kl(q_counts, m_counts) != "inf"
        assert abs((kl(p_counts, m_counts) + kl(q_counts, m_counts)) / 2 - js) <= Decimal("1e-140")


def table(dense):
    return {b: c for b, c in enumerate(dense) if c}


def cases():
    result = {
        "both_empty": ({}, {}),
        "p_empty": ({}, {65: 1}),
        "q_empty": ({65: 1}, {}),
        "q_empty_precedes_infinity": ({65: 1, 66: 1}, {}),
        "zero_counts_empty": ({65: 0}, {65: 1}),
        "equal": ({65: 3, 66: 1}, {65: 3, 66: 1}),
        "proportional": ({65: 3, 66: 1}, {65: 9, 66: 3}),
        "proportional_reverse": ({65: 9, 66: 3}, {65: 3, 66: 1}),
        "worked_aaab_ab": ({65: 3, 66: 1}, {65: 1, 66: 1}),
        "worked_ab_aaab": ({65: 1, 66: 1}, {65: 3, 66: 1}),
        "a_ab_one_bit": ({65: 1}, {65: 1, 66: 1}),
        "ab_a_infinite": ({65: 1, 66: 1}, {65: 1}),
        "zero_p_bytes_two_bits": ({65: 1}, {65: 1, 66: 1, 67: 1, 68: 1}),
        "zero_p_bytes_weighted": ({65: 2, 66: 1}, {65: 1, 66: 1, 67: 6}),
        "disjoint": ({65: 3}, {66: 7}),
        "missing_one_byte": ({0: 5, 1: 5, 2: 1}, {0: 5, 1: 5}),
        "missing_last_byte": ({**{b: 1 for b in range(255)}, 255: 1}, {b: 1 for b in range(255)}),
        "point_vs_uniform_256": ({0: 1}, {b: 1 for b in range(256)}),
        "uniform_256_vs_point": ({b: 1 for b in range(256)}, {0: 1}),
        "uniform_256_vs_scaled": ({b: 1 for b in range(256)}, {b: 3 for b in range(256)}),
        "full_support_ramp": ({b: b + 1 for b in range(256)}, {b: 256 - b for b in range(256)}),
        "sizes_differ": ({65: 1, 66: 2, 67: 3}, {65: 5, 66: 5, 67: 5, 68: 5, 69: 5, 70: 5, 71: 5}),
    }
    for bits in [30, 53, 62]:
        k = 1 << bits
        # Counts differing by one: D is about 2^(-2*bits)/(2 ln 2) bits.
        result[f"unit_gap_{bits}"] = ({0: k + 1, 1: k - 1}, {0: k, 1: k})
        result[f"unit_gap_reverse_{bits}"] = ({0: k, 1: k}, {0: k + 1, 1: k - 1})
        result[f"rare_unit_gap_{bits}"] = ({0: k - 1, 1: 1}, {0: k - 2, 1: 2})
        result[f"sizes_differ_unit_gap_{bits}"] = ({0: k + 1, 1: k - 1}, {0: 3, 1: 3})
        for power in [1, 4, 16]:
            result[f"near_identity_{bits}_{power}"] = ({0: k, 1: k + 1}, {0: k - power, 1: k + 1 + power})
    # Ratios p/q = 1 +/- 1/4 straddle the series/direct boundary of the Rust term.
    k = 1 << 40
    for offset in [-2, -1, 0, 1, 2]:
        result[f"ratio_five_quarters_{offset}"] = ({0: 5 * k + offset, 1: 3 * k - offset}, {0: 4 * k, 1: 4 * k})
        result[f"ratio_three_quarters_{offset}"] = ({0: 3 * k + offset, 1: 5 * k - offset}, {0: 4 * k, 1: 4 * k})
    # Totals at usize::MAX, reachable only through count tables.
    result.update({
        "max_rare": ({0: MAX - 1, 1: 1}, {0: MAX - 2, 1: 2}),
        "max_rare_reverse": ({0: MAX - 2, 1: 2}, {0: MAX - 1, 1: 1}),
        "max_point_vs_rare": ({0: MAX}, {0: MAX - 1, 255: 1}),
        "max_rare_vs_point_infinite": ({0: MAX - 1, 255: 1}, {0: MAX}),
        "max_swapped": ({0: MAX - 1, 1: 1}, {0: 1, 1: MAX - 1}),
        "max_vs_small_equal": ({0: MAX // 3, 1: MAX // 3 * 2}, {0: 1, 1: 2}),
        "max_vs_small_unit_gap": ({0: MAX // 2, 1: MAX // 2 + 1}, {0: 1, 1: 1}),
        "max_full": (table([MAX - 255] + [1] * 255), table([1] * 255 + [MAX - 255])),
        "max_uniform_vs_unit": ({b: MAX // 256 for b in range(256)}, {b: 1 for b in range(256)}),
        "max_near_uniform": ({0: MAX // 2, 1: MAX // 2 + 1}, {0: MAX // 2 + 1, 1: MAX // 2}),
    })
    rng = random.Random(20261203)
    for index in range(1200):
        kind = index % 6
        support = rng.choice([1, 2, 3, 4, 8, 16, 64, 255, 256])
        scale = rng.choice([1, 3, 100, 2**16, 2**32, 2**52, 2**58])
        symbols = rng.sample(range(256), support)
        p = {b: rng.randrange(1, scale + 1) for b in symbols}
        if kind == 0:  # Q covers P plus extra bytes where p=0: finite.
            extra = rng.sample([b for b in range(256) if b not in p], rng.randrange(0, min(8, 256 - support) + 1))
            q = {b: rng.randrange(1, scale + 1) for b in symbols + extra}
        elif kind == 1:  # Independent supports: often infinite.
            q = {b: rng.randrange(1, scale + 1) for b in rng.sample(range(256), rng.choice([1, 4, 64, 256]))}
        elif kind == 2:  # Nearly proportional: tiny divergence with differing totals.
            factor = rng.choice([1, 2, 3, 7, 2**20])
            q = {b: c * factor for b, c in p.items()}
            for b in rng.sample(symbols, rng.randrange(1, min(3, support) + 1)):
                q[b] += rng.choice([-1, 1]) if q[b] > 1 else 1
        elif kind == 3:  # Extreme imbalance: one dominant count near 2^62 in either law.
            q = {b: rng.randrange(1, scale + 1) for b in symbols}
            target = p if rng.random() < 0.5 else q
            target[symbols[0]] = rng.randrange(2**62, 2**63)
        elif kind == 4:  # Q misses exactly one byte of P.
            q = {b: rng.randrange(1, scale + 1) for b in symbols[1:]} or {(symbols[0] + 1) % 256: 1}
        else:  # Proportional: exact zero across different sample sizes.
            factor = rng.randrange(2, 1000)
            q = {b: c * factor for b, c in p.items()}
        for counts in (p, q):
            while sum(counts.values()) > MAX:
                for b in counts:
                    counts[b] = max(1, counts[b] // 2)
        result[f"random_{index}"] = (p, q)
    for p, q in result.values():
        assert sum(p.values()) <= MAX and sum(q.values()) <= MAX
    return result


def cell(counts):
    return ",".join(f"{b}:{c}" for b, c in sorted(counts.items()) if c) or "-"


def fixtures():
    rows = ["# case\tp_counts (reference law, first argument)\tq_counts (comparison law, second)"
            "\tkl_bits\tstrict_relative"]
    with localcontext() as context:
        context.prec = PRECISION
        for name, (p, q) in cases().items():
            value = kl(p, q)
            if value is None:
                text, strict = "error", 0
            elif value == "inf":
                cross_checks(p, q, value)
                text, strict = "inf", 0
            else:
                assert value >= 0, name
                # Any nonzero value must sit far above the working precision.
                assert value == 0 or value > Decimal(10) ** (40 - PRECISION), name
                cross_checks(p, q, value)
                text = "0" if value == 0 else f"{float(value):.17g}"
                strict = int(0 < value < Decimal("1e-6"))
            rows.append(f"{name}\t{cell(p)}\t{cell(q)}\t{text}\t{strict}")
    return "\n".join(rows) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="verify committed fixtures without writing")
    args = parser.parse_args()
    text = fixtures()
    path = ROOT / "tests/data/kl.tsv"
    if args.check:
        assert path.read_text() == text, "Regenerate Kullback-Leibler fixtures"
    else:
        path.write_text(text)
    count = sum(1 for line in text.splitlines() if not line.startswith("#"))
    print(f"{'Verified' if args.check else 'Wrote'} {count} Kullback-Leibler fixtures")


if __name__ == "__main__":
    main()
