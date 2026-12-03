#!/usr/bin/env python3
"""Independent pointwise mutual information from exact counts at 120 digits.

PMI(a,b) = log2(p(a,b)/(p_x(a)*p_y(b))) = log2(c(a,b)*N/(c_x(a)*c_y(b))) for a
joint count table c with N observations, a looked up in the first coordinate
and b in the second. The reference reduces the ratio as an exact Fraction and
evaluates ln(numerator) - ln(denominator) with 120-digit Decimal logarithms,
divided by ln 2. It does not use the Rust evaluation (ln_1p of an integer
difference near one, log2 of a rounded quotient elsewhere). Exact zero
(independence for the pair) is decided by integer equality; a pair never
observed together although both bytes occur is -inf. Errors follow the API
order: LengthMismatch (unequal unpaired tails), EmptyDistribution, then
UnobservedSymbol. Python standard library only.
"""
import argparse
from collections import Counter
from decimal import Decimal, localcontext
from fractions import Fraction
from itertools import combinations_with_replacement
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[1]
PRECISION = 120
HEADER = "# pair_counts_a:b:c\tquery_a:b\tunpaired_x:unpaired_y\tpmi_bits\tstrict_relative"


def pmi(table, query, unpaired=(0, 0)):
    """Exact classification and a Decimal value (or -inf/error name)."""
    if unpaired[0] != unpaired[1]:
        return "LengthMismatch"
    assert unpaired == (0, 0), "equal tails would be paired observations"
    n = sum(table.values())
    if n == 0:
        return "EmptyDistribution"
    a, b = query
    cx = sum(c for (x, _), c in table.items() if x == a)
    cy = sum(c for (_, y), c in table.items() if y == b)
    if cx == 0 or cy == 0:
        return "UnobservedSymbol"
    c = table.get((a, b), 0)
    if c == 0:
        return "-inf"
    ratio = Fraction(c * n, cx * cy)
    if ratio == 1:
        return Decimal(0)
    value = (Decimal(ratio.numerator).ln() - Decimal(ratio.denominator).ln()) / Decimal(2).ln()
    # Sign is decided exactly; the bound min(-log2 p_x, -log2 p_y) is checked
    # with exact rationals: PMI <= -log2 p_x iff c/c_y <= 1, likewise for y.
    assert (value > 0) == (ratio > 1)
    assert c <= cx and c <= cy
    if c == cy or c == cx:  # One coordinate determines the other for this pair.
        bound = min(Fraction(n, cx), Fraction(n, cy))
        assert ratio == bound
    return value


def fmt(value):
    if isinstance(value, str):
        return value, 0
    return f"{float(value):.17g}", int(0 < abs(value) < Decimal("1e-6"))


def cells(table):
    return ",".join(f"{a}:{b}:{c}" for (a, b), c in sorted(table.items()) if c) or "-"


def fixtures():
    rows = []

    def add(table, queries, unpaired=(0, 0)):
        table = Counter({k: v for k, v in table.items() if v})
        for query in queries:
            value, strict = fmt(pmi(table, query, unpaired))
            rows.append(f"{cells(table)}\t{query[0]}:{query[1]}\t"
                        f"{unpaired[0]}:{unpaired[1]}\t{value}\t{strict}")

    def observed(table):
        xs = sorted({a for a, _ in table})
        ys = sorted({b for _, b in table})
        return [(a, b) for a in xs for b in ys]

    A, B, C, D, W, X, Y, Z = (ord(s) for s in "ABCDWXYZ")
    # Hand cases from the documentation and tests.
    aabb_xxyy = {(A, X): 2, (B, Y): 2}
    add(aabb_xxyy, [(A, X), (B, Y), (A, Y), (B, X), (X, A), (A, Z), (Z, X), (Y, B)])
    add({(A, X): 1, (A, Y): 1, (B, X): 1, (B, Y): 1}, observed({(A, X): 1, (B, Y): 1}))
    add({(A, X): 3, (B, Y): 1}, [(A, X), (B, Y), (A, Y), (B, X)])
    add({(A, W): 1, (B, X): 1, (C, Y): 1, (D, Z): 1}, [(A, W), (D, Z), (A, Z)])
    add({(A, X): 1}, [(A, X), (X, A)])
    add({(A, W): 1, (A, X): 1, (A, Y): 1, (A, Z): 1}, [(A, W), (A, Z)])
    add({(A, X): 2, (A, Y): 1, (B, X): 1}, [(A, X), (A, Y), (B, X), (B, Y)])
    # Every error class and its precedence.
    add({}, [(0, 0), (A, X)])
    add({}, [(0, 0)], (1, 0))
    add({}, [(A, X)], (0, 1))
    add(aabb_xxyy, [(A, X), (Z, Z), (X, A)], (1, 0))
    add(aabb_xxyy, [(A, X), (Z, Z)], (0, 3))
    add({(0, 0): 1}, [(0, 1), (1, 0), (1, 1), (255, 255)])
    # Every multiset of at most four pairs over two binary labels.
    kinds = [(0, 0), (0, 255), (255, 0), (255, 255)]
    queries = kinds + [(0, 1), (1, 0)]
    for n in range(5):
        for pairs in combinations_with_replacement(kinds, n):
            add(Counter(pairs), queries)
    # Exact product laws: c(a,b) = r_a * s_b, so every observed pair is zero.
    rng = random.Random(20261203)
    products = [([1, 2], [3, 1, 2]), ([5, 7, 11], [2, 3]), ([1], [1, 1, 1, 1]), ([2, 6], [9])]
    for _ in range(4):
        products.append(([rng.randrange(1, 9) for _ in range(rng.randrange(2, 5))],
                         [rng.randrange(1, 9) for _ in range(rng.randrange(2, 5))]))
    for rs, ss in products:
        xl = rng.sample(range(256), len(rs))
        yl = rng.sample(range(256), len(ss))
        table = {(xl[i], yl[j]): r * s for i, r in enumerate(rs) for j, s in enumerate(ss)}
        add(table, observed(table))
    # Exact powers of two: diagonal uniform laws give log2(k); the two-by-two
    # law {1, 2^(j+1)-1, 2^(j+1)-1, 1} gives -j on its unit cells.
    for k in [1, 2, 4, 8, 16, 32, 64, 128, 256]:
        table = {(i, (i * 7 + 3) % 256): 3 for i in range(k)}
        add(table, [(0, 3), (k - 1, ((k - 1) * 7 + 3) % 256)])
    for j in range(1, 17):
        m = 2 ** (j + 1) - 1
        add({(0, 0): 1, (0, 1): m, (1, 0): m, (1, 1): 1}, [(0, 0), (0, 1), (1, 0), (1, 1)])
    # Ratios two and one half: exactly where the evaluation changes method.
    add({(0, 0): 1, (1, 1): 1}, [(0, 0)])
    add({(0, 0): 1, (0, 1): 3, (1, 0): 3, (1, 1): 1}, [(0, 0)])
    # Upper bound attained: b occurs only with a (c = c_y), or both determine
    # each other (c = c_x = c_y); extreme rarity gives large positive values.
    add({(0, 0): 3, (0, 1): 5, (2, 2): 7}, [(0, 0), (0, 1), (2, 2), (0, 2)])
    add({(9, 4): 1, (9, 5): 1, (9, 6): 1, (8, 7): 1}, [(9, 4), (8, 7)])
    for k in [1, 2, 3, 255, 2**12, 2**20]:
        add({(0, 0): 1, (1, 1): k}, [(0, 0), (1, 1), (0, 1)])
    for k in [2, 3, 1000, 2**20]:
        add({(0, 0): 1, (0, 1): k, (1, 0): k, (1, 1): 1}, [(0, 0), (0, 1)])
    # Near independence: two-by-two laws with ad - bc = +/-1 or +/-2 make every
    # cell's c*N differ from c_x*c_y by that amount, so |PMI| ~ 1/(k^2 ln 4).
    for k in [16, 256, 4096, 2**16, 2**19]:
        for a, b, c, d in [(k + 1, k, k + 2, k + 1), (k, k + 1, k + 1, k + 2)]:
            add({(0, 0): a, (0, 1): b, (1, 0): c, (1, 1): d},
                [(0, 0), (0, 1), (1, 0), (1, 1)])
    for k in [1000, 2**15]:
        add({(3, 200): k + 2, (3, 201): k, (250, 200): k, (250, 201): k + 1},
            [(3, 200), (250, 201)])
    # A 3x3 product law with one unit moved between cells.
    base = {(a, b): (a + 1) * (b + 2) * 512 for a in range(3) for b in range(3)}
    base[(0, 0)] += 1
    base[(2, 2)] -= 1
    add(base, observed(base))
    # Ratios straddling 3/2 and 1/2, where |c*N - c_x*c_y| is near c_x*c_y/2.
    boundary = []
    for a, b, c, d in ((a, b, c, d) for a in range(1, 10) for b in range(0, 10)
                       for c in range(0, 10) for d in range(0, 10)):
        table = {(0, 0): a, (0, 1): b, (1, 0): c, (1, 1): d}
        n = a + b + c + d
        top, bottom = a * n, (a + b) * (a + c)
        if abs(2 * abs(top - bottom) - bottom) <= 1:
            boundary.append(table)
    for table in rng.sample(boundary, 40):
        add(table, [(0, 0)])
    # Seeded sweep of random laws: an observed pair, a pair of observed bytes
    # that may never co-occur, and an arbitrary pair.
    for _ in range(250):
        kx, ky = rng.choice([1, 2, 3, 4, 16, 256]), rng.choice([1, 2, 3, 4, 16, 256])
        xl = rng.sample(range(256), kx)
        yl = rng.sample(range(256), ky)
        n = rng.choice([1, 2, 5, 17, 64, 255, 300])
        dependent = rng.random() < 0.5
        table = Counter()
        for _ in range(n):
            i = rng.randrange(kx)
            j = i % ky if dependent and rng.random() < 0.8 else rng.randrange(ky)
            table[(xl[i], yl[j])] += 1
        pairs = sorted(table)
        xs = sorted({a for a, _ in table})
        ys = sorted({b for _, b in table})
        add(table, [rng.choice(pairs), (rng.choice(xs), rng.choice(ys)),
                    (rng.randrange(256), rng.randrange(256))])
    # Seeded near-product laws at moderate scale, both signs.
    for _ in range(30):
        rs = [rng.randrange(20, 400) for _ in range(rng.randrange(2, 4))]
        ss = [rng.randrange(20, 400) for _ in range(rng.randrange(2, 4))]
        table = {(i, j): r * s for i, r in enumerate(rs) for j, s in enumerate(ss)}
        cell = rng.choice(sorted(table))
        table[cell] += rng.choice([-1, 1])
        add(table, [cell, rng.choice(sorted(table))])
    return HEADER + "\n" + "\n".join(rows) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    with localcontext() as context:
        context.prec = PRECISION
        text = fixtures()
    path = ROOT / "tests/data/pointwise.tsv"
    if args.check:
        assert path.read_text() == text, "Regenerate pointwise mutual information fixtures"
    else:
        path.write_text(text)
    print(f"{'Verified' if args.check else 'Wrote'} {len(text.splitlines()) - 1} "
          "pointwise mutual information fixtures")


if __name__ == "__main__":
    main()
