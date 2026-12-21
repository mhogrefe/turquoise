// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! The unproved prototype of the multiplication ladder (docs/MUL_PLAN.md, milestone 1).
//!
//! `mul_proto test` checks every variant against the proved schoolbook `limbs_mul::mul` on
//! pseudo-random operands of many lengths, with low thresholds so that the recursion runs at
//! small sizes too. `mul_proto time [variant]` times balanced products of several lengths.
//!
//! Every product is written into an output slice; each variant carves its temporaries out of
//! a scratch slice, which the top level allocates once. All interpolation registers are
//! nonnegative combinations of the product's coefficients (checked by `scripts/toom.py`), so the
//! arithmetic is unsigned; only the values at negative points carry a sign.

use std::time::Instant;

// ---- Small kernels on slices

/// `r = a + b`, all of one length; returns the carry.
fn add_n(r: &mut [u64], a: &[u64], b: &[u64]) -> u64 {
    let mut carry = false;
    let mut i = 0;
    while i < r.len() {
        let (s, c) = a[i].carrying_add(b[i], carry);
        r[i] = s;
        carry = c;
        i += 1;
    }
    carry as u64
}

/// `r += b`, `b` no longer than `r`, the carry run up through `r`; returns the carry out of `r`.
fn add_assign(r: &mut [u64], b: &[u64]) -> u64 {
    let mut carry = false;
    let mut i = 0;
    while i < b.len() {
        let (s, c) = r[i].carrying_add(b[i], carry);
        r[i] = s;
        carry = c;
        i += 1;
    }
    while carry && i < r.len() {
        let (s, c) = r[i].overflowing_add(1);
        r[i] = s;
        carry = c;
        i += 1;
    }
    carry as u64
}

/// `r -= b`, `b` no longer than `r`; returns the borrow out of `r`.
fn sub_assign(r: &mut [u64], b: &[u64]) -> u64 {
    let mut borrow = false;
    let mut i = 0;
    while i < b.len() {
        let (d, c) = r[i].borrowing_sub(b[i], borrow);
        r[i] = d;
        borrow = c;
        i += 1;
    }
    while borrow && i < r.len() {
        let (d, c) = r[i].overflowing_sub(1);
        r[i] = d;
        borrow = c;
        i += 1;
    }
    borrow as u64
}

/// `r = b - r`, of one length (the reversed subtraction); returns the borrow.
fn rsub_assign(r: &mut [u64], b: &[u64]) -> u64 {
    let mut borrow = false;
    let mut i = 0;
    while i < r.len() {
        let (d, c) = b[i].borrowing_sub(r[i], borrow);
        r[i] = d;
        borrow = c;
        i += 1;
    }
    borrow as u64
}

/// Adds `c` into `r` from limb `at`, as much of `c` as fits; the limbs of `c` that don't fit must
/// be zero (the caller knows the sum fits).
fn add_at(r: &mut [u64], at: usize, c: &[u64]) {
    let room = r.len() - at;
    let n = if c.len() < room { c.len() } else { room };
    add_assign(&mut r[at..], &c[..n]);
}

/// `r[0..n] += a * y`, `n = a.len()`; returns the carry limb.
fn addmul_1(r: &mut [u64], a: &[u64], y: u64) -> u64 {
    let mut carry: u64 = 0;
    let mut i = 0;
    while i < a.len() {
        let (lo, hi) = a[i].carrying_mul_add(y, carry, r[i]);
        r[i] = lo;
        carry = hi;
        i += 1;
    }
    carry
}

/// `r[0..n] -= a * y`; returns the limb still owed.
fn submul_1(r: &mut [u64], a: &[u64], y: u64) -> u64 {
    let mut carry: u64 = 0;
    let mut i = 0;
    while i < a.len() {
        let (lo, hi) = a[i].carrying_mul(y, carry);
        let (d, b) = r[i].overflowing_sub(lo);
        r[i] = d;
        carry = hi + b as u64;
        i += 1;
    }
    carry
}

/// `r -= a * y` through all of `r` (a no longer than r); the result must stay nonnegative.
fn submul_assign(r: &mut [u64], a: &[u64], y: u64) {
    let n = a.len();
    let owed = submul_1(&mut r[..n], a, y);
    if n < r.len() {
        let one = [owed];
        sub_assign(&mut r[n..], &one);
    }
}

/// `r += a * y` through all of `r`.
fn addmul_assign(r: &mut [u64], a: &[u64], y: u64) {
    let n = a.len();
    let carry = addmul_1(&mut r[..n], a, y);
    if n < r.len() {
        let one = [carry];
        add_assign(&mut r[n..], &one);
    }
}

/// `r = a * y`, `r` one longer than `a`.
fn mul_1(r: &mut [u64], a: &[u64], y: u64) {
    let mut carry: u64 = 0;
    let mut i = 0;
    while i < a.len() {
        let (lo, hi) = a[i].carrying_mul(y, carry);
        r[i] = lo;
        carry = hi;
        i += 1;
    }
    r[a.len()] = carry;
}

/// `r >>= s` for `0 < s < 64`.
fn shr_assign(r: &mut [u64], s: u32) {
    let n = r.len();
    let mut i = 0;
    while i + 1 < n {
        r[i] = (r[i] >> s) | (r[i + 1] << (64 - s));
        i += 1;
    }
    r[n - 1] >>= s;
}

/// `r = a + 2 b` with `b` no longer than `a`, `r` one longer than `a`.
fn addlsh1(r: &mut [u64], a: &[u64], b: &[u64]) {
    let mut carry: u64 = 0; // 0, 1 or 2
    let mut prev: u64 = 0;
    let mut i = 0;
    while i < a.len() {
        let bi = if i < b.len() { b[i] } else { 0 };
        let shifted = (bi << 1) | (prev >> 63);
        prev = bi;
        let (s1, c1) = a[i].overflowing_add(shifted);
        let (s2, c2) = s1.overflowing_add(carry);
        r[i] = s2;
        carry = c1 as u64 + c2 as u64;
        i += 1;
    }
    r[a.len()] = (prev >> 63) + carry;
}

/// The inverse of an odd `d` modulo `2 ^ 64`.
fn inverse(d: u64) -> u64 {
    let mut x = d;
    let mut i = 0;
    while i < 5 {
        x = x.wrapping_mul(2u64.wrapping_sub(d.wrapping_mul(x)));
        i += 1;
    }
    x
}

/// `r /= d` for an odd `d` that divides `r` (Jebelean's exact division).
fn div_exact_assign(r: &mut [u64], d: u64, dinv: u64) {
    let mut borrow: u64 = 0;
    let mut i = 0;
    while i < r.len() {
        let (x, b) = r[i].overflowing_sub(borrow);
        let q = x.wrapping_mul(dinv);
        r[i] = q;
        let (_, hi) = q.carrying_mul(d, 0);
        borrow = hi + b as u64;
        i += 1;
    }
}

/// Whether `a ≥ b`, `b` no longer than `a`.
fn ge(a: &[u64], b: &[u64]) -> bool {
    let mut i = a.len();
    while i > b.len() {
        i -= 1;
        if a[i] != 0 {
            return true;
        }
    }
    while i > 0 {
        i -= 1;
        if a[i] != b[i] {
            return a[i] > b[i];
        }
    }
    true
}

/// `r = |a − b|`, `b` no longer than `a`, `r` as long as `a`; returns whether `a ≥ b`.
fn abs_diff(r: &mut [u64], a: &[u64], b: &[u64]) -> bool {
    if ge(a, b) {
        r.copy_from_slice(a);
        sub_assign(r, b);
        true
    } else {
        // b > a: the limbs of a above b's length are zero.
        let n = b.len();
        r[..n].copy_from_slice(b);
        sub_assign(&mut r[..n], &a[..n]);
        let mut i = n;
        while i < r.len() {
            r[i] = 0;
            i += 1;
        }
        false
    }
}

/// `r = a ± b` by `positive`: `a + b`, or `a − b` (which must be nonnegative), of one length.
fn add_signed(r: &mut [u64], a: &[u64], b: &[u64], positive: bool) {
    r.copy_from_slice(a);
    if positive {
        add_assign(r, b);
    } else {
        sub_assign(r, b);
    }
}

// ---- Schoolbook

/// `r[0..n+2] += a · (y₀ + y₁ W)` where `r[n]` and `r[n+1]` are zero on entry, `n = a.len()`:
/// two rows in one pass. `t0` is the column `i`, `t1` the pending value of column `i + 1`.
fn addmul_2(r: &mut [u64], a: &[u64], y0: u64, y1: u64) {
    let mut c0: u64 = 0;
    let mut c1: u64 = 0;
    let mut i = 0;
    while i < a.len() {
        let x = a[i] as u128;
        let t0 = x * (y0 as u128) + (r[i] as u128) + (c0 as u128);
        r[i] = t0 as u64;
        let t1 = x * (y1 as u128) + (t0 >> 64) + (c1 as u128);
        c0 = t1 as u64;
        c1 = (t1 >> 64) as u64;
        i += 1;
    }
    r[a.len()] = c0;
    r[a.len() + 1] = c1;
}

/// Schoolbook by pairs of rows.
fn mul_basecase2(r: &mut [u64], a: &[u64], b: &[u64]) {
    let la = a.len();
    let mut j;
    if b.len() % 2 == 1 {
        mul_1(&mut r[..la + 1], a, b[0]);
        j = 1;
    } else {
        let mut i = 0;
        while i < la + 2 {
            r[i] = 0;
            i += 1;
        }
        addmul_2(&mut r[..la + 2], a, b[0], b[1]);
        j = 2;
    }
    while j < b.len() {
        r[j + la] = 0;
        r[j + la + 1] = 0;
        addmul_2(&mut r[j..j + la + 2], a, b[j], b[j + 1]);
        j += 2;
    }
}

/// `r = a · b`, `r` as long as both, `b` nonempty.
fn mul_basecase(r: &mut [u64], a: &[u64], b: &[u64]) {
    let la = a.len();
    mul_1(&mut r[..la + 1], a, b[0]);
    let mut j = 1;
    while j < b.len() {
        let carry = addmul_1(&mut r[j..j + la], a, b[j]);
        r[j + la] = carry;
        j += 1;
    }
}

// ---- Thresholds and dispatch

const BASE2: bool = true;

#[derive(Clone, Copy)]
struct Th {
    kara: usize,
    toom3: usize,
    toom4: usize,
    toom6: usize,
}

/// Which balanced variant: 0 schoolbook, 2 Karatsuba, 3 Toom-3, 4 Toom-4.
fn choose(th: &Th, n: usize) -> u32 {
    if n < th.kara {
        0
    } else if n < th.toom3 {
        2
    } else if n < th.toom4 {
        3
    } else if n < th.toom6 || n < 26 {
        4
    } else {
        6
    }
}

/// Scratch limbs for a balanced product of `n` limbs. A variant reserves the most that any of
/// its children needs: the need is not monotone in the length, since a higher variant keeps its
/// registers outside the scratch.
fn scratch_len(th: &Th, n: usize) -> usize {
    match choose(th, n) {
        0 => 0,
        2 => {
            let k = n - n / 2;
            6 * k + 1 + children(th, &[k, n / 2])
        }
        3 => {
            let k = (n + 2) / 3;
            6 * (k + 1) + 4 * (2 * k + 2) + children(th, &[k, k + 1, n - 2 * k])
        }
        4 => {
            let k = (n + 3) / 4;
            8 * (k + 1) + 7 * (2 * k + 2) + children(th, &[k, k + 1, n - 3 * k])
        }
        _ => {
            let k = (n + 5) / 6;
            children(th, &[k, k + 1])
        }
    }
}

fn children(th: &Th, lengths: &[usize]) -> usize {
    let mut most = 0;
    for &m in lengths.iter() {
        let need = scratch_len(th, m);
        if need > most {
            most = need;
        }
    }
    most
}

/// `r = a · b` for `a`, `b` of one length `n`, `r` of `2n`.
fn mul_balanced(th: &Th, r: &mut [u64], a: &[u64], b: &[u64], scratch: &mut [u64]) {
    match choose(th, a.len()) {
        0 => if BASE2 { mul_basecase2(r, a, b) } else { mul_basecase(r, a, b) },
        2 => karatsuba(th, r, a, b, scratch),
        3 => toom3(th, r, a, b, scratch),
        4 => toom4(th, r, a, b, scratch),
        _ => toom6(th, r, a, b, scratch),
    }
}

/// `r = a · b` for `a`, `b` of lengths `m ≤ n` ... any lengths: balanced pieces of the longer.
fn mul(th: &Th, a: &[u64], b: &[u64]) -> Vec<u64> {
    let (a, b) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let la = a.len();
    let lb = b.len();
    let mut r: Vec<u64> = vec![0; la + lb];
    if lb < th.kara {
        if BASE2 { mul_basecase2(&mut r, a, b) } else { mul_basecase(&mut r, a, b) }
        return r;
    }
    let mut scratch: Vec<u64> = vec![0; scratch_len(th, lb) + 2 * lb];
    if la == lb {
        mul_balanced(th, &mut r, a, b, &mut scratch);
        return r;
    }
    // Pieces of `a` of `lb` limbs, each a balanced product added in; the last piece is shorter.
    let (piece, rest) = scratch.split_at_mut(2 * lb);
    let mut at = 0;
    while at < la {
        let len = if la - at < lb { la - at } else { lb };
        if len == lb {
            mul_balanced(th, piece, &a[at..at + lb], b, rest);
        } else if len < th.kara {
            if BASE2 {
                mul_basecase2(&mut piece[..len + lb], b, &a[at..at + len]);
            } else {
                mul_basecase(&mut piece[..len + lb], b, &a[at..at + len]);
            }
        } else {
            let sub = mul(th, &a[at..at + len], b);
            piece[..len + lb].copy_from_slice(&sub);
        }
        add_at(&mut r, at, &piece[..len + lb]);
        at += len;
    }
    r
}

// ---- Karatsuba (MCA Algorithm 1.2, subtractive form)

/// `a · b` from `a₀b₀`, `a₁b₁` and `|a₀ − a₁| · |b₁ − b₀|`: the middle coefficient
/// `a₀b₁ + a₁b₀ = a₀b₀ + a₁b₁ + (a₀ − a₁)(b₁ − b₀)`, and the differences need no carry limb.
fn karatsuba(th: &Th, r: &mut [u64], a: &[u64], b: &[u64], scratch: &mut [u64]) {
    let n = a.len();
    let m = n / 2;
    let k = n - m;
    let (a0, a1) = a.split_at(k);
    let (b0, b1) = b.split_at(k);
    let (da, rest) = scratch.split_at_mut(k);
    let (db, rest) = rest.split_at_mut(k);
    let (t, rest) = rest.split_at_mut(2 * k);
    let (u, rest) = rest.split_at_mut(2 * k + 1);
    // (a₀ − a₁)(b₁ − b₀) = −(a₀ − a₁)(b₀ − b₁): positive when exactly one difference is.
    let a_down = abs_diff(da, a0, a1);
    let b_down = abs_diff(db, b0, b1);
    mul_balanced(th, t, da, db, rest);
    {
        let (rlo, rhi) = r.split_at_mut(2 * k);
        mul_balanced(th, rlo, a0, b0, rest);
        mul_balanced(th, rhi, a1, b1, rest);
    }
    // u = a₀b₀ + a₁b₁ ± t
    u[..2 * k].copy_from_slice(&r[..2 * k]);
    u[2 * k] = 0;
    add_assign(u, &r[2 * k..]);
    if a_down != b_down {
        add_assign(u, t);
    } else {
        sub_assign(u, t);
    }
    add_at(r, k, u);
}

// ---- Toom-3 (MCA Algorithm 1.4; points 0, 1, −1, 2, ∞)

fn toom3(th: &Th, r: &mut [u64], a: &[u64], b: &[u64], scratch: &mut [u64]) {
    let n = a.len();
    let k = (n + 2) / 3;
    let m = n - 2 * k;
    let (ea1, rest) = scratch.split_at_mut(k + 1);
    let (eam, rest) = rest.split_at_mut(k + 1);
    let (ea2, rest) = rest.split_at_mut(k + 1);
    let (eb1, rest) = rest.split_at_mut(k + 1);
    let (ebm, rest) = rest.split_at_mut(k + 1);
    let (eb2, rest) = rest.split_at_mut(k + 1);
    let (v1, rest) = rest.split_at_mut(2 * k + 2);
    let (vm1, rest) = rest.split_at_mut(2 * k + 2);
    let (v2, rest) = rest.split_at_mut(2 * k + 2);
    let (t1, rest) = rest.split_at_mut(2 * k + 2);
    let sa = eval3(ea1, eam, ea2, a, k, m);
    let sb = eval3(eb1, ebm, eb2, b, k, m);
    mul_balanced(th, v1, ea1, eb1, rest);
    mul_balanced(th, vm1, eam, ebm, rest);
    mul_balanced(th, v2, ea2, eb2, rest);
    let vm1_positive = sa == sb;
    {
        let (r0, r_rest) = r.split_at_mut(2 * k);
        mul_balanced(th, r0, &a[..k], &b[..k], rest);
        let (r_mid, r4) = r_rest.split_at_mut(2 * k);
        mul_balanced(th, r4, &a[2 * k..], &b[2 * k..], rest);
        let mut i = 0;
        while i < r_mid.len() {
            r_mid[i] = 0;
            i += 1;
        }
    }
    let inv3 = inverse(3);
    // t1 = (v1 − vm1) / 2 = c1 + c3
    add_signed(t1, v1, vm1, !vm1_positive);
    shr_assign(t1, 1);
    // v1 ← (v1 + vm1) / 2 − c0 − c4 = c2
    if vm1_positive {
        add_assign(v1, vm1);
    } else {
        sub_assign(v1, vm1);
    }
    shr_assign(v1, 1);
    sub_assign(v1, &r[..2 * k]);
    sub_assign(v1, &r[4 * k..4 * k + 2 * m]);
    // v2 ← (v2 − vm1) / 3 = c1 + c2 + 3 c3 + 5 c4, then (· − t1 − c2 − 5 c4) / 2 = c3
    if vm1_positive {
        sub_assign(v2, vm1);
    } else {
        add_assign(v2, vm1);
    }
    div_exact_assign(v2, 3, inv3);
    sub_assign(v2, t1);
    sub_assign(v2, v1);
    submul_assign(v2, &r[4 * k..4 * k + 2 * m], 5);
    shr_assign(v2, 1);
    // t1 ← t1 − c3 = c1
    sub_assign(t1, v2);
    add_at(r, k, t1);
    add_at(r, 2 * k, v1);
    add_at(r, 3 * k, v2);
}

/// The values of `x₀ + x₁ y + x₂ y²` at 1, −1 (magnitude; returns its sign, true for ≥ 0) and 2.
fn eval3(e1: &mut [u64], em: &mut [u64], e2: &mut [u64], x: &[u64], k: usize, m: usize) -> bool {
    let x0 = &x[..k];
    let x1 = &x[k..2 * k];
    let x2 = &x[2 * k..2 * k + m];
    // e2 temporarily holds x₀ + x₂
    e2[..k].copy_from_slice(x0);
    e2[k] = 0;
    add_assign(&mut e2[..k + 1], x2);
    e1.copy_from_slice(e2);
    add_assign(e1, x1);
    let sign = abs_diff(em, e2, x1);
    // e2 = x₀ + 2 (x₁ + 2 x₂), built in place.
    addlsh1(e2, x1, x2);
    addlsh1_in_place(e2, x0);
    sign
}

/// `x` zero-extended to `len` limbs.
fn ext(x: &[u64], len: usize) -> Vec<u64> {
    let mut v: Vec<u64> = vec![0; len];
    v[..x.len()].copy_from_slice(x);
    v
}

/// `r = a + 2 b` with `b` one limb longer than `a` (its top limb small), `r` as long as `b`.
fn addlsh1_ext(r: &mut [u64], a: &[u64], b: &[u64]) {
    let mut carry: u64 = 0;
    let mut prev: u64 = 0;
    let mut i = 0;
    while i < b.len() {
        let ai = if i < a.len() { a[i] } else { 0 };
        let shifted = (b[i] << 1) | (prev >> 63);
        prev = b[i];
        let (s1, c1) = ai.overflowing_add(shifted);
        let (s2, c2) = s1.overflowing_add(carry);
        r[i] = s2;
        carry = c1 as u64 + c2 as u64;
        i += 1;
    }
}

/// `r = a + 2 r` with `a` one limb shorter than `r` (the result must fit).
fn addlsh1_in_place(r: &mut [u64], a: &[u64]) {
    let mut carry: u64 = 0;
    let mut prev: u64 = 0;
    let mut i = 0;
    while i < r.len() {
        let ai = if i < a.len() { a[i] } else { 0 };
        let ri = r[i];
        let shifted = (ri << 1) | (prev >> 63);
        prev = ri;
        let (s1, c1) = ai.overflowing_add(shifted);
        let (s2, c2) = s1.overflowing_add(carry);
        r[i] = s2;
        carry = c1 as u64 + c2 as u64;
        i += 1;
    }
}

// ---- Toom-4 (points 0, ±1, ±2, 1/2, ∞; Bodrato and Zanoni's set, the sequence of scripts/toom.py)

fn toom4(th: &Th, r: &mut [u64], a: &[u64], b: &[u64], scratch: &mut [u64]) {
    let n = a.len();
    let k = (n + 3) / 4;
    let m = n - 3 * k;
    let w = 2 * k + 2;
    let (ea, rest) = scratch.split_at_mut(4 * (k + 1));
    let (eb, rest) = rest.split_at_mut(4 * (k + 1));
    let (v1, rest) = rest.split_at_mut(w);
    let (vm1, rest) = rest.split_at_mut(w);
    let (v2, rest) = rest.split_at_mut(w);
    let (vm2, rest) = rest.split_at_mut(w);
    let (vh, rest) = rest.split_at_mut(w);
    let (o1, rest) = rest.split_at_mut(w);
    let (o2, rest) = rest.split_at_mut(w);
    let (sa1, sa2) = eval4(ea, a, k, m);
    let (sb1, sb2) = eval4(eb, b, k, m);
    let k1 = k + 1;
    mul_balanced(th, v1, &ea[..k1], &eb[..k1], rest);
    mul_balanced(th, vm1, &ea[k1..2 * k1], &eb[k1..2 * k1], rest);
    mul_balanced(th, v2, &ea[2 * k1..3 * k1], &eb[2 * k1..3 * k1], rest);
    // the −2 values went into the same buffers' halves: recompute below
    let mut am2: Vec<u64> = vec![0; k1];
    let mut bm2: Vec<u64> = vec![0; k1];
    let mut ah: Vec<u64> = vec![0; k1];
    let mut bh: Vec<u64> = vec![0; k1];
    let sam2 = eval4_more(&mut am2, &mut ah, a, k, m);
    let sbm2 = eval4_more(&mut bm2, &mut bh, b, k, m);
    mul_balanced(th, vm2, &am2, &bm2, rest);
    mul_balanced(th, vh, &ah, &bh, rest);
    let _ = (sa2, sb2);
    let pm1 = sa1 == sb1;
    let pm2 = sam2 == sbm2;
    let c6_at = 6 * k;
    {
        let (r0, r_rest) = r.split_at_mut(2 * k);
        mul_balanced(th, r0, &a[..k], &b[..k], rest);
        let (r_mid, r6) = r_rest.split_at_mut(4 * k);
        mul_balanced(th, r6, &a[3 * k..], &b[3 * k..], rest);
        let mut i = 0;
        while i < r_mid.len() {
            r_mid[i] = 0;
            i += 1;
        }
    }
    let inv3 = inverse(3);
    let inv5 = inverse(5);
    // o1 = (v1 − vm1)/2, v1 ← e1 = (v1 + vm1)/2
    add_signed(o1, v1, vm1, !pm1);
    shr_assign(o1, 1);
    if pm1 { add_assign(v1, vm1); } else { sub_assign(v1, vm1); }
    shr_assign(v1, 1);
    // o2 = (v2 − vm2)/4, v2 ← e2 = (v2 + vm2)/2
    add_signed(o2, v2, vm2, !pm2);
    shr_assign(o2, 2);
    if pm2 { add_assign(v2, vm2); } else { sub_assign(v2, vm2); }
    shr_assign(v2, 1);
    let c0: Vec<u64> = r[..2 * k].to_vec();
    let c6: Vec<u64> = r[c6_at..c6_at + 2 * m].to_vec();
    // f1 = e1 − c0 − c6 (in v1); f2 = (e2 − c0 − 64 c6)/4 (in v2)
    sub_assign(v1, &c0);
    sub_assign(v1, &c6);
    sub_assign(v2, &c0);
    submul_assign(v2, &c6, 64);
    shr_assign(v2, 2);
    // c4 = (f2 − f1)/3 (in v2); c2 = f1 − c4 (in v1)
    sub_assign(v2, v1);
    div_exact_assign(v2, 3, inv3);
    sub_assign(v1, v2);
    // h = (vh − 64 c0 − 16 c2 − 4 c4 − c6)/2 (in vh)
    submul_assign(vh, &c0, 64);
    submul_assign(vh, v1, 16);
    submul_assign(vh, v2, 4);
    sub_assign(vh, &c6);
    shr_assign(vh, 1);
    // g1 = (o2 − o1)/3 (in o2); g2 = (16 o1 − h)/3 (in vm1)
    sub_assign(o2, o1);
    div_exact_assign(o2, 3, inv3);
    mul_1_into(vm1, o1, 16);
    sub_assign(vm1, vh);
    div_exact_assign(vm1, 3, inv3);
    // c3 = (g2 − g1)/3 (in vm1); c5 = (g1 − c3)/5 (in o2); c1 = o1 − c3 − c5 (in o1)
    sub_assign(vm1, o2);
    div_exact_assign(vm1, 3, inv3);
    sub_assign(o2, vm1);
    div_exact_assign(o2, 5, inv5);
    sub_assign(o1, vm1);
    sub_assign(o1, o2);
    add_at(r, k, o1);
    add_at(r, 2 * k, v1);
    add_at(r, 3 * k, vm1);
    add_at(r, 4 * k, v2);
    add_at(r, 5 * k, o2);
}

/// `r = a · y` with `r` as long as `a` (the product must fit).
fn mul_1_into(r: &mut [u64], a: &[u64], y: u64) {
    let mut carry: u64 = 0;
    let mut i = 0;
    while i < a.len() {
        let (lo, hi) = a[i].carrying_mul(y, carry);
        r[i] = lo;
        carry = hi;
        i += 1;
    }
}

/// Values of `x₀ + x₁ y + x₂ y² + x₃ y³` at 1, −1 (magnitude and sign) and 2, in three
/// `(k + 1)`-limb slots of `e`; returns the sign at −1 and a spare.
fn eval4(e: &mut [u64], x: &[u64], k: usize, m: usize) -> (bool, bool) {
    let k1 = k + 1;
    let x0 = &x[..k];
    let x1 = &x[k..2 * k];
    let x2 = &x[2 * k..3 * k];
    let x3 = &x[3 * k..3 * k + m];
    let mut ev: Vec<u64> = vec![0; k1];
    let mut od: Vec<u64> = vec![0; k1];
    ev[..k].copy_from_slice(x0);
    add_assign(&mut ev, x2);
    od[..k].copy_from_slice(x1);
    add_assign(&mut od, x3);
    let (e1, rest) = e.split_at_mut(k1);
    let (em, rest) = rest.split_at_mut(k1);
    let (e2, _) = rest.split_at_mut(k1);
    add_n(e1, &ev, &od);
    let s1 = abs_diff(em, &ev, &od);
    // e2 = x₀ + 2 (x₁ + 2 (x₂ + 2 x₃))
    let mut t: Vec<u64> = vec![0; k1];
    let mut u: Vec<u64> = vec![0; k1];
    addlsh1(&mut t, x2, x3);
    addlsh1_ext(&mut u, x1, &t);
    addlsh1_ext(e2, x0, &u);
    (s1, true)
}

/// The value at −2 (magnitude; returns its sign) and the value at 1/2 times 8,
/// `8 x₀ + 4 x₁ + 2 x₂ + x₃`.
fn eval4_more(em2: &mut [u64], eh: &mut [u64], x: &[u64], k: usize, m: usize) -> bool {
    let k1 = k + 1;
    let x0 = &x[..k];
    let x1 = &x[k..2 * k];
    let x2 = &x[2 * k..3 * k];
    let x3 = &x[3 * k..3 * k + m];
    // even = x₀ + 4 x₂, odd = 2 x₁ + 8 x₃
    let mut ev: Vec<u64> = vec![0; k1];
    let mut od: Vec<u64> = vec![0; k1];
    ev[..k].copy_from_slice(x0);
    addmul_assign(&mut ev, x2, 4);
    od[..k].copy_from_slice(x1);
    addmul_assign(&mut od, x3, 4);
    let mut od2: Vec<u64> = vec![0; k1];
    mul_1_into(&mut od2, &od, 2);
    let sign = abs_diff(em2, &ev, &od2);
    // eh = x₃ + 2 (x₂ + 2 (x₁ + 2 x₀))
    let mut t: Vec<u64> = vec![0; k1];
    let mut u: Vec<u64> = vec![0; k1];
    addlsh1(&mut t, x1, x0);
    addlsh1_ext(&mut u, x2, &t);
    let x3e = ext(x3, k);
    addlsh1_ext(eh, &x3e, &u);
    sign
}

// ---- Toom-6 (points 0, ±1, ±2, ±4, ±1/2, ±1/4; the sequence `toom66` of scripts/toom.py)
//
// Interpolation registers are two's complement of a fixed width: the antisymmetric half of each
// system is signed. Adding, multiplying by a constant, dividing exactly by an odd constant
// (Jebelean's method computes the quotient modulo 2^64w) and shifting right arithmetically all
// stay exact, and every coefficient ends nonnegative.

/// `r += a · 2^s` for `s < 64`, `a` shorter than `r`; the sum must fit.
fn add_shl(r: &mut [u64], a: &[u64], s: u32) {
    if s == 0 {
        add_assign(r, a);
        return;
    }
    let mut carry = false;
    let mut prev: u64 = 0;
    let mut i = 0;
    while i < a.len() {
        let v = (a[i] << s) | (prev >> (64 - s));
        prev = a[i];
        let (x, c) = r[i].carrying_add(v, carry);
        r[i] = x;
        carry = c;
        i += 1;
    }
    let top = [prev >> (64 - s)];
    let (x, c) = r[i].carrying_add(top[0], carry);
    r[i] = x;
    if c {
        let one = [1u64];
        add_assign(&mut r[i + 1..], &one);
    }
}

/// `(f, g) ← (f + g, f − g)`, wrapping.
fn butterfly(f: &mut [u64], g: &mut [u64]) {
    let mut carry = false;
    let mut borrow = false;
    let mut i = 0;
    while i < f.len() {
        let (s, c) = f[i].carrying_add(g[i], carry);
        let (d, b) = f[i].borrowing_sub(g[i], borrow);
        f[i] = s;
        g[i] = d;
        carry = c;
        borrow = b;
        i += 1;
    }
}

/// Arithmetic shift right by `0 < s < 64`.
fn sar(r: &mut [u64], s: u32) {
    let n = r.len();
    let mut i = 0;
    while i + 1 < n {
        r[i] = (r[i] >> s) | (r[i + 1] << (64 - s));
        i += 1;
    }
    r[n - 1] = ((r[n - 1] as i64) >> s) as u64;
}

/// `r ← −r`, wrapping.
fn neg(r: &mut [u64]) {
    let mut borrow = false;
    let mut i = 0;
    while i < r.len() {
        let (d, b) = 0u64.borrowing_sub(r[i], borrow);
        r[i] = d;
        borrow = b;
        i += 1;
    }
}

/// `r −= a · y`, wrapping, `a` no longer than `r` (a shorter `a` is nonnegative).
fn submul_wrap(r: &mut [u64], a: &[u64], y: u64) {
    let n = a.len();
    let owed = submul_1(&mut r[..n], a, y);
    if n < r.len() {
        let one = [owed];
        sub_assign(&mut r[n..], &one);
    }
}

/// Values of a six-block operand: `(Σ even, Σ odd)` with block `j` shifted by `sh[j]` bits.
fn eval_parts(ev: &mut [u64], od: &mut [u64], x: &[&[u64]; 6], sh: &[u32; 6], even_first: bool) {
    let mut i = 0;
    while i < ev.len() {
        ev[i] = 0;
        od[i] = 0;
        i += 1;
    }
    let mut j = 0;
    while j < 6 {
        let to_even = (j % 2 == 0) == even_first;
        if to_even {
            add_shl(ev, x[j], sh[j]);
        } else {
            add_shl(od, x[j], sh[j]);
        }
        j += 1;
    }
}

/// The values at `+x` and `−x` (magnitude, sign) of a six-block operand: at `2^s`, or at
/// `2^−s` scaled by `2^5s` when `reversed`.
fn eval6(p: &mut [u64], m: &mut [u64], x: &[&[u64]; 6], s: u32, reversed: bool) -> bool {
    let k1 = p.len();
    let mut ev: Vec<u64> = vec![0; k1];
    let mut od: Vec<u64> = vec![0; k1];
    let mut sh: [u32; 6] = [0; 6];
    let mut j = 0;
    while j < 6 {
        sh[j] = if reversed { (5 - j as u32) * s } else { j as u32 * s };
        j += 1;
    }
    // Reversed, the even powers of x go with the odd blocks.
    eval_parts(&mut ev, &mut od, x, &sh, !reversed);
    p.copy_from_slice(&ev);
    add_assign(p, &od);
    abs_diff(m, &ev, &od)
}

/// After `v = A(x) B(x)` and `vm = A(−x) B(−x)` in two's complement: `v ← E`, `vm ← O`, the even
/// and odd parts, `O` divided by `x = 2^s`.
fn split_pair(v: &mut [u64], vm: &mut [u64], s: u32) {
    // vm ← (v − vm) / 2x, then v ← v − x · vm.
    rsub_assign(vm, v);
    sar(vm, 1 + s);
    submul_wrap(v, vm, 1u64 << s);
}

/// Solves sym5 of scripts/toom.py in place: on entry F(1), F(4), G(4), F(16), G(16); on exit
/// u₂, u₃, u₁, u₄, u₀ in the same registers.
fn sym5(f1: &mut [u64], f4: &mut [u64], g4: &mut [u64], f16: &mut [u64], g16: &mut [u64], inv: &Inv) {
    butterfly(f4, g4); // s4, 15 d4
    div_exact_assign(g4, 15, inv.i15);
    butterfly(f16, g16); // s16, 255 d16
    div_exact_assign(g16, 255, inv.i255);
    submul_wrap(g16, g4, 4); // 189 d
    div_exact_assign(g16, 189, inv.i189);
    submul_wrap(g4, g16, 17); // 4 e
    sar(g4, 2);
    submul_wrap(f4, f1, 32); // 9 z1
    div_exact_assign(f4, 9, inv.i9);
    submul_wrap(f16, f1, 512); // 225 z2
    div_exact_assign(f16, 225, inv.i225);
    submul_wrap(f16, f4, 4); // 189 a
    div_exact_assign(f16, 189, inv.i189);
    submul_wrap(f4, f16, 25); // 4 b
    sar(f4, 2);
    sub_assign(f1, f16);
    sub_assign(f1, f4); // c = u₂
    butterfly(f16, g16); // 2 u₄, 2 u₀
    sar(f16, 1);
    sar(g16, 1);
    butterfly(f4, g4); // 2 u₃, 2 u₁
    sar(f4, 1);
    sar(g4, 1);
}

struct Inv {
    i9: u64,
    i15: u64,
    i189: u64,
    i225: u64,
    i255: u64,
}

fn toom6(th: &Th, r: &mut [u64], a: &[u64], b: &[u64], scratch: &mut [u64]) {
    let n = a.len();
    let k = (n + 5) / 6;
    let k1 = k + 1;
    let w = 2 * k + 2;
    let ab: [&[u64]; 6] = [&a[..k], &a[k..2 * k], &a[2 * k..3 * k], &a[3 * k..4 * k], &a[4 * k..5 * k], &a[5 * k..]];
    let bb: [&[u64]; 6] = [&b[..k], &b[k..2 * k], &b[2 * k..3 * k], &b[3 * k..4 * k], &b[4 * k..5 * k], &b[5 * k..]];
    // Registers, in order: v1 vm1 v2 vm2 v4 vm4 w2 wm2 w4 wm4.
    let mut regs: Vec<u64> = vec![0; 10 * w];
    let mut ea: Vec<u64> = vec![0; 2 * k1];
    let mut eb: Vec<u64> = vec![0; 2 * k1];
    let points: [(u32, bool); 5] = [(0, false), (1, false), (2, false), (1, true), (2, true)];
    let mut pi = 0;
    while pi < 5 {
        let (sh, rev) = points[pi];
        let (pa, ma) = ea.split_at_mut(k1);
        let (pb, mb) = eb.split_at_mut(k1);
        let sa = eval6(pa, ma, &ab, sh, rev);
        let sb = eval6(pb, mb, &bb, sh, rev);
        let (vp, rest) = regs[2 * pi * w..].split_at_mut(w);
        let vmn = &mut rest[..w];
        mul_balanced(th, vp, pa, pb, scratch);
        mul_balanced(th, vmn, ma, mb, scratch);
        if sa != sb {
            neg(vmn);
        }
        split_pair(vp, vmn, if pi == 0 { 0 } else { sh });
        pi += 1;
    }
    let mut c0: Vec<u64> = vec![0; 2 * k];
    mul_balanced(th, &mut c0, ab[0], bb[0], scratch);
    let inv = Inv { i9: inverse(9), i15: inverse(15), i189: inverse(189), i225: inverse(225), i255: inverse(255) };
    let (e1, rest) = regs.split_at_mut(w);
    let (o1, rest) = rest.split_at_mut(w);
    let (e2, rest) = rest.split_at_mut(w);
    let (o2, rest) = rest.split_at_mut(w);
    let (e4, rest) = rest.split_at_mut(w);
    let (o4, rest) = rest.split_at_mut(w);
    let (eq2, rest) = rest.split_at_mut(w);
    let (oq2, rest) = rest.split_at_mut(w);
    let (eq4, oq4) = rest.split_at_mut(w);
    // Even system: F(1) = E1 − c0, F(4) = (E2 − c0)/4, F(16) = (E4 − c0)/16,
    // G(4) = Eq2 − 2^10 c0, G(16) = Eq4 − 2^20 c0.
    sub_assign(e1, &c0);
    sub_assign(e2, &c0);
    sar(e2, 2);
    sub_assign(e4, &c0);
    sar(e4, 4);
    submul_wrap(eq2, &c0, 1 << 10);
    submul_wrap(eq4, &c0, 1 << 20);
    sym5(e1, e2, eq2, e4, eq4, &inv);
    sym5(o1, o2, oq2, o4, oq4, &inv);
    // c0 .. c10: c0; c1 = oq4, c2 = eq4, c3 = oq2, c4 = eq2, c5 = o1, c6 = e1, c7 = o2, c8 = e2,
    // c9 = o4, c10 = e4.
    let mut i = 0;
    while i < r.len() {
        r[i] = 0;
        i += 1;
    }
    r[..2 * k].copy_from_slice(&c0);
    add_at(r, k, oq4);
    add_at(r, 2 * k, eq4);
    add_at(r, 3 * k, oq2);
    add_at(r, 4 * k, eq2);
    add_at(r, 5 * k, o1);
    add_at(r, 6 * k, e1);
    add_at(r, 7 * k, o2);
    add_at(r, 8 * k, e2);
    add_at(r, 9 * k, o4);
    add_at(r, 10 * k, e4);
}

// ---- Testing and timing

fn next(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

fn random_limbs(state: &mut u64, n: usize) -> Vec<u64> {
    let mut v: Vec<u64> = Vec::with_capacity(n);
    let mut i = 0;
    // Some operands are all ones or sparse, to stress carries and borrows.
    let kind = next(state) % 4;
    while i < n {
        let x = next(state);
        v.push(match kind {
            0 => u64::MAX,
            1 => if x % 7 == 0 { x } else { 0 },
            _ => x,
        });
        i += 1;
    }
    v
}

fn test() {
    let mut state: u64 = 0x2545_f491_4f6c_dd1d;
    let ladders = [
        Th { kara: 4, toom3: 1000000, toom4: 1000000, toom6: 1000000 },
        Th { kara: 4, toom3: 9, toom4: 1000000, toom6: 1000000 },
        Th { kara: 4, toom3: 9, toom4: 16, toom6: 1000000 },
        Th { kara: 1000000, toom3: 1000000, toom4: 12, toom6: 1000000 },
        Th { kara: 1000000, toom3: 6, toom4: 1000000, toom6: 1000000 },
        Th { kara: 24, toom3: 60, toom4: 150, toom6: 1000000 },
        Th { kara: 4, toom3: 9, toom4: 16, toom6: 26 },
        Th { kara: 1000000, toom3: 1000000, toom4: 1000000, toom6: 26 },
        Th { kara: 24, toom3: 60, toom4: 120, toom6: 200 },
    ];
    let mut checked = 0;
    let mut failed = 0;
    let mut li = 0;
    while li < ladders.len() {
        let th = ladders[li];
        let mut n = 1;
        while n < 400 {
            let mut rep = 0;
            while rep < 3 {
                let la = n + (next(&mut state) % 3) as usize * (next(&mut state) % (n as u64 + 1)) as usize;
                let a = random_limbs(&mut state, la);
                let b = random_limbs(&mut state, n);
                if std::env::args().nth(2).is_some() {
                    println!("ladder {} lengths {} {}", li, la, n);
                }
                let got = mul(&th, &a, &b);
                let want = limbs_mul::mul(&a, &b);
                checked += 1;
                if got != want {
                    failed += 1;
                    if failed < 10 {
                        println!("MISMATCH ladder {} lengths {} {}", li, la, n);
                    }
                }
                rep += 1;
            }
            n += if n < 40 { 1 } else { 7 };
        }
        li += 1;
    }
    println!("{} products checked, {} wrong", checked, failed);
}

fn time(th: &Th, label: &str) {
    let lengths: [usize; 10] = [8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    println!("{}", label);
    let only = arg(5, 0);
    for &n in lengths.iter() {
        if only != 0 && n != only {
            continue;
        }
        let mut a: Vec<u64> = Vec::with_capacity(n);
        let mut b: Vec<u64> = Vec::with_capacity(n);
        let mut i = 0;
        while i < n {
            a.push(next(&mut state));
            b.push(next(&mut state));
            i += 1;
        }
        let rounds = core::cmp::max(4, (1usize << 26) / (n * n));
        let mut best = f64::MAX;
        let mut rep = 0;
        while rep < 3 {
            let start = Instant::now();
            let mut i = 0;
            while i < rounds {
                let r = mul(th, &a, &b);
                checksum = checksum.wrapping_add(r[n]);
                i += 1;
            }
            let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
            if ns < best {
                best = ns;
            }
            rep += 1;
        }
        println!("{:>8} {:>14.0}", n, best);
    }
    println!("checksum {}", checksum);
}

fn arg(i: usize, default: usize) -> usize {
    match std::env::args().nth(i) {
        Some(s) => s.parse().unwrap(),
        None => default,
    }
}

fn main() {
    let what = std::env::args().nth(1).unwrap_or(String::from("test"));
    if what == "test" {
        test();
    } else {
        let th = Th { kara: arg(2, 32), toom3: arg(3, 100000000), toom4: arg(4, 100000000), toom6: arg(6, 100000000) };
        time(&th, "ns per balanced product");
    }
}
