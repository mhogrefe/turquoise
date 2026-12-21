# Copyright 2026 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0

"""Differential test: Turquoise against Python's integers.

Generates requests (edge cases and seeded random ones), runs the `differential` binary on them,
computes every answer here from the mathematical definitions, and reports each disagreement.

    bazel build //tests/differential
    python3 tests/differential/check.py bazel-bin/tests/differential/differential [--seed N] [--count N]

The definitions below are written from the meaning of each operation, not from any other
library's code.
"""

import argparse
import math
import random
import subprocess
import sys

LIMB = 2**64

# Name, bits, signed. `usize` and `isize` are those of the x86-64 target.
TYPES = [
    ("u8", 8, False), ("u16", 16, False), ("u32", 32, False), ("u64", 64, False),
    ("u128", 128, False), ("usize", 64, False),
    ("i8", 8, True), ("i16", 16, True), ("i32", 32, True), ("i64", 64, True),
    ("i128", 128, True), ("isize", 64, True),
]
BY_NAME = {name: (bits, signed) for name, bits, signed in TYPES}


def type_range(name):
    bits, signed = BY_NAME[name]
    if signed:
        return -(2 ** (bits - 1)), 2 ** (bits - 1) - 1
    return 0, 2**bits - 1


def fits(name, z):
    low, high = type_range(name)
    return low <= z <= high


def wrapped(name, z):
    bits, signed = BY_NAME[name]
    r = z % 2**bits
    if signed and r >= 2 ** (bits - 1):
        r -= 2**bits
    return r


def saturated(name, z):
    low, high = type_range(name)
    return max(low, min(high, z))


def five(name, z):
    """checked, wrapping, overflowed, saturating, convertible."""
    checked = str(z) if fits(name, z) else "none"
    return f"{checked} {wrapped(name, z)} {int(not fits(name, z))} {saturated(name, z)} {int(fits(name, z))}"


def value_of(limbs):
    return sum(limb * LIMB**i for i, limb in enumerate(limbs))


def limbs_text(n):
    limbs = []
    while n > 0:
        limbs.append(n % LIMB)
        n //= LIMB
    return ",".join(map(str, limbs)) if limbs else "-"


def natural_answer(limbs):
    n = value_of(limbs)
    parts = [limbs_text(n), str((n.bit_length() + 63) // 64), str(n.bit_length())]
    parts += [five(name, n) for name, _, _ in TYPES]
    return " | ".join(parts)


def compare_answer(a_limbs, b_limbs):
    a, b = value_of(a_limbs), value_of(b_limbs)
    order = (a > b) - (a < b)
    return " ".join(map(str, [order, int(a == b), int(a < b), int(a <= b), int(a > b), int(a >= b), 1]))


def arithmetic_answer(a_limbs, b_limbs):
    a, b = value_of(a_limbs), value_of(b_limbs)
    total = limbs_text(a + b)
    checked = limbs_text(a - b) if a >= b else "none"
    difference = limbs_text(a - b) if a >= b else "-"
    return " ".join([total] * 3 + [checked, limbs_text(max(a - b, 0)), difference] + [total] * 3 + [difference] * 5)


def shift_answer(k, limbs):
    a = value_of(limbs)
    left, right = limbs_text(a << k), limbs_text(a >> k)
    return " ".join([left] * 3 + [right] * 3 + [left, right])


def round_answer(k, limbs):
    """`round_line`'s answer, from the definitions of the modes (ties to even)."""
    a = value_of(limbs)
    q, r = a >> k, a & ((1 << k) - 1)
    half = 1 << k  # compare 2 * r with 2 ^ k
    up = q + (1 if r else 0)
    if 2 * r < half:
        nearest = q
    elif 2 * r > half:
        nearest = q + 1
    else:
        nearest = q + (q & 1)

    def text(v):
        exact = v << k
        return f"{limbs_text(v)}:{(exact > a) - (exact < a)}"

    modes = [text(q), text(up), text(q), text(up), text(nearest)]
    parts = modes + [text(nearest), text(nearest)]
    for m in modes:
        parts += [m, m]
    if r == 0:
        parts += [text(q)] * 3
    return " ".join(parts)


def product_answer(a_limbs, b_limbs):
    a = value_of(a_limbs)
    return " ".join([limbs_text(a * value_of(b_limbs))] * 6 + [limbs_text(a * a)] * 3)


def quotient_answer(a_limbs, b_limbs):
    a, b = value_of(a_limbs), value_of(b_limbs)
    q, r = limbs_text(a // b), limbs_text(a % b)
    return " ".join([q] * 4 + [r] * 4 + [q, r] * 4 + [q, q, r, r] + [q, r] * 2)


def power_answer(e, limbs):
    return " ".join([limbs_text(value_of(limbs) ** e)] * 3)


def gcd_answer(a_limbs, b_limbs):
    a, b = value_of(a_limbs), value_of(b_limbs)
    g = math.gcd(a, b)
    lcm = a * b // g if g else 0
    tz = str((a & -a).bit_length() - 1) if a else "-"
    return " ".join([limbs_text(g)] * 6 + [limbs_text(lcm)] * 6 + [tz])


def root_answer(limbs):
    n = value_of(limbs)
    s = math.isqrt(n)
    c = s if s * s == n else s + 1
    checked = limbs_text(s) if s * s == n else "none"
    r = n - s * s
    return " ".join([limbs_text(s)] * 3 + [limbs_text(c)] * 3 + [checked] * 2 + [limbs_text(s), limbs_text(r)] * 3)


def digits_of(n, b):
    """The digits of `n` in base `b`, least significant first, split in halves by `b ^ (2 ^ i)`."""
    if n == 0:
        return []
    powers = [b]
    while powers[-1] * powers[-1] <= n:
        powers.append(powers[-1] * powers[-1])

    def split(x, i):  # exactly 2 ^ (i + 1) digits of x < b ^ (2 ^ (i + 1))
        if i < 0:
            return [x]
        q, r = divmod(x, powers[i])
        return split(r, i - 1) + split(q, i - 1)

    out = split(n, len(powers) - 1)
    while out and out[-1] == 0:
        out.pop()
    return out


def value_in_base(ds, b):
    if len(ds) <= 32:
        v = 0
        for d in reversed(ds):
            v = v * b + d
        return v
    m = len(ds) // 2
    return value_in_base(ds[:m], b) + b**m * value_in_base(ds[m:], b)


def digit_list_text(ds):
    return ",".join(map(str, ds)) if ds else "-"


def to_digits_answer(b, limbs):
    ds = digits_of(value_of(limbs), b)
    return f"{digit_list_text(ds)} {digit_list_text(ds[::-1])}"


def from_digits_answer(b, ds):
    if any(d >= b for d in ds):
        return "none none"
    return f"{limbs_text(value_in_base(ds, b))} {limbs_text(value_in_base(ds[::-1], b))}"


def random_base(rng):
    """Bases with a special form (10, with its 10^19 limb power; powers of 2; one below a power of
    10 or of 2, whose limb power is far from 2^64), and random ones."""
    return rng.choice([
        2, 3, 7, 10, 10, 10, 16, 36, 100, 255, 256, 1000, 2**32 - 1, 2**32, 2**32 + 1, 10**9, 10**10,
        10**19 - 1, 10**19, 10**19 + 1, 2**63, 2**64 - 1, rng.randrange(2, 64), rng.randrange(2, 2**20),
        rng.randrange(2, LIMB),
    ])


def random_digit_number(rng):
    """A number for `d`: small, or large enough for the divide-and-conquer path (30 limbs and up)
    at a few levels, or a power of the base and its neighbours."""
    kind = rng.random()
    if kind < 0.5:
        return random_limbs(rng)
    if kind < 0.85:
        return [rng.randrange(LIMB) for _ in range(rng.randrange(20, 140))]
    if kind < 0.95:
        return [rng.randrange(LIMB) for _ in range(rng.randrange(140, 700))]
    return [LIMB - 1] * rng.randrange(28, 300)


def random_digit_list(rng, b):
    """Digits for `f`: short lists, or long ones for the divide-and-conquer path (more than 16
    limb-sized groups), with zeros at the top, all digits at b - 1, or one digit too large."""
    kind = rng.random()
    if kind < 0.4:
        count = rng.randrange(0, 40)
    elif kind < 0.9:
        count = rng.randrange(40, 1500)
    else:
        count = rng.randrange(1500, 6000)
    top = rng.random()
    if top < 0.15:
        ds = [b - 1] * count
    else:
        ds = [rng.randrange(b) for _ in range(count)]
    if rng.random() < 0.2:
        ds += [0] * rng.randint(1, 40)
    if ds and rng.random() < 0.1:
        ds[rng.randrange(len(ds))] = rng.choice([b, b + 1, LIMB - 1]) if b < LIMB - 1 else LIMB - 1
    return ds


ALPHABET_36 = "0123456789abcdefghijklmnopqrstuvwxyz"
ALPHABET_62 = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"


def text_in_base(n, b):
    if n == 0:
        return "0"
    if b == 10:
        return str(n)
    alphabet = ALPHABET_36 if b <= 36 else ALPHABET_62
    return "".join(alphabet[d] for d in reversed(digits_of(n, b)))


def to_text_answer(b, limbs):
    n = value_of(limbs)
    return f"{text_in_base(n, b)} {n} [{n:>8}] {n:08}"


def char_value(c, b):
    """The digit `c` stands for in base `b`, or None."""
    if b <= 36:
        i = ALPHABET_36.find(c.lower()) if c.isascii() else -1
    else:
        i = ALPHABET_62.find(c) if c.isascii() else -1
    return i if 0 <= i < b else None


def from_text_answer(b, text):
    values = [char_value(c, b) for c in text]
    if not text or None in values:
        first = "none"
    else:
        first = limbs_text(value_in_base(values[::-1], b))
    body = text[1:] if text.startswith("+") else text
    second = limbs_text(int(body)) if body and all(c in "0123456789" for c in body) else "err"
    return f"{first} {second}"


def random_text(rng, b):
    """Text for `u`: a number shown in base `b` (or another base), with leading zeros, letters in the
    other case, a `+` in front, or one byte from just outside a range of digits."""
    n = value_of(random_digit_number(rng)) if rng.random() < 0.5 else value_of(random_limbs(rng))
    text = text_in_base(n, rng.choice([b, b, b, 10, 36, 62]))
    pick = rng.random()
    if pick < 0.15:
        text = "0" * rng.randint(1, 5) + text
    elif pick < 0.3:
        text = text.upper() if rng.random() < 0.5 else text.lower()
    elif pick < 0.4:
        text = "+" + text
    elif pick < 0.55 and text:
        i = rng.randrange(len(text) + 1)
        text = text[:i] + rng.choice("+-_/:@[`{.ZzAa9") + text[i:]
    elif pick < 0.6:
        text = rng.choice(["", "+", "++1", "-0", "0", "00"])
    return text


def random_root(rng):
    """A number for `o`: of up to 60 limbs, often a square, one off a square, or just below the
    next one (the largest remainder), or near a power of 2."""
    kind = rng.random()
    if kind < 0.2:
        return random_limbs(rng)
    bits = rng.choice([rng.randrange(1, 140), rng.randrange(120, 600), rng.randrange(500, 3900)])
    if kind < 0.3:
        n = (1 << bits) + rng.choice([-2, -1, 0, 1])
        return limbs_of(max(n, 0))
    s = rng.getrandbits(bits // 2 + 1) | (1 << (bits // 2))
    if rng.random() < 0.3:
        s = (1 << (bits // 2 + 1)) - 1 - rng.randrange(3)
    choice = rng.random()
    if choice < 0.25:
        n = s * s
    elif choice < 0.4:
        n = s * s - 1
    elif choice < 0.55:
        n = s * s + 1
    elif choice < 0.7:
        n = s * s + 2 * s
    else:
        n = s * s + rng.randrange(2 * s + 1)
    return limbs_of(n)


def random_gcd_pair(rng):
    """Two numbers, often with a large common factor: a random number, a power of 2 (to test the
    shared trailing zeros, sometimes past a limb), or a product of both."""
    a, b = random_pair(rng)
    r = rng.random()
    if r < 0.25:
        # Many limbs, so that word rounds run: a common factor, near-equal values, or Fibonacci
        # neighbours, whose remainder sequence is the longest.
        x = rng.getrandbits(rng.randrange(1, 3000))
        y = rng.getrandbits(rng.randrange(1, 3000))
        kind = rng.randrange(4)
        if kind == 1:
            g = rng.getrandbits(rng.randrange(1, 1500)) << rng.randrange(100)
            x, y = x * g, y * g
        elif kind == 2:
            y = x + rng.getrandbits(rng.randrange(1, 200))
        elif kind == 3:
            n = rng.randrange(100, 3000)
            x, y = 0, 1
            for _ in range(n):
                x, y = y, x + y
        return limbs_of(x), limbs_of(y)
    if r < 0.7:
        g = rng.choice([value_of(random_limbs(rng)[:3]), 1 << rng.randrange(200), value_of(random_limbs(rng)[:2]) << rng.randrange(150)])
        a, b = limbs_of(value_of(a[:3]) * g), limbs_of(value_of(b[:3]) * g)
    return a, b


def div_round_answer(exact, a_limbs, b_limbs):
    """`div_round_line`'s answer, from the definitions of the modes (ties to even)."""
    a, b = value_of(a_limbs), value_of(b_limbs)
    q, r = divmod(a, b)
    up = q + (1 if r else 0)
    if 2 * r < b:
        nearest = q
    elif 2 * r > b:
        nearest = q + 1
    else:
        nearest = q + (q & 1)

    def text(v):
        product = v * b
        return f"{limbs_text(v)}:{(product > a) - (product < a)}"

    modes = [text(q), text(up), text(q), text(up), text(nearest)]
    parts = list(modes)
    for m in modes:
        parts += [m] * 5
    if exact:
        parts += [text(q)] * 6 + [limbs_text(q)] * 6
    return " ".join(parts)


def random_exact_division(rng):
    """A divisor and a dividend that it often divides, at sizes that reach each of exact
    division's methods: one odd limb under a long dividend (Jebelean's loop), divisors of 2 to
    about 100 limbs with quotients shorter and longer than them (the multi-limb rows, and long
    division past Azurite's ranges), and divisors with trailing zeros, sometimes past a limb."""
    words = lambda k: [rng.choice([0, LIMB - 1, 2**63, 1, rng.randrange(LIMB)]) for _ in range(k)]
    shape = rng.random()
    if shape < 0.3:
        b = rng.randrange(1, LIMB) | 1
        q = value_of(words(rng.randint(1, 40)))
    else:
        b = value_of(words(rng.randint(1, 100)) + [rng.randrange(1, LIMB)]) | 1
        q = value_of(words(rng.choice([1, 2, 3, rng.randint(1, 20), rng.randint(1, 150)])))
    if rng.random() < 0.3:
        b <<= rng.choice([1, 63, 64, 65, rng.randrange(200)])
    a = b * q
    if rng.random() < 0.25:
        a += rng.choice([1, b - 1, b // 2, rng.randrange(b)])
    return limbs_of(a), limbs_of(b), 1 if a % b == 0 else 0


def random_division(rng):
    """A dividend and a nonzero divisor. Half are `b * q + r` with limbs of `b` and `q` drawn
    from 0, all ones, the top bit alone and random words, so that estimates of `2 ^ 64 - 1`,
    remainders whose top limbs equal the divisor's, and add-backs all come up."""
    if rng.random() < 0.5:
        a, b = random_pair(rng)
        if value_of(b) == 0:
            b = [rng.randrange(1, LIMB)]
        return a, b
    words = lambda k: [rng.choice([0, LIMB - 1, 2**63, 1, rng.randrange(LIMB)]) for _ in range(k)]
    b_limbs = words(rng.randint(1, 6)) + [rng.choice([LIMB - 1, 2**63, 1, rng.randrange(1, LIMB)])]
    b = value_of(b_limbs)
    q = value_of(words(rng.randint(1, 6)))
    r = rng.choice([0, b - 1, rng.randrange(b)])
    return limbs_of(b * q + r), b_limbs


def shifted(a, k):
    """`a * 2 ^ k` for `k ≥ 0`, else `a / 2 ^ -k` rounded down."""
    if a == 0:
        return 0
    return a << k if k >= 0 else a >> -k


def rounded_right(a, k):
    """The five modes' answers for `a / 2 ^ k` with `k ≥ 0`, and whether it is exact."""
    if k <= a.bit_length() + 1:
        q, r = a >> k, a & ((1 << k) - 1)
        half_cmp = (2 * r > (1 << k)) - (2 * r < (1 << k))
    else:  # `a < 2 ^ (k - 1)`: the quotient is 0 and less than half is left
        q, r, half_cmp = 0, a, -1
    up = q + (1 if r else 0)
    nearest = q if half_cmp < 0 else q + 1 if half_cmp > 0 else q + (q & 1)

    def text(v):
        if v == 0:
            order = -1 if a > 0 else 0
        elif k > a.bit_length() + 1:
            order = 1
        else:
            exact = v << k
            order = (exact > a) - (exact < a)
        return f"{limbs_text(v)}:{order}"

    return [text(q), text(up), text(q), text(up), text(nearest)], r == 0


def signed_answer(k, limbs):
    """`signed_line`'s answer."""
    a = value_of(limbs)
    big = abs(k) > 100_000 and a != 0
    left_ok, right_ok = not (big and k >= 0), not (big and k < 0)
    left = limbs_text(shifted(a, k)) if left_ok else None
    right = limbs_text(shifted(a, -k)) if right_ok else None
    parts = ([left] * 3 if left_ok else ["-"] * 3) + ([right] * 3 if right_ok else ["-"] * 3)
    fits64 = -2**63 <= k < 2**63
    parts += [left] * 3 + [right] * 3 if fits64 and left_ok and right_ok else ["-"] * 6
    if k >= 0:
        parts += [right] * 3 + ([left] * 3 if left_ok else ["-"] * 3)
    else:
        parts += ["-"] * 6

    def round_by(j):
        """`shr_round` by a signed `j`: five modes, and whether Exact is printed."""
        if j < 0:
            return [f"{limbs_text(shifted(a, -j))}:0"] * 5, True
        return rounded_right(a, j)

    nearest = []
    for ok, j in ((right_ok, k), (left_ok, -k)):
        if not ok:
            parts += ["-"] * 15
            continue
        modes, exact = round_by(j)
        for m in modes:
            parts += [m] * 3
        if exact:
            parts += [modes[0]] * 3
        nearest.append(modes[4])
    parts += nearest if fits64 and left_ok and right_ok else ["-"] * 2
    return " ".join(parts)


def random_signed_shift(rng):
    """Small amounts of either sign, limb boundaries, and huge ones, past 2 ^ 64 too."""
    pick = rng.random()
    if pick < 0.3:
        k = rng.choice([0, 1, 63, 64, 65, 127, 128, 129, 191, 192, 256])
    elif pick < 0.8:
        k = rng.randrange(400)
    elif pick < 0.9:
        k = rng.choice([100_001, 2**32, 2**63 - 1, 2**63, 2**64 - 1, 2**64, 2**64 + 1, 2**100, 2**127 - 1])
    else:
        return -2**127
    return k if rng.random() < 0.5 else -k


def random_round(rng):
    """A shift amount and a number whose low bits are often exactly half, all zero, or one off."""
    k = random_shift(rng) if rng.random() < 0.8 else rng.randrange(4)
    high = value_of(random_limbs(rng))
    pick = rng.random()
    if pick < 0.2:
        low = 0
    elif pick < 0.45 and k > 0:
        low = 1 << (k - 1)
    elif pick < 0.55 and k > 0:
        low = (1 << (k - 1)) + rng.choice([-1, 1])
    else:
        low = rng.randrange(1 << k)
    return k, limbs_of((high << k) + low)


def logic_answer(a_limbs, b_limbs):
    a, b = value_of(a_limbs), value_of(b_limbs)
    parts = [limbs_text(a & b)] * 3 + [limbs_text(a | b)] * 3 + [limbs_text(a ^ b)] * 3
    for i in range(a.bit_length() + 2):
        bit = 1 << i
        assigned = a | bit if i % 3 == 0 else a & ~bit
        parts.append(f"{(a >> i) & 1}:{limbs_text(a | bit)}:{limbs_text(a & ~bit)}:{limbs_text(a ^ bit)}:{limbs_text(assigned)}")
    parts += [limbs_text(a & b)] * 3 + [limbs_text(a | b)] * 3 + [limbs_text(a ^ b)] * 3
    return " ".join(parts)


def limb_answer(d, limbs):
    a = value_of(limbs)
    return f"{limbs_text(a * d)} {limbs_text(a // d)} {a % d}"


def random_shift(rng):
    """Amounts around limb boundaries, small ones, and (for zero only) huge ones."""
    pick = rng.random()
    if pick < 0.4:
        return rng.choice([0, 1, 63, 64, 65, 127, 128, 129, 191, 192, 255, 256, 320])
    if pick < 0.9:
        return rng.randrange(400)
    return rng.randrange(1000, 5000)


def into_answer(name, v):
    if not BY_NAME[name][1]:
        return limbs_text(v)
    checked = limbs_text(v) if v >= 0 else "none"
    return f"{checked} {limbs_text(max(v, 0))} {int(v >= 0)}"


# ---- Inputs

def interesting_values():
    """0, 1, and each power of 2 up to 2 ^ 260 with its neighbours."""
    values = {0, 1, 2}
    for k in range(1, 261):
        for d in (-1, 0, 1):
            values.add(2**k + d)
    return sorted(values)


def random_limbs(rng):
    count = rng.choice([0, 1, 1, 2, 2, 2, 3, 4, 5, 8])
    kind = rng.random()
    limbs = []
    for _ in range(count):
        if kind < 0.3:
            limbs.append(rng.choice([0, 1, LIMB - 1, LIMB // 2, rng.randrange(LIMB)]))
        else:
            limbs.append(rng.randrange(LIMB))
    if rng.random() < 0.2:
        limbs += [0] * rng.randint(1, 3)  # trailing zeros, which must be trimmed
    return limbs


def limbs_of(n):
    limbs = []
    while n > 0:
        limbs.append(n % LIMB)
        n //= LIMB
    return limbs


def random_in(rng, name):
    low, high = type_range(name)
    pick = rng.random()
    if pick < 0.3:
        return rng.choice([low, high, 0, low + 1, high - 1, -1 if low < 0 else 1])
    if pick < 0.6:
        bits = rng.randint(0, BY_NAME[name][0])
        v = rng.randrange(2**bits) if bits else 0
        if low < 0 and rng.random() < 0.5:
            v = -v
        return max(low, min(high, v))
    return rng.randint(low, high)


def random_pair(rng):
    """Two limb lists: often equal numbers, neighbours, or values near a power of 2^64, which make
    carries and borrows run through every limb."""
    pick = rng.random()
    if pick < 0.2:
        a = random_limbs(rng)
        return a, limbs_of(value_of(a)) + [0] * rng.randint(0, 2)  # the same number
    if pick < 0.4 and value_of(a := random_limbs(rng)) > 0:
        return a, limbs_of(value_of(a) + rng.choice([-1, 1]))  # a neighbour
    if pick < 0.6:
        k = rng.randint(1, 5)
        a = [LIMB - 1] * k  # all ones: a carry runs through
        return (a, [rng.randint(1, 3)]) if rng.random() < 0.5 else ([rng.randint(1, 3)], a)
    if pick < 0.7:
        k = rng.randint(1, 5)
        return [0] * k + [1], [rng.randint(1, 3)]  # a borrow runs through
    return random_limbs(rng), random_limbs(rng)


def requests(rng, count):
    """Pairs of (request line, expected answer)."""
    out = []
    for n in interesting_values():
        limbs = limbs_of(n)
        out.append((f"n {' '.join(map(str, limbs))}", natural_answer(limbs)))
    for _ in range(count):
        limbs = random_limbs(rng)
        out.append((f"n {' '.join(map(str, limbs))}", natural_answer(limbs)))
    for _ in range(count):
        a, b = random_pair(rng)
        out.append((f"c {' '.join(map(str, a))} ; {' '.join(map(str, b))}", compare_answer(a, b)))
    for _ in range(count):
        a, b = random_pair(rng)
        out.append((f"a {' '.join(map(str, a))} ; {' '.join(map(str, b))}", arithmetic_answer(a, b)))
    for _ in range(count):
        limbs, k = random_limbs(rng), random_shift(rng)
        out.append((f"s {k} {' '.join(map(str, limbs))}", shift_answer(k, limbs)))
    for _ in range(count):
        k, limbs = random_round(rng)
        exact = 1 if value_of(limbs) % (1 << k) == 0 else 0
        out.append((f"r {k} {exact} {' '.join(map(str, limbs))}", round_answer(k, limbs)))
    for _ in range(count):
        a, b = random_pair(rng)
        if rng.random() < 0.15:  # all ones times all ones: every row carries as far as it can
            a, b = [LIMB - 1] * rng.randint(1, 6), [LIMB - 1] * rng.randint(1, 6)
        out.append((f"x {' '.join(map(str, a))} ; {' '.join(map(str, b))}", product_answer(a, b)))
    for _ in range(count):
        a, b = random_division(rng)
        out.append((f"v {' '.join(map(str, a))} ; {' '.join(map(str, b))}", quotient_answer(a, b)))
    for _ in range(count // 2):
        a, b, e = random_exact_division(rng)
        out.append((f"e {e} {' '.join(map(str, a))} ; {' '.join(map(str, b))}", div_round_answer(e, a, b)))
    for _ in range(count // 2):
        a, b = random_gcd_pair(rng)
        out.append((f"g {' '.join(map(str, a))} ; {' '.join(map(str, b))}", gcd_answer(a, b)))
    for _ in range(count // 2):
        limbs = random_root(rng)
        out.append((f"o {' '.join(map(str, limbs))}", root_answer(limbs)))
    for _ in range(count // 4):
        b, limbs = random_base(rng), random_digit_number(rng)
        if rng.random() < 0.1:  # a power of the base, and its neighbours
            limbs = limbs_of(b ** rng.randrange(0, 600) + rng.choice([-1, 0, 1]))
        out.append((f"d {b} {' '.join(map(str, limbs))}", to_digits_answer(b, limbs)))
    for _ in range(count // 4):
        b = random_base(rng)
        ds = random_digit_list(rng, b)
        out.append((f"f {b} {' '.join(map(str, ds))}", from_digits_answer(b, ds)))
    for _ in range(count // 4):
        b = rng.choice([2, 8, 10, 10, 16, 36, 37, 62, rng.randint(2, 62)])
        limbs = random_digit_number(rng)
        out.append((f"b {b} {' '.join(map(str, limbs))}", to_text_answer(b, limbs)))
    for _ in range(count // 4):
        b = rng.choice([2, 8, 10, 10, 16, 36, 37, 62, rng.randint(2, 62)])
        text = random_text(rng, b)
        out.append((f"u {b} {text}", from_text_answer(b, text)))
    for _ in range(count // 4):
        limbs = random_limbs(rng)[:3]
        e = rng.choice([0, 1, 2, 3, rng.randrange(64), rng.randrange(300)])
        out.append((f"w {e} {' '.join(map(str, limbs))}", power_answer(e, limbs)))
    for e in (2**64 - 1, 2**63, 12345678901234):  # 0 and 1 to any power
        for limbs in ([], [1]):
            out.append((f"w {e} {' '.join(map(str, limbs))}", power_answer(e, limbs)))
    for _ in range(count):
        k = random_signed_shift(rng)
        limbs = random_round(rng)[1] if 0 <= k < 400 and rng.random() < 0.5 else random_limbs(rng)
        if abs(k) < 400 and k < 0 and rng.random() < 0.5:
            limbs = limbs_of(value_of(limbs) << -k | (rng.choice([0, 1 << (-k - 1)]) if k < 0 else 0))
        out.append((f"t {k} {' '.join(map(str, limbs))}", signed_answer(k, limbs)))
    for k in (2**64, 2**100, -2**127, 2**127 - 1, -2**64):  # zero moves any distance
        out.append((f"t {k}", signed_answer(k, [])))
    for _ in range(count // 4):
        a, b = random_pair(rng)
        a, b = a[:4], b[:4]  # bit access is checked at every index, so keep numbers short
        out.append((f"l {' '.join(map(str, a))} ; {' '.join(map(str, b))}", logic_answer(a, b)))
    for _ in range(count):
        limbs = random_limbs(rng)
        d = rng.choice([1, 2, 3, 10, 2**32, 2**63, 2**63 + 1, LIMB - 1, rng.randrange(1, LIMB), rng.randrange(1, 2**20)])
        out.append((f"m {d} {' '.join(map(str, limbs))}", limb_answer(d, limbs)))
    for k in (2**32 - 1, 2**40):  # zero moves any distance without allocating
        out.append((f"s {k}", shift_answer(k, [])))
    for name, _, _ in TYPES:
        for _ in range(count // 10 + 10):
            v = random_in(rng, name)
            out.append((f"p {name} {v}", into_answer(name, v)))
    for source, _, _ in TYPES:
        for target, _, _ in TYPES:
            for _ in range(count // 50 + 5):
                v = random_in(rng, source)
                out.append((f"q {source} {target} {v}", five(target, v)))
    return out


def main():
    sys.set_int_max_str_digits(0)
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("binary")
    parser.add_argument("--seed", type=int, default=0)
    parser.add_argument("--count", type=int, default=2000)
    args = parser.parse_args()

    cases = requests(random.Random(args.seed), args.count)
    text = "".join(line + "\n" for line, _ in cases)
    run = subprocess.run([args.binary], input=text, capture_output=True, text=True, check=False)
    if run.returncode != 0:
        print(f"the binary failed with status {run.returncode}:\n{run.stderr}", file=sys.stderr)
        return 1
    answers = run.stdout.splitlines()
    if len(answers) != len(cases):
        print(f"expected {len(cases)} answers, got {len(answers)}", file=sys.stderr)
        return 1
    wrong = [(line, want, got) for (line, want), got in zip(cases, answers) if want != got]
    for line, want, got in wrong[:20]:
        print(f"request:  {line}\nexpected: {want}\ngot:      {got}\n")
    print(f"{len(cases)} requests, {len(wrong)} disagreements (seed {args.seed})")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
