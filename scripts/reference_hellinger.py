#!/usr/bin/env python3
"""Independent Hellinger distance H(P,Q) from exact rationals at 160 digits.

H(P,Q) = sqrt( sum_i (sqrt(p_i) - sqrt(q_i))^2 / 2 ), evaluated directly from
exact Fraction probabilities with 160-digit Decimal square roots: the square
roots are subtracted as written, with enough guard digits that the
cancellation near equal laws stays far above the working precision. Every
value is cross-checked against the Bhattacharyya form H^2 = 1 - BC with
BC = sum_i sqrt(p_i*q_i), and against the total variation sandwich
H^2 <= TV <= sqrt(1 - BC^2) with exact rational TV. Neither form uses the
Rust rearrangement ((p-q)/(sqrt p + sqrt q))^2 or its integer cross products.
Equal laws and disjoint supports are decided exactly. Python standard library only.
"""
import argparse
from decimal import Decimal, localcontext
from fractions import Fraction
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


def hellinger(p_counts, q_counts):
    """H(P,Q) in [0, 1], or None when either law is empty."""
    if not sum(p_counts.values()) or not sum(q_counts.values()):
        return None  # Empty laws are errors, including both.
    p, q = law(p_counts), law(q_counts)
    if p == q:
        return Decimal(0)
    labels = sorted(set(p) | set(q))
    total = sum(((dec(p.get(b, Fraction())).sqrt() - dec(q.get(b, Fraction())).sqrt()) ** 2
                 for b in labels), Decimal(0))
    value = (total / 2).sqrt()
    if not set(p) & set(q):
        # Disjoint supports: the direct sum is 2 up to the working precision, and
        # the exact value is one.
        assert abs(value - 1) <= Decimal("1e-150")
        return Decimal(1)
    return value


def cross_checks(p_counts, q_counts, value):
    """Bhattacharyya identity, exact equality/disjointness and the TV sandwich."""
    p, q = law(p_counts), law(q_counts)
    labels = set(p) | set(q)
    bc = sum((dec(p[b] * q[b]).sqrt() for b in labels if b in p and b in q), Decimal(0))
    # H^2 = 1 - BC: the two forms agree far beyond the stored 17 digits.
    assert abs(value * value - (1 - bc)) <= Decimal("1e-150"), (value, bc)
    assert 0 <= value <= 1
    assert (value == 0) == (p == q)
    disjoint = not (set(p) & set(q))
    assert (bc == 0) == disjoint
    if disjoint:
        assert value == 1
    else:
        assert value < 1  # Shared mass keeps the true value strictly below one.
    tv = sum((abs(p.get(b, 0) - q.get(b, 0)) for b in labels), Fraction()) / 2
    slack = Decimal("1e-150")
    assert value * value <= dec(tv) + slack
    # Squared upper bounds avoid amplifying rounding through a square root near
    # zero; two-point swapped laws attain TV = sqrt(1 - BC^2) exactly.
    assert dec(tv * tv) <= 1 - bc * bc + slack
    # The same bound in the plan's normalization: TV <= sqrt(2) H sqrt(1 - H^2/2).
    assert dec(tv * tv) <= 2 * value * value * (1 - value * value / 2) + slack


def table(dense):
    return {b: c for b, c in enumerate(dense) if c}


def cases():
    result = {
        "both_empty": ({}, {}),
        "p_empty": ({}, {65: 1}),
        "q_empty": ({65: 1}, {}),
        "zero_counts_empty": ({65: 0}, {65: 1}),
        "equal": ({65: 3, 66: 1}, {65: 3, 66: 1}),
        "proportional": ({65: 3, 66: 1}, {65: 9, 66: 3}),
        "proportional_reverse": ({65: 9, 66: 3}, {65: 3, 66: 1}),
        "point_sizes_differ": ({65: 1}, {65: 7}),
        "worked_aaab_ab": ({65: 3, 66: 1}, {65: 1, 66: 1}),
        "worked_ab_aaab": ({65: 1, 66: 1}, {65: 3, 66: 1}),
        "a_ab": ({65: 1}, {65: 1, 66: 1}),
        "ab_a": ({65: 1, 66: 1}, {65: 1}),
        "disjoint_points": ({65: 1}, {66: 1}),
        "disjoint_sizes_differ": ({65: 3}, {66: 7}),
        "disjoint_halves": (table([1] * 128), {b: 2 for b in range(128, 256)}),
        "nested_a_abcd": ({65: 1}, {65: 1, 66: 1, 67: 1, 68: 1}),
        "nested_abcd_a": ({65: 1, 66: 1, 67: 1, 68: 1}, {65: 1}),
        "nested_weighted": ({65: 2, 66: 1}, {65: 1, 66: 1, 67: 6}),
        "nested_uniform_128_256": (table([1] * 128), table([1] * 256)),
        "point_vs_uniform_256": ({0: 1}, table([1] * 256)),
        "uniform_256_vs_point": (table([1] * 256), {0: 1}),
        "uniform_256_vs_scaled": (table([1] * 256), table([3] * 256)),
        "missing_last_byte": (table([1] * 256), table([1] * 255)),
        "full_support_ramp": (table([b + 1 for b in range(256)]), table([256 - b for b in range(256)])),
        "sizes_differ": ({65: 1, 66: 2, 67: 3}, {65: 5, 66: 5, 67: 5, 68: 5, 69: 5, 70: 5, 71: 5}),
        "square_probabilities": ({65: 1, 66: 3}, {65: 9, 66: 7}),
    }
    for bits in [30, 53, 62]:
        k = 1 << bits
        # Counts differing by one: H is about 2^-bits / (2 sqrt 2).
        result[f"unit_gap_{bits}"] = ({0: k + 1, 1: k - 1}, {0: k, 1: k})
        result[f"unit_gap_reverse_{bits}"] = ({0: k, 1: k}, {0: k + 1, 1: k - 1})
        result[f"rare_unit_gap_{bits}"] = ({0: k - 1, 1: 1}, {0: k - 2, 1: 2})
        result[f"sizes_differ_unit_gap_{bits}"] = ({0: k + 1, 1: k - 1}, {0: 3, 1: 3})
        result[f"shared_tiny_overlap_{bits}"] = ({0: k, 1: 1}, {1: 1, 2: k})
        for power in [1, 4, 16]:
            result[f"near_identity_{bits}_{power}"] = ({0: k, 1: k + 1}, {0: k - power, 1: k + 1 + power})
    # H^2 = 1 - BC straddling 1/2, where the Rust evaluation switches form:
    # a point against (k, 3k + offset) has BC = sqrt(k/(4k + offset)).
    # (3/4, 1/4) against (3k, k, 8k + offset, 4k) also has BC near 3/8 + 1/8.
    for bits in [2, 20, 40, 59]:
        k = 1 << bits
        for offset in [-2, -1, 0, 1, 2]:
            result[f"half_boundary_{bits}_{offset}"] = ({0: 1}, {0: k, 1: 3 * k + offset})
            result[f"half_boundary_spread_{bits}_{offset}"] = (
                {0: 3, 1: 1}, {0: 3 * k, 1: k, 2: 8 * k + offset, 3: 4 * k})
    # Totals at usize::MAX, reachable only through count tables.
    result.update({
        "max_rare": ({0: MAX - 1, 1: 1}, {0: MAX - 2, 1: 2}),
        "max_rare_reverse": ({0: MAX - 2, 1: 2}, {0: MAX - 1, 1: 1}),
        "max_point_vs_rare": ({0: MAX}, {0: MAX - 1, 255: 1}),
        "max_rare_vs_point": ({0: MAX - 1, 255: 1}, {0: MAX}),
        "max_swapped": ({0: MAX - 1, 1: 1}, {0: 1, 1: MAX - 1}),
        "max_disjoint": ({0: MAX}, {255: MAX}),
        "max_shared_unit": ({0: MAX - 1, 1: 1}, {1: 1, 2: MAX - 1}),
        "max_vs_small_equal": ({0: MAX // 3, 1: MAX // 3 * 2}, {0: 1, 1: 2}),
        "max_vs_small_unit_gap": ({0: MAX // 2, 1: MAX // 2 + 1}, {0: 1, 1: 1}),
        "max_full": (table([MAX - 255] + [1] * 255), table([1] * 255 + [MAX - 255])),
        "max_uniform_vs_unit": ({b: MAX // 256 for b in range(256)}, table([1] * 256)),
        "max_near_uniform": ({0: MAX // 2, 1: MAX // 2 + 1}, {0: MAX // 2 + 1, 1: MAX // 2}),
    })
    rng = random.Random(20261203)
    for index in range(1200):
        kind = index % 6
        support = rng.choice([1, 2, 3, 4, 8, 16, 64, 255, 256])
        scale = rng.choice([1, 3, 100, 2**16, 2**32, 2**52, 2**58])
        symbols = rng.sample(range(256), support)
        p = {b: rng.randrange(1, scale + 1) for b in symbols}
        if kind == 0:  # Nested: Q covers P plus extra bytes.
            extra = rng.sample([b for b in range(256) if b not in p], rng.randrange(0, min(8, 256 - support) + 1))
            q = {b: rng.randrange(1, scale + 1) for b in symbols + extra}
        elif kind == 1:  # Independent supports: overlapping, nested or disjoint.
            q = {b: rng.randrange(1, scale + 1) for b in rng.sample(range(256), rng.choice([1, 4, 64, 256]))}
        elif kind == 2:  # Nearly proportional: tiny distance with differing totals.
            factor = rng.choice([1, 2, 3, 7, 2**20])
            q = {b: c * factor for b, c in p.items()}
            for b in rng.sample(symbols, rng.randrange(1, min(3, support) + 1)):
                q[b] += rng.choice([-1, 1]) if q[b] > 1 else 1
        elif kind == 3:  # Extreme imbalance: one dominant count near 2^62 in either law.
            q = {b: rng.randrange(1, scale + 1) for b in symbols}
            target = p if rng.random() < 0.5 else q
            target[symbols[0]] = rng.randrange(2**62, 2**63)
        elif kind == 4:  # Disjoint supports, sometimes sharing one rare byte.
            rest = [b for b in range(256) if b not in p] or [symbols[0]]
            q = {b: rng.randrange(1, scale + 1) for b in rng.sample(rest, min(len(rest), rng.choice([1, 4, 64])))}
            if rng.random() < 0.5:
                q[symbols[0]] = 1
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
    rows = ["# case\tp_counts (first argument)\tq_counts (second argument)"
            "\thellinger\tstrict_relative"]
    with localcontext() as context:
        context.prec = PRECISION
        for name, (p, q) in cases().items():
            value = hellinger(p, q)
            if value is None:
                text, strict = "error", 0
            else:
                # Symmetry of the definition, decided at full precision.
                assert abs(value - hellinger(q, p)) <= Decimal("1e-155"), name
                # Any nonzero value must sit far above the working precision.
                assert value == 0 or value > Decimal(10) ** (40 - PRECISION), name
                cross_checks(p, q, value)
                text = "0" if value == 0 else f"{float(value):.17g}"
                if text == "1" and value < 1:
                    # Shared mass below double resolution: keep "1" for exact one.
                    text = f"{value:.25f}"
                strict = int(0 < value < Decimal("1e-6"))
            rows.append(f"{name}\t{cell(p)}\t{cell(q)}\t{text}\t{strict}")
    return "\n".join(rows) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="verify committed fixtures without writing")
    args = parser.parse_args()
    text = fixtures()
    path = ROOT / "tests/data/hellinger.tsv"
    if args.check:
        assert path.read_text() == text, "Regenerate Hellinger fixtures"
    else:
        path.write_text(text)
    count = sum(1 for line in text.splitlines() if not line.startswith("#"))
    print(f"{'Verified' if args.check else 'Wrote'} {count} Hellinger fixtures")


if __name__ == "__main__":
    main()
