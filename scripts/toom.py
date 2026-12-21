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

    def step(self, target, terms, div=1, signed=False):
        """target = (sum of coef * register) / div. A signed step may go negative: its registers
        are kept in two's complement, where adding, multiplying by a constant, dividing exactly by
        an odd constant and shifting right arithmetically all stay exact."""
        vec = [Fraction(0)] * self.n
        for i, (coef, name) in enumerate(terms):
            vec = [x + coef * y for x, y in zip(vec, self.regs[name])]
            # Every partial result is a nonnegative combination of the coefficients, which are
            # nonnegative, so the arithmetic stays unsigned (the point values themselves may be
            # signed: a signed register is used only as a whole term).
            if not signed and i > 0 and any(x < 0 for x in vec):
                raise ValueError(f"{target}: partial result {vec} can be negative")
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
                self.divisors.add(abs(odd))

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
    s.step("g2", [(16, "o1"), (-1, "h")], 3)                # 4 c3 + 5 c5
    s.step("g3", [(1, "g2"), (-1, "g1")], 3)                # c3
    s.step("c3", [(1, "g3")])
    s.step("c5", [(1, "g1"), (-1, "c3")], 5)
    s.step("c1", [(1, "o1"), (-1, "c3"), (-1, "c5")])
    return s

def sym5(s, f1, f4, g4, f16, g16, out):
    """Solves for u_0 .. u_4 (named by `out`) from F(t) = sum u_i t^i at t = 1, 4, 16 and
    G(t) = sum u_i t^(4-i) at t = 4, 16 (that is, F at 1/4 and 1/16, scaled). F + G is symmetric
    in (u_0, u_4) and (u_1, u_3), F - G antisymmetric, so the system splits in a 3 x 3 for
    a = u_0 + u_4, b = u_1 + u_3, c = u_2 and a 2 x 2 for d = u_4 - u_0, e = u_3 - u_1."""
    t = lambda name: f"{out[0]}_{name}"
    s.step(t("s4"), [(1, f4), (1, g4)])                          # 257 a + 68 b + 32 c
    s.step(t("d4"), [(1, f4), (-1, g4)], 15, signed=True)        # 17 d + 4 e
    s.step(t("s16"), [(1, f16), (1, g16)])                       # 65537 a + 4112 b + 512 c
    s.step(t("d16"), [(1, f16), (-1, g16)], 255, signed=True)    # 257 d + 16 e
    s.step(t("d"), [(1, t("d16")), (-4, t("d4"))], 189, signed=True)
    s.step(t("e"), [(1, t("d4")), (-17, t("d"))], 4, signed=True)
    s.step(t("z1"), [(1, t("s4")), (-32, f1)], 9)                # 25 a + 4 b
    s.step(t("z2"), [(1, t("s16")), (-512, f1)], 225)            # 289 a + 16 b
    s.step(t("a"), [(1, t("z2")), (-4, t("z1"))], 189)
    s.step(t("b"), [(1, t("z1")), (-25, t("a"))], 4)
    s.step(out[2], [(1, f1), (-1, t("a")), (-1, t("b"))])
    s.step(out[0], [(1, t("a")), (-1, t("d"))], 2, signed=True)
    s.step(out[4], [(1, t("a")), (1, t("d"))], 2, signed=True)
    s.step(out[1], [(1, t("b")), (-1, t("e"))], 2, signed=True)
    s.step(out[3], [(1, t("b")), (1, t("e"))], 2, signed=True)

def toom66():
    # Points 0, ±1, ±2, ±4, ±1/2, ±1/4, and no infinity: 11 points for 6 x 6 blocks. The even
    # and odd parts of each pair give two systems of the same shape, solved by sym5.
    pts = {"v0": (0, 1)}
    for x in (1, 2, 4):
        pts[f"v{x}"] = (x, 1); pts[f"vm{x}"] = (-x, 1)
    for x in (2, 4):
        pts[f"w{x}"] = (1, x); pts[f"wm{x}"] = (1, -x)
    s = Seq(pts, 11)
    s.step("c0", [(1, "v0")])
    for x in (1, 2, 4):
        s.step(f"E{x}", [(1, f"v{x}"), (1, f"vm{x}")], 2)
        s.step(f"O{x}", [(1, f"v{x}"), (-1, f"vm{x}")], 2 * x)
    for x in (2, 4):
        s.step(f"Eq{x}", [(1, f"w{x}"), (1, f"wm{x}")], 2)
        s.step(f"Oq{x}", [(1, f"w{x}"), (-1, f"wm{x}")], 2 * x)
    # Even coefficients: c2 .. c10 as u_0 .. u_4.
    s.step("F1", [(1, "E1"), (-1, "c0")])
    s.step("F4", [(1, "E2"), (-1, "c0")], 4)
    s.step("F16", [(1, "E4"), (-1, "c0")], 16)
    s.step("G4", [(1, "Eq2"), (-2 ** 10, "c0")])
    s.step("G16", [(1, "Eq4"), (-4 ** 10, "c0")])
    sym5(s, "F1", "F4", "G4", "F16", "G16", ["c2", "c4", "c6", "c8", "c10"])
    # Odd coefficients: c1 .. c9, already in shape.
    sym5(s, "O1", "O2", "Oq2", "O4", "Oq4", ["c1", "c3", "c5", "c7", "c9"])
    return s

SEQUENCES = {"toom22": toom22, "toom33": toom33, "toom44": toom44, "toom66": toom66}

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
    "toom66 (6x6)": [(0, 1), (1, 1), (-1, 1), (2, 1), (-2, 1), (1, 2), (-1, 2), (4, 1), (-4, 1),
                     (1, 4), (-1, 4)],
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
