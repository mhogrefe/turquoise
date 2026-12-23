# Copyright 2026 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0

"""Checks the in-place Toom-4 interpolation of `limbs_product::interpolate4` with exact integers:
every intermediate value stays in its `2k + 2` limbs and never goes negative, the divisions are
exact, and the five middle coefficients come out. Run `python3 scripts/toom4_check.py`."""

import random
def run(k, m, rnd):
    W = 1 << (64*k)
    a = [rnd(W) for _ in range(3)] + [rnd(1 << (64*m))]
    b = [rnd(W) for _ in range(3)] + [rnd(1 << (64*m))]
    LIM = 1 << (64*(2*k+2))
    def chk(x):
        assert 0 <= x < LIM, x
        return x
    def ev(x, t): return sum(x[i]*t**i for i in range(4))
    e1a, o1a = a[0]+a[2], a[1]+a[3]; e1b, o1b = b[0]+b[2], b[1]+b[3]
    for v in (e1a, o1a, e1a+o1a): assert v < 1 << (64*(k+1))
    v1 = (e1a+o1a)*(e1b+o1b); vm1 = abs(e1a-o1a)*abs(e1b-o1b); neg1 = (e1a<o1a) != (e1b<o1b)
    e2a, o2a = a[0]+4*a[2], 2*a[1]+8*a[3]; e2b, o2b = b[0]+4*b[2], 2*b[1]+8*b[3]
    for v in (e2a, o2a, e2a+o2a): assert v < 1 << (64*(k+1))
    v2 = (e2a+o2a)*(e2b+o2b); vm2 = abs(e2a-o2a)*abs(e2b-o2b); neg2 = (e2a<o2a) != (e2b<o2b)
    ha = 8*a[0]+4*a[1]+2*a[2]+a[3]; hb = 8*b[0]+4*b[1]+2*b[2]+b[3]
    vh = ha*hb
    c = [sum(a[i]*b[j-i] for i in range(4) if 0 <= j-i < 4) for j in range(7)]
    for x in (v1, vm1, v2, vm2, vh): chk(x)
    c0, c6 = c[0], c[6]
    # o1 = (v1 - v(-1))/2 in vm1
    vm1 = chk(v1 + vm1) if neg1 else chk(v1 - vm1)
    assert vm1 % 2 == 0; vm1 //= 2
    v1 = chk(v1 - vm1)                      # e1
    vm2 = chk(v2 + vm2) if neg2 else chk(v2 - vm2)
    assert vm2 % 4 == 0; vm2 //= 4          # o2
    v2 = chk(v2 - 2*vm2)                    # e2
    v1 = chk(chk(v1 - c0) - c6)             # f1
    v2 = chk(chk(v2 - c0) - 64*c6); assert v2 % 4 == 0; v2 //= 4   # f2
    v2 = chk(v2 - v1); assert v2 % 3 == 0; v2 //= 3                # c4
    v1 = chk(v1 - v2)                                              # c2
    vh = chk(chk(chk(chk(vh - 64*c0) - 16*v1) - 4*v2) - c6); assert vh % 2 == 0; vh //= 2  # h
    vm2 = chk(vm2 - vm1); assert vm2 % 3 == 0; vm2 //= 3           # g1
    vm1 = chk(16*vm1); vm1 = chk(vm1 - vh); assert vm1 % 3 == 0; vm1 //= 3   # g2
    vm1 = chk(vm1 - vm2); assert vm1 % 3 == 0; vm1 //= 3           # c3
    vm2 = chk(vm2 - vm1); assert vm2 % 5 == 0; vm2 //= 5           # c5
    vh = chk(chk(vh - 4*vm1) - vm2); assert vh % 16 == 0; vh //= 16  # c1
    assert [c0, vh, v1, vm1, v2, vm2, c6] == c, ([c0, vh, v1, vm1, v2, vm2, c6], c)
R = random.Random(1)
for t in range(20000):
    k = R.randint(1, 4); m = R.randint(1, k)
    kind = R.randint(0, 2)
    rnd = (lambda W: R.randrange(W)) if kind == 0 else ((lambda W: W-1) if kind == 1 else (lambda W: R.choice([0, W-1, R.randrange(W)])))
    run(k, m, rnd)
print("ok")
