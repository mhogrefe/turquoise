#!/usr/bin/env python3
# Copyright 2026 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0
"""Toom-Cook point sets and interpolation sequences, derived and checked here with exact
arithmetic (no other library's code is consulted).

A Toom-(r, s) product splits A into r blocks and B into s, so the product polynomial has
n = r + s - 1 coefficients c_0 .. c_{n-1}. A point is homogeneous, (a : b): its value is
sum c_j a^j b^(n-1-j), so infinity is (1 : 0) and 1/2 is (1 : 2), and every value is an integer
combination of the c_j. A sequence is a list of steps on named registers, each register an
integer combination of the c_j. A step computes a new register as an integer combination of
registers, optionally divided by a constant; the division must leave integer coefficients, so
it is exact for every input. A sequence is correct when it ends with registers c0 .. c{n-1}
equal to the coefficients. Run with no arguments to check every sequence and print the table.
"""
from fractions import Fraction
import sys

def point_row(p, n):
    a, b = p
    return [Fraction(a ** j * b ** (n - 1 - j)) for j in range(n)]

def closed_form(points, n):
    """The inverse of the evaluation matrix, by Gauss-Jordan over the rationals."""
    m = [point_row(p, n) + [Fraction(int(i == k)) for k in range(n)] for i, p in enumerate(points)]
    for col in range(n):
        piv = next(r for r in range(col, n) if m[r][col] != 0)
        m[col], m[piv] = m[piv], m[col]
        pv = m[col][col]
        m[col] = [x / pv for x in m[col]]
        for r in range(n):
            if r != col and m[r][col] != 0:
                f = m[r][col]
                m[r] = [x - f * y for x, y in zip(m[r], m[col])]
    return [row[n:] for row in m]

def denominators(points, n):
    from math import lcm
    inv = closed_form(points, n)
    return [lcm(*[x.denominator for x in row]) for row in inv]

class Seq:
    def __init__(self, points, n):
        self.n = n
        self.regs = {name: point_row(p, n) for name, p in points.items()}
        self.passes = 0      # linear passes over a block: one per term beyond the first, one per division
        self.divisors = set()

    def step(self, target, terms, div=1):
        """target = (sum of coef * register) / div."""
        vec = [Fraction(0)] * self.n
        for coef, name in terms:
            vec = [x + coef * y for x, y in zip(vec, self.regs[name])]
        vec = [x / div for x in vec]
        if any(x.denominator != 1 for x in vec):
            raise ValueError(f"{target}: division by {div} is not exact: {vec}")
        self.regs[target] = vec
        self.passes += max(len(terms) - 1, 0) + (div != 1)
        if div != 1:
            odd = div
            while odd % 2 == 0:
                odd //= 2
            if odd != 1:
                self.divisors.add(odd)

    def check(self):
        for j in range(self.n):
            want = [Fraction(int(k == j)) for k in range(self.n)]
            if self.regs.get(f"c{j}") != want:
                raise ValueError(f"c{j} is {self.regs.get(f'c{j}')}")
        return True

INF = (1, 0)

def toom22():
    s = Seq({"v0": (0, 1), "v1": (1, 1), "vinf": INF}, 3)
    s.step("c0", [(1, "v0")]); s.step("c2", [(1, "vinf")])
    s.step("c1", [(1, "v1"), (-1, "v0"), (-1, "vinf")])
    return s

def toom33():
    # Points 0, 1, -1, 2, inf (MCA section 1.3.3's choice).
    s = Seq({"v0": (0, 1), "v1": (1, 1), "vm1": (-1, 1), "v2": (2, 1), "vinf": INF}, 5)
    s.step("c0", [(1, "v0")]); s.step("c4", [(1, "vinf")])
    s.step("t1", [(1, "v1"), (-1, "vm1")], 2)               # c1 + c3
    s.step("t2", [(1, "v1"), (1, "vm1")], 2)                # c0 + c2 + c4
    s.step("c2", [(1, "t2"), (-1, "c0"), (-1, "c4")])
    s.step("t3", [(1, "v2"), (-1, "vm1")], 3)               # c1 + c2 + 3 c3 + 5 c4
    s.step("t4", [(1, "t3"), (-1, "t1"), (-1, "c2"), (-5, "c4")], 2)   # c3
    s.step("c3", [(1, "t4")])
    s.step("c1", [(1, "t1"), (-1, "c3")])
    return s

def toom44():
    # Points 0, 1, -1, 2, -2, 1/2, inf (Bodrato and Zanoni's set for Toom-4).
    pts = {"v0": (0, 1), "v1": (1, 1), "vm1": (-1, 1), "v2": (2, 1), "vm2": (-2, 1),
           "vh": (1, 2), "vinf": INF}
    s = Seq(pts, 7)
    s.step("c0", [(1, "v0")]); s.step("c6", [(1, "vinf")])
    # Even and odd parts at 1 and 2.
    s.step("e1", [(1, "v1"), (1, "vm1")], 2)                # c0 + c2 + c4 + c6
    s.step("o1", [(1, "v1"), (-1, "vm1")], 2)               # c1 + c3 + c5
    s.step("e2", [(1, "v2"), (1, "vm2")], 2)                # c0 + 4 c2 + 16 c4 + 64 c6
    s.step("o2", [(1, "v2"), (-1, "vm2")], 4)               # c1 + 4 c3 + 16 c5
    s.step("f1", [(1, "e1"), (-1, "c0"), (-1, "c6")])       # c2 + c4
    s.step("f2", [(1, "e2"), (-1, "c0"), (-64, "c6")], 4)   # c2 + 4 c4
    s.step("c4", [(1, "f2"), (-1, "f1")], 3)
    s.step("c2", [(1, "f1"), (-1, "c4")])
    # 1/2: 64 c0 + 32 c1 + 16 c2 + 8 c3 + 4 c4 + 2 c5 + c6; take out the known even part.
    s.step("h", [(1, "vh"), (-64, "c0"), (-16, "c2"), (-4, "c4"), (-1, "c6")], 2)  # 16 c1 + 4 c3 + c5
    s.step("g1", [(1, "o2"), (-1, "o1")], 3)                # c3 + 5 c5
    s.step("g2", [(1, "h"), (-16, "o1")], 3)                # -4 c3 - 5 c5
    s.step("g3", [(1, "g1"), (1, "g2")], -3)                # c3
    s.step("c3", [(1, "g3")])
    s.step("c5", [(1, "g1"), (-1, "c3")], 5)
    s.step("c1", [(1, "o1"), (-1, "c3"), (-1, "c5")])
    return s

SEQUENCES = {"toom22": toom22, "toom33": toom33, "toom44": toom44}

# Point sets for the variants worth considering (r x s blocks; n = r + s - 1 points).
VARIANTS = {
    "toom22 (2x2)": [(0, 1), (1, 1), INF],
    "toom32 (3x2)": [(0, 1), (1, 1), (-1, 1), INF],
    "toom33 (3x3)": [(0, 1), (1, 1), (-1, 1), (2, 1), INF],
    "toom42 (4x2)": [(0, 1), (1, 1), (-1, 1), (2, 1), INF],
    "toom43 (4x3)": [(0, 1), (1, 1), (-1, 1), (2, 1), (-2, 1), INF],
    "toom44 (4x4)": [(0, 1), (1, 1), (-1, 1), (2, 1), (-2, 1), (1, 2), INF],
    "toom53 (5x3)": [(0, 1), (1, 1), (-1, 1), (2, 1), (-2, 1), (1, 2), INF],
    "toom54 (5x4)": [(0, 1), (1, 1), (-1, 1), (2, 1), (-2, 1), (1, 2), (-1, 2), INF],
    "toom63 (6x3)": [(0, 1), (1, 1), (-1, 1), (2, 1), (-2, 1), (1, 2), (-1, 2), INF],
    "toom6h (7x6)": [(0, 1), (1, 1), (-1, 1), (2, 1), (-2, 1), (1, 2), (-1, 2), (4, 1), (-4, 1),
                     (1, 4), (-1, 4), INF],
    "toom8h (9x8)": [(0, 1), (1, 1), (-1, 1), (2, 1), (-2, 1), (1, 2), (-1, 2), (4, 1), (-4, 1),
                     (1, 4), (-1, 4), (8, 1), (-8, 1), (1, 8), (-1, 8), INF],
}

def odd_part(d):
    while d % 2 == 0:
        d //= 2
    return d

if __name__ == "__main__":
    for name, f in SEQUENCES.items():
        s = f(); s.check()
        print(f"{name}: sequence checked, {s.passes} passes, odd divisors {sorted(s.divisors)}")
    print()
    for name, pts in VARIANTS.items():
        n = len(pts)
        ds = denominators(pts, n)
        print(f"{name}: {n} points, closed-form odd denominators {sorted(set(odd_part(d) for d in ds) - {1})}")
