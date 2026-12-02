#!/usr/bin/env python3
"""Independent 100-digit self-information and empirical surprisal from exact rationals.

Probability rows take an exact binary64 value p (shortest round-trip repr) and
evaluate log2(1/p) from Fraction(p). Count rows evaluate log2(n/c) from exact
integer counts. Neither path uses complements, log1p or any library-specific
evaluation; Decimal logarithms are computed at 100 significant digits.
Python standard library only.
"""
import argparse
from decimal import Decimal, localcontext
from fractions import Fraction
import math
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[1]
MAX = 2**64 - 1  # usize::MAX on the supported 64-bit targets.


def probabilities():
    """Exact binary64 probabilities, including invalid and boundary values."""
    values = [0.0, -0.0, 1.0, 0.5, 0.25, 0.125, 0.75, 0.1, 0.2, 1/3, 2/3, 0.9, 0.99,
              math.nextafter(1.0, 0.0), 1.0 - 2.0**-52, 1.0 - 2.0**-40, 1.0 - 2.0**-20,
              2.0**-1022, math.nextafter(2.0**-1022, 0.0), 5e-324, 2 * 5e-324, 1e-300,
              math.nan, math.inf, -math.inf, -1.0, -5e-324, math.nextafter(1.0, 2.0),
              1.5, 2.0, 1e300]
    values += [2.0**-k for k in range(0, 1075)]
    rng = random.Random(20261202)
    for _ in range(200):
        values.append(rng.random())
    for _ in range(100):
        values.append(math.ldexp(rng.random(), -rng.randrange(1, 1070)))
    for k in range(1, 101):
        values.append(1.0 - k * 2.0**-53)
    return values


def count_tables():
    """Sparse count tables (byte -> count) and the bytes to query in each."""
    tables = [
        ({}, [0, 65, 255]),
        ({65: 1}, [65, 66]),
        ({65: 4}, [65, 0]),
        ({65: 3, 66: 1}, [65, 66, 90]),
        ({65: 1, 66: 1}, [65, 66]),
        ({65: 1, 66: 1, 67: 1}, [65, 66, 67]),
        ({65: 2, 66: 1}, [65, 66]),
        ({b: 1 for b in range(256)}, [0, 127, 255]),
        ({b: 3 for b in range(256)}, [0, 255]),
        ({0: 255, 255: 1}, [0, 255, 1]),
        ({0: 2**60 - 1, 1: 1}, [0, 1, 2]),
        ({0: 2**53 + 1, 1: 1}, [0, 1]),
        ({0: MAX - 1, 255: 1}, [0, 255, 7]),
        ({0: MAX}, [0, 1]),
        ({0: 1, 255: MAX - 1}, [0, 255]),
        ({0: 2**63, 1: 2**63 - 1}, [0, 1]),
        ({b: (MAX // 256) for b in range(256)}, [0, 200]),
    ]
    # Odd and even totals straddling one half: c = floor(n/2) and floor(n/2)+1.
    for n in [3, 5, 7, 9, 101, 2**20 + 1, 2**53 + 1, 2**62 + 1, MAX]:
        half = n // 2
        tables.append(({10: half, 20: n - half}, [10, 20]))
    for n in [2, 4, 2**20, 2**40, 2**63]:
        tables.append(({10: n // 2, 20: n - n // 2}, [10, 20]))
    # Dyadic probabilities c/n = 2^-k with n a power of two.
    for k in range(1, 64):
        tables.append(({1: 1, 2: 2**k - 1}, [1, 2]))
    rng = random.Random(20261203)
    for index in range(700):
        support = rng.choice([1, 2, 3, 4, 8, 16, 64, 255, 256])
        scale = rng.choice([1, 3, 100, 2**16, 2**32, 2**52, 2**58])
        symbols = rng.sample(range(256), support)
        counts = {b: rng.randrange(1, scale + 1) for b in symbols}
        if index % 7 == 0:  # Extreme imbalance: one dominant count beside rare ones.
            counts[symbols[0]] = rng.randrange(2**62, 2**63)
        keep = symbols[0] if index % 7 == 0 else None
        while sum(counts.values()) > MAX:  # Keep totals representable as usize.
            counts = {b: c if b == keep else max(1, c // 2) for b, c in counts.items()}
        queries = [rng.choice(symbols), rng.randrange(256)]
        tables.append((counts, queries))
    for counts, _ in tables:
        assert sum(counts.values()) <= MAX
    return tables


def bits(rational):
    """log2(1/rational) at 100 significant digits, for 0 < rational <= 1."""
    if rational == 1:
        return Decimal(0)
    reciprocal = 1 / rational
    return (Decimal(reciprocal.numerator) / Decimal(reciprocal.denominator)).ln() / Decimal(2).ln()


def row(kind, inputs, query, value):
    if value is None:
        return f"{kind}\t{inputs}\t{query}\terror\t0"
    if value == "inf":
        return f"{kind}\t{inputs}\t{query}\tinf\t0"
    assert value >= 0
    return f"{kind}\t{inputs}\t{query}\t{float(value):.17g}\t{int(0 < value < Decimal('1e-6'))}"


def fixtures():
    rows = ["# kind\tinput\tquery_byte\tbits\tstrict_relative",
            "# p rows: input is an exact binary64 probability; c rows: byte:count pairs"]
    with localcontext() as context:
        context.prec = 100
        for p in probabilities():
            if math.isnan(p) or not 0.0 <= p <= 1.0:
                rows.append(row("p", repr(p), "-", None))
            elif p == 0.0:
                rows.append(row("p", repr(p), "-", "inf"))
            else:
                rows.append(row("p", repr(p), "-", bits(Fraction(p))))
        for counts, queries in count_tables():
            n = sum(counts.values())
            text = ",".join(f"{b}:{c}" for b, c in sorted(counts.items())) or "-"
            for b in queries:
                c = counts.get(b, 0)
                if n == 0:
                    rows.append(row("c", text, b, None))
                elif c == 0:
                    rows.append(row("c", text, b, "inf"))
                else:
                    rows.append(row("c", text, b, bits(Fraction(c, n))))
    return "\n".join(rows) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="verify committed fixtures without writing")
    args = parser.parse_args()
    text = fixtures()
    path = ROOT / "tests/data/surprisal.tsv"
    if args.check:
        assert path.read_text() == text, "Regenerate surprisal fixtures"
    else:
        path.write_text(text)
    cases = sum(1 for line in text.splitlines() if not line.startswith("#"))
    print(f"{'Verified' if args.check else 'Wrote'} {cases} surprisal fixtures")


if __name__ == "__main__":
    main()
