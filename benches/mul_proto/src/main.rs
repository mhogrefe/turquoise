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

use std::simd::prelude::*;
use std::simd::StdFloat;
use std::time::Instant;

type V4 = Simd<f64, 4>;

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

/// `r = a²`, `r` of `2n` limbs: each product `aᵢ aⱼ` (i < j) once, doubled, plus the squares.
fn sqr_basecase(r: &mut [u64], a: &[u64]) {
    let n = a.len();
    let mut i = 0;
    while i < 2 * n {
        r[i] = 0;
        i += 1;
    }
    i = 0;
    while i + 1 < n {
        let c = addmul_1(&mut r[2 * i + 1..i + n], &a[i + 1..], a[i]);
        r[i + n] = c;
        i += 1;
    }
    // Double, and add the diagonal.
    let mut prev: u64 = 0;
    let mut carry: u64 = 0;
    i = 0;
    while i < n {
        let (lo, hi) = a[i].carrying_mul(a[i], 0);
        let r0 = r[2 * i];
        let r1 = r[2 * i + 1];
        let d0 = (r0 << 1) | (prev >> 63);
        let d1 = (r1 << 1) | (r0 >> 63);
        prev = r1;
        let (s0, c0) = d0.carrying_add(lo, carry != 0);
        let (s1, c1) = d1.carrying_add(hi, c0);
        r[2 * i] = s0;
        r[2 * i + 1] = s1;
        carry = c1 as u64;
        i += 1;
    }
}

/// `a²`.
fn square(th: &Th, a: &[u64]) -> Vec<u64> {
    let n = a.len();
    let mut r: Vec<u64> = vec![0; 2 * n];
    if n < th.kara {
        sqr_basecase(&mut r, a);
        return r;
    }
    let mut scratch: Vec<u64> = vec![0; scratch_len(th, n)];
    mul_balanced(th, &mut r, a, a, &mut scratch, true);
    r
}

// ---- Thresholds and dispatch

const BASE2: bool = true;
const RADIX3: bool = true;
const PIECES: bool = true;
const CHUNKS: bool = true;
/// Transforms of at least this many points fuse two levels per pass (measured: from 4096).
const RADIX4_FROM: usize = 64;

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
fn mul_balanced(th: &Th, r: &mut [u64], a: &[u64], b: &[u64], scratch: &mut [u64], sq: bool) {
    match choose(th, a.len()) {
        0 => {
            if sq {
                sqr_basecase(r, a)
            } else if BASE2 {
                mul_basecase2(r, a, b)
            } else {
                mul_basecase(r, a, b)
            }
        }
        2 => karatsuba(th, r, a, b, scratch, sq),
        3 => toom3(th, r, a, b, scratch, sq),
        4 => toom4(th, r, a, b, scratch, sq),
        _ => toom6(th, r, a, b, scratch, sq),
    }
}

/// `x` zero-extended to `len` limbs (`len ≥ x.len()`).
fn padded(x: &[u64], len: usize) -> Vec<u64> {
    let mut v: Vec<u64> = vec![0; len];
    v[..x.len()].copy_from_slice(x);
    v
}

/// `a · b` for any lengths. By the ratio `la/lb` of the longer to the shorter (Azurite's bands):
/// up to 5/4 the shorter is padded and the product is balanced; below 15/8 Toom-(3,2) and up to
/// 21/8 Toom-(4,2) (when the shorter has at least `UNBALANCED_FROM` limbs); beyond, balanced
/// chunks of the longer.
fn mul(th: &Th, a: &[u64], b: &[u64]) -> Vec<u64> {
    let (a, b) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let la = a.len();
    let lb = b.len();
    let mut r: Vec<u64> = vec![0; la + lb];
    if lb < th.kara {
        if BASE2 { mul_basecase2(&mut r, a, b) } else { mul_basecase(&mut r, a, b) }
        return r;
    }
    if la == lb {
        let mut scratch: Vec<u64> = vec![0; scratch_len(th, la)];
        mul_balanced(th, &mut r, a, b, &mut scratch, false);
        return r;
    }
    if UNBALANCED_TOOM && 4 * la <= 5 * lb {
        let bp = padded(b, la);
        let mut full: Vec<u64> = vec![0; 2 * la];
        let mut scratch: Vec<u64> = vec![0; scratch_len(th, la)];
        mul_balanced(th, &mut full, a, &bp, &mut scratch, false);
        r.copy_from_slice(&full[..la + lb]);
        return r;
    }
    let unbalanced = UNBALANCED_TOOM && lb >= UNBALANCED_FROM;
    if unbalanced && 8 * la < 15 * lb {
        return toom32(th, a, b);
    }
    if unbalanced && 8 * la <= 21 * lb {
        return toom42(th, a, b);
    }
    // Chunks of the longer, the last by recursion: 2 lb limbs (Toom-(4,2) shapes) when the
    // unbalanced variants apply, else lb.
    let c = if unbalanced { 2 * lb } else { lb };
    let mut at = 0;
    while at < la {
        let end = if at + c < la { at + c } else { la };
        let piece = mul(th, &a[at..end], b);
        add_at(&mut r, at, &piece);
        at = end;
    }
    r
}

/// Whether `mul` uses Toom-(3,2) and Toom-(4,2) for unbalanced operands, and from what length of
/// the shorter one.
const UNBALANCED_TOOM: bool = true;
const UNBALANCED_FROM: usize = 96;

/// Products for the unbalanced variants: balanced (k + 1) × (k + 1) into `2k + 2` limbs.
fn mul_k1(th: &Th, a: &[u64], b: &[u64]) -> Vec<u64> {
    let n = a.len();
    let mut r: Vec<u64> = vec![0; 2 * n];
    if n < th.kara {
        if BASE2 { mul_basecase2(&mut r, a, b) } else { mul_basecase(&mut r, a, b) }
    } else {
        let mut scratch: Vec<u64> = vec![0; scratch_len(th, n)];
        mul_balanced(th, &mut r, a, b, &mut scratch, false);
    }
    r
}

/// Toom-(3,2): `a = a₀ + a₁X + a₂X²`, `b = b₀ + b₁X` at the points 0, 1, −1, ∞:
/// c₀ = v₀, c₃ = v∞, c₂ = (v₁ + v₋₁)/2 − c₀, c₁ = (v₁ − v₋₁)/2 − c₃.
fn toom32(th: &Th, a: &[u64], b: &[u64]) -> Vec<u64> {
    let (la, lb) = (a.len(), b.len());
    let k = core::cmp::max((la + 2) / 3, (lb + 1) / 2);
    let (a0, a1, a2) = (&a[..k], &a[k..2 * k], &a[2 * k..]);
    let (b0, b1) = (&b[..k], &b[k..]);
    let k1 = k + 1;
    // a(1), |a(−1)|; b(1), |b(−1)|
    let mut ev = padded(a0, k1);
    add_assign(&mut ev, a2);
    let mut ea1 = ev.clone();
    add_assign(&mut ea1, a1);
    let mut eam: Vec<u64> = vec![0; k1];
    let sa = abs_diff(&mut eam, &ev, a1);
    let mut eb1 = padded(b0, k1);
    add_assign(&mut eb1, b1);
    let mut ebm: Vec<u64> = vec![0; k1];
    let sb = abs_diff(&mut ebm[..k], b0, b1);
    let v1 = mul_k1(th, &ea1, &eb1);
    let vm1 = mul_k1(th, &eam, &ebm);
    let positive = sa == sb;
    let c0 = mul_k1(th, a0, b0);
    let c3 = mul(th, a2, b1);
    let w = 2 * k + 2;
    // c2 = (v1 ± vm1)/2 − c0, c1 = (v1 ∓ vm1)/2 − c3
    let mut c2: Vec<u64> = vec![0; w];
    add_signed(&mut c2, &v1, &vm1, positive);
    shr_assign(&mut c2, 1);
    sub_assign(&mut c2, &c0);
    let mut c1: Vec<u64> = vec![0; w];
    add_signed(&mut c1, &v1, &vm1, !positive);
    shr_assign(&mut c1, 1);
    sub_assign(&mut c1, &c3);
    let mut r: Vec<u64> = vec![0; la + lb];
    r[..2 * k].copy_from_slice(&c0);
    add_at(&mut r, 3 * k, &c3);
    add_at(&mut r, k, &c1);
    add_at(&mut r, 2 * k, &c2);
    r
}

/// Toom-(4,2): `a` in four blocks, `b` in two, at Toom-3's points 0, 1, −1, 2, ∞ and with its
/// interpolation.
fn toom42(th: &Th, a: &[u64], b: &[u64]) -> Vec<u64> {
    let (la, lb) = (a.len(), b.len());
    let k = core::cmp::max((la + 3) / 4, (lb + 1) / 2);
    let (a0, a1, a2, a3) = (&a[..k], &a[k..2 * k], &a[2 * k..3 * k], &a[3 * k..]);
    let (b0, b1) = (&b[..k], &b[k..]);
    let k1 = k + 1;
    let mut ev = padded(a0, k1);
    add_assign(&mut ev, a2);
    let mut od = padded(a1, k1);
    add_assign(&mut od, a3);
    let mut ea1 = ev.clone();
    add_assign(&mut ea1, &od);
    let mut eam: Vec<u64> = vec![0; k1];
    let sa = abs_diff(&mut eam, &ev, &od);
    // a(2) = a₀ + 2(a₁ + 2(a₂ + 2a₃))
    let mut ea2: Vec<u64> = vec![0; k1];
    addlsh1(&mut ea2, a2, a3);
    let mut t: Vec<u64> = vec![0; k1];
    addlsh1_ext(&mut t, a1, &ea2);
    addlsh1_ext(&mut ea2, a0, &t);
    let mut eb1 = padded(b0, k1);
    add_assign(&mut eb1, b1);
    let mut ebm: Vec<u64> = vec![0; k1];
    let sb = abs_diff(&mut ebm[..k], b0, b1);
    let mut eb2: Vec<u64> = vec![0; k1];
    addlsh1(&mut eb2, b0, b1);
    let v1 = mul_k1(th, &ea1, &eb1);
    let vm1 = mul_k1(th, &eam, &ebm);
    let mut v2 = mul_k1(th, &ea2, &eb2);
    let vm1_positive = sa == sb;
    let c0 = mul_k1(th, a0, b0);
    let c4 = mul(th, a3, b1);
    let w = 2 * k + 2;
    let inv3 = inverse(3);
    // As Toom-3: t1 = (v1 − vm1)/2 = c1 + c3; c2 = (v1 + vm1)/2 − c0 − c4;
    // c3 = ((v2 − vm1)/3 − t1 − c2 − 5 c4)/2; c1 = t1 − c3.
    let mut t1: Vec<u64> = vec![0; w];
    add_signed(&mut t1, &v1, &vm1, !vm1_positive);
    shr_assign(&mut t1, 1);
    let mut c2 = v1.clone();
    if vm1_positive { add_assign(&mut c2, &vm1); } else { sub_assign(&mut c2, &vm1); }
    shr_assign(&mut c2, 1);
    sub_assign(&mut c2, &c0);
    sub_assign(&mut c2, &c4);
    if vm1_positive { sub_assign(&mut v2, &vm1); } else { add_assign(&mut v2, &vm1); }
    div_exact_assign(&mut v2, 3, inv3);
    sub_assign(&mut v2, &t1);
    sub_assign(&mut v2, &c2);
    submul_assign(&mut v2, &c4, 5);
    shr_assign(&mut v2, 1);
    sub_assign(&mut t1, &v2);
    let mut r: Vec<u64> = vec![0; la + lb];
    r[..2 * k].copy_from_slice(&c0);
    add_at(&mut r, 4 * k, &c4);
    add_at(&mut r, k, &t1);
    add_at(&mut r, 2 * k, &c2);
    add_at(&mut r, 3 * k, &v2);
    r
}

// ---- Karatsuba (MCA Algorithm 1.2, subtractive form)

/// `a · b` from `a₀b₀`, `a₁b₁` and `|a₀ − a₁| · |b₁ − b₀|`: the middle coefficient
/// `a₀b₁ + a₁b₀ = a₀b₀ + a₁b₁ + (a₀ − a₁)(b₁ − b₀)`, and the differences need no carry limb.
fn karatsuba(th: &Th, r: &mut [u64], a: &[u64], b: &[u64], scratch: &mut [u64], sq: bool) {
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
    let b_down = if sq { a_down } else { abs_diff(db, b0, b1) };
    mul_balanced(th, t, da, if sq { &*da } else { &*db }, rest, sq);
    {
        let (rlo, rhi) = r.split_at_mut(2 * k);
        mul_balanced(th, rlo, a0, b0, rest, sq);
        mul_balanced(th, rhi, a1, b1, rest, sq);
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

fn toom3(th: &Th, r: &mut [u64], a: &[u64], b: &[u64], scratch: &mut [u64], sq: bool) {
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
    let sb = if sq { sa } else { eval3(eb1, ebm, eb2, b, k, m) };
    mul_balanced(th, v1, ea1, if sq { &*ea1 } else { &*eb1 }, rest, sq);
    mul_balanced(th, vm1, eam, if sq { &*eam } else { &*ebm }, rest, sq);
    mul_balanced(th, v2, ea2, if sq { &*ea2 } else { &*eb2 }, rest, sq);
    let vm1_positive = sa == sb;
    {
        let (r0, r_rest) = r.split_at_mut(2 * k);
        mul_balanced(th, r0, &a[..k], &b[..k], rest, sq);
        let (r_mid, r4) = r_rest.split_at_mut(2 * k);
        mul_balanced(th, r4, &a[2 * k..], &b[2 * k..], rest, sq);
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

fn toom4(th: &Th, r: &mut [u64], a: &[u64], b: &[u64], scratch: &mut [u64], sq: bool) {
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
    let (sb1, sb2) = if sq { (sa1, sa2) } else { eval4(eb, b, k, m) };
    let eb: &[u64] = if sq { &*ea } else { &*eb };
    let k1 = k + 1;
    mul_balanced(th, v1, &ea[..k1], &eb[..k1], rest, sq);
    mul_balanced(th, vm1, &ea[k1..2 * k1], &eb[k1..2 * k1], rest, sq);
    mul_balanced(th, v2, &ea[2 * k1..3 * k1], &eb[2 * k1..3 * k1], rest, sq);
    // the −2 values went into the same buffers' halves: recompute below
    let mut am2: Vec<u64> = vec![0; k1];
    let mut bm2: Vec<u64> = vec![0; k1];
    let mut ah: Vec<u64> = vec![0; k1];
    let mut bh: Vec<u64> = vec![0; k1];
    let sam2 = eval4_more(&mut am2, &mut ah, a, k, m);
    let sbm2 = if sq { sam2 } else { eval4_more(&mut bm2, &mut bh, b, k, m) };
    mul_balanced(th, vm2, &am2, if sq { &am2 } else { &bm2 }, rest, sq);
    mul_balanced(th, vh, &ah, if sq { &ah } else { &bh }, rest, sq);
    let _ = (sa2, sb2);
    let pm1 = sa1 == sb1;
    let pm2 = sam2 == sbm2;
    let c6_at = 6 * k;
    {
        let (r0, r_rest) = r.split_at_mut(2 * k);
        mul_balanced(th, r0, &a[..k], &b[..k], rest, sq);
        let (r_mid, r6) = r_rest.split_at_mut(4 * k);
        mul_balanced(th, r6, &a[3 * k..], &b[3 * k..], rest, sq);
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

fn toom6(th: &Th, r: &mut [u64], a: &[u64], b: &[u64], scratch: &mut [u64], sq: bool) {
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
        let sb = if sq { sa } else { eval6(pb, mb, &bb, sh, rev) };
        let (vp, rest) = regs[2 * pi * w..].split_at_mut(w);
        let vmn = &mut rest[..w];
        mul_balanced(th, vp, pa, if sq { &*pa } else { &*pb }, scratch, sq);
        mul_balanced(th, vmn, ma, if sq { &*ma } else { &*mb }, scratch, sq);
        if sa != sb {
            neg(vmn);
        }
        split_pair(vp, vmn, if pi == 0 { 0 } else { sh });
        pi += 1;
    }
    let mut c0: Vec<u64> = vec![0; 2 * k];
    mul_balanced(th, &mut c0, ab[0], bb[0], scratch, sq);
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

// ---- Small-prime transform (three primes below 2^50; residues as doubles)
//
// Each limb is one coefficient. A coefficient of the product is below L · 2^128, and the three
// primes' product is above 2^149, so the Chinese remainder theorem recovers it while L < 2^21.
// A product of residues is exact with a fused multiply-add: h = a b rounded, l = a b − h exactly,
// q = round(h / p), and r = (h − q p) + l, both steps exact for p < 2^50, |r| < p.

// 63·2^44 + 1, 75·2^43 + 1 and 207·2^42 + 1: each p − 1 is divisible by 3·2^42, for lengths
// 2^k and 3·2^k. Their product is above 2^148.9.
const PRIMES: [u64; 3] = [1108307720798209, 659706976665601, 910395627798529];
const GENERATORS: [u64; 3] = [11, 11, 7];

fn pow_mod(b: u64, e: u64, p: u64) -> u64 {
    let mut r: u128 = 1;
    let mut b = b as u128 % p as u128;
    let mut e = e;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % p as u128;
        }
        b = b * b % p as u128;
        e >>= 1;
    }
    r as u64
}

#[derive(Clone, Copy)]
struct Field {
    p: f64,
    pinv: f64,
}

/// 1.5 · 2^52: adding and subtracting it rounds a double below 2^51 to the nearest integer.
const ROUNDER: f64 = 6755399441055744.0;

#[inline(always)]
fn round_near(x: f64) -> f64 {
    (x + ROUNDER) - ROUNDER
}

/// Residues are kept near zero, with no comparison anywhere. q is the integer nearest a·b/p, found by
/// one FMA against 1.5·2^52 (so |a·b/p| < 2^51 is needed); h − q p and l are then exact integers and
/// so is their sum. For |a| ≤ K p and |b| ≤ p/2 the result is within (1/2 + K/8) p, which `LAZY`
/// relies on; a value reduced by `reduce` is within p/2 + 1.
#[inline(always)]
fn mulmod(f: Field, a: f64, b: f64) -> f64 {
    let h = a * b;
    let l = a.mul_add(b, -h);
    let q = h.mul_add(f.pinv, ROUNDER) - ROUNDER;
    (-q).mul_add(f.p, h) + l
}

#[inline(always)]
fn reduce(f: Field, x: f64) -> f64 {
    let q = x.mul_add(f.pinv, ROUNDER) - ROUNDER;
    (-q).mul_add(f.p, x)
}

#[inline(always)]
fn addmod(f: Field, a: f64, b: f64) -> f64 {
    reduce(f, a + b)
}

#[inline(always)]
fn submod(f: Field, a: f64, b: f64) -> f64 {
    reduce(f, a - b)
}

/// The representative in [0, p) of a residue near zero.
fn canonical(f: Field, x: f64) -> u64 {
    let r = reduce(f, x);
    (if r < 0.0 { r + f.p } else { r }) as u64
}

/// Twiddles for transforms of length up to `2^lg`: level `h` (a power of two) holds `ω_{2h}^j` for
/// `j < h` at offset `h − 1`, where `ω_{2h} = g^((p − 1)/2h)` does not depend on the length.
/// For lengths `L = 3·2^k`: `r3[k]` holds `ω_L^j` for `j < L` and `r3sq[k]` holds `ω_L^2j` for
/// `j < 2^k`, and
/// `i3`, `i3sq` the inverses; `w3` is `ω_3 = ω_L^(L/3)` and `w3i` its inverse.
struct Plan {
    f: Field,
    fwd: Vec<f64>,
    inv: Vec<f64>,
    r3: Vec<Vec<f64>>,
    r3sq: Vec<Vec<f64>>,
    i3: Vec<Vec<f64>>,
    i3sq: Vec<Vec<f64>>,
    w3: f64,
    w3i: f64,
    p: u64,
}

fn plans(lg: u32) -> [Plan; 3] {
    [plan(0, lg), plan(1, lg), plan(2, lg)]
}

fn symmetric(x: u64, p: u64) -> f64 {
    if x > p / 2 { x as f64 - p as f64 } else { x as f64 }
}

/// `[w^0, w^1, ..]`, `count` of them, near zero.
fn powers(w: u64, count: u64, p: u64) -> Vec<f64> {
    let mut v: Vec<f64> = Vec::with_capacity(count as usize);
    let mut x: u64 = 1;
    let mut j = 0;
    while j < count {
        v.push(symmetric(x, p));
        x = ((x as u128 * w as u128) % p as u128) as u64;
        j += 1;
    }
    v
}

fn plan(which: usize, lg: u32) -> Plan {
    let p = PRIMES[which];
    let g = GENERATORS[which];
    let len = 1u64 << lg;
    let mut fwd: Vec<f64> = vec![0.0; len as usize];
    let mut inv: Vec<f64> = vec![0.0; len as usize];
    let mut h: u64 = 1;
    while h < len {
        let wh = pow_mod(g, (p - 1) / (2 * h), p);
        let wih = pow_mod(wh, p - 2, p);
        let a = powers(wh, h, p);
        let b = powers(wih, h, p);
        fwd[(h - 1) as usize..(2 * h - 1) as usize].copy_from_slice(&a);
        inv[(h - 1) as usize..(2 * h - 1) as usize].copy_from_slice(&b);
        h *= 2;
    }
    let mut r3: Vec<Vec<f64>> = Vec::new();
    let mut r3sq: Vec<Vec<f64>> = Vec::new();
    let mut i3: Vec<Vec<f64>> = Vec::new();
    let mut i3sq: Vec<Vec<f64>> = Vec::new();
    let mut k = 0;
    while k <= lg {
        let m = 1u64 << k;
        let w = pow_mod(g, (p - 1) / (3 * m), p);
        let wi = pow_mod(w, p - 2, p);
        r3.push(powers(w, 3 * m, p));
        r3sq.push(powers((w as u128 * w as u128 % p as u128) as u64, m, p));
        i3.push(powers(wi, 3 * m, p));
        i3sq.push(powers((wi as u128 * wi as u128 % p as u128) as u64, m, p));
        k += 1;
    }
    let w3 = pow_mod(g, (p - 1) / 3, p);
    let w3i = pow_mod(w3, p - 2, p);
    Plan {
        f: Field { p: p as f64, pinv: 1.0 / p as f64 },
        fwd,
        inv,
        r3,
        r3sq,
        i3,
        i3sq,
        w3: symmetric(w3, p),
        w3i: symmetric(w3i, p),
        p,
    }
}

#[inline(always)]
fn vmulmod(p: V4, pinv: V4, a: V4, b: V4) -> V4 {
    let r = V4::splat(ROUNDER);
    let h = a * b;
    let l = a.mul_add(b, -h);
    let q = h.mul_add(pinv, r) - r;
    (-q).mul_add(p, h) + l
}

#[inline(always)]
fn vreduce(p: V4, pinv: V4, x: V4) -> V4 {
    let r = V4::splat(ROUNDER);
    let q = x.mul_add(pinv, r) - r;
    (-q).mul_add(p, x)
}

/// Decimation in frequency: natural order in, bit-reversed out; the length is a power of two, at
/// least 8. Two levels `h` and `h/2` go in one pass (radix 4) while `h/2 ≥ 4`; the arithmetic is
/// exactly that of the two radix-2 levels.
#[inline(never)]
fn forward(pl: &Plan, a: &mut [f64]) {
    let f = pl.f;
    let p = V4::splat(f.p);
    let pinv = V4::splat(f.pinv);
    let mut h = a.len() / 2;
    let radix4 = a.len() >= RADIX4_FROM;
    // Levels in pairs: the first leaves its sums unreduced (see `LAZY`).
    let mut lazy = LAZY;
    while !radix4 && h >= 4 {
        let tw = &pl.fwd[h - 1..2 * h - 1];
        let mut s = 0;
        while s < a.len() {
            let (lo, hi) = a[s..s + 2 * h].split_at_mut(h);
            let mut j = 0;
            while j < h {
                let x = V4::from_slice(&lo[j..j + 4]);
                let y = V4::from_slice(&hi[j..j + 4]);
                let sum = if lazy { x + y } else { vreduce(p, pinv, x + y) };
                sum.copy_to_slice(&mut lo[j..j + 4]);
                vmulmod(p, pinv, x - y, V4::from_slice(&tw[j..j + 4])).copy_to_slice(&mut hi[j..j + 4]);
                j += 4;
            }
            s += 2 * h;
        }
        lazy = LAZY && !lazy;
        h /= 2;
    }
    while h >= 8 {
        let q = h / 2;
        let t1 = &pl.fwd[h - 1..2 * h - 1];
        let t2 = &pl.fwd[q - 1..2 * q - 1];
        let mut s = 0;
        while s < a.len() {
            let blk = &mut a[s..s + 2 * h];
            let mut j = 0;
            while j < q {
                let x0 = V4::from_slice(&blk[j..j + 4]);
                let x1 = V4::from_slice(&blk[j + q..j + q + 4]);
                let x2 = V4::from_slice(&blk[j + h..j + h + 4]);
                let x3 = V4::from_slice(&blk[j + h + q..j + h + q + 4]);
                let (u0, u1) = if LAZY { (x0 + x2, x1 + x3) } else { (vreduce(p, pinv, x0 + x2), vreduce(p, pinv, x1 + x3)) };
                let u2 = vmulmod(p, pinv, x0 - x2, V4::from_slice(&t1[j..j + 4]));
                let u3 = vmulmod(p, pinv, x1 - x3, V4::from_slice(&t1[j + q..j + q + 4]));
                let w = V4::from_slice(&t2[j..j + 4]);
                vreduce(p, pinv, u0 + u1).copy_to_slice(&mut blk[j..j + 4]);
                vmulmod(p, pinv, u0 - u1, w).copy_to_slice(&mut blk[j + q..j + q + 4]);
                vreduce(p, pinv, u2 + u3).copy_to_slice(&mut blk[j + h..j + h + 4]);
                vmulmod(p, pinv, u2 - u3, w).copy_to_slice(&mut blk[j + h + q..j + h + q + 4]);
                j += 4;
            }
            s += 2 * h;
        }
        h /= 4;
    }
    if h == 4 {
        let tw = &pl.fwd[3..7];
        let w = V4::from_slice(tw);
        let mut s = 0;
        while s < a.len() {
            let x = V4::from_slice(&a[s..s + 4]);
            let y = V4::from_slice(&a[s + 4..s + 8]);
            vreduce(p, pinv, x + y).copy_to_slice(&mut a[s..s + 4]);
            vmulmod(p, pinv, x - y, w).copy_to_slice(&mut a[s + 4..s + 8]);
            s += 8;
        }
    }
    // h = 2 and h = 1 in one pass over two blocks of four.
    let w2 = V4::from_array([pl.fwd[1], pl.fwd[2], pl.fwd[1], pl.fwd[2]]);
    let mut s = 0;
    while s < a.len() {
        let u = V4::from_slice(&a[s..s + 4]);
        let v = V4::from_slice(&a[s + 4..s + 8]);
        let x = u.shuffle(v, [0, 1, 4, 5]);
        let y = u.shuffle(v, [2, 3, 6, 7]);
        let sum = vreduce(p, pinv, x + y);
        let dif = vmulmod(p, pinv, x - y, w2);
        // Blocks [sum0 sum1 dif0 dif1] and [sum2 sum3 dif2 dif3]; now pairs within each.
        let e = sum.shuffle(dif, [0, 2, 4, 6]);
        let o = sum.shuffle(dif, [1, 3, 5, 7]);
        let lo = vreduce(p, pinv, e + o);
        let hi = vreduce(p, pinv, e - o);
        // lo = [s0+s1, s2+s3, d0+d1, d2+d3], hi likewise: back to [x y] pairs per block.
        lo.shuffle(hi, [0, 4, 2, 6]).copy_to_slice(&mut a[s..s + 4]);
        lo.shuffle(hi, [1, 5, 3, 7]).copy_to_slice(&mut a[s + 4..s + 8]);
        s += 8;
    }
    let _ = f;
}

/// Decimation in time with inverse twiddles: bit-reversed in, natural order out, times the length.
/// The mirror of `forward`.
#[inline(never)]
fn backward(pl: &Plan, a: &mut [f64]) {
    let p = V4::splat(pl.f.p);
    let pinv = V4::splat(pl.f.pinv);
    // h = 1 then h = 2, in one pass.
    let w2 = V4::from_array([pl.inv[1], pl.inv[2], pl.inv[1], pl.inv[2]]);
    let mut s = 0;
    while s < a.len() {
        let u = V4::from_slice(&a[s..s + 4]);
        let v = V4::from_slice(&a[s + 4..s + 8]);
        // Blocks [a0 a1 a2 a3], [b0 b1 b2 b3]; h = 1 pairs (a0 a1), (a2 a3), (b0 b1), (b2 b3).
        let e = u.shuffle(v, [0, 2, 4, 6]);
        let o = u.shuffle(v, [1, 3, 5, 7]);
        // [a0' a2' b0' b2'] and [a1' a3' b1' b3'], reduced in the next level only.
        let (sum, dif) = if LAZY { (e + o, e - o) } else { (vreduce(p, pinv, e + o), vreduce(p, pinv, e - o)) };
        // h = 2: pairs (a0', a2') with twiddle 1 and (a1', a3') with w; x = [a0' a1' b0' b1'].
        let x = sum.shuffle(dif, [0, 4, 2, 6]);
        let y = vmulmod(p, pinv, sum.shuffle(dif, [1, 5, 3, 7]), w2);
        let lo = vreduce(p, pinv, x + y);
        let hi = vreduce(p, pinv, x - y);
        lo.shuffle(hi, [0, 1, 4, 5]).copy_to_slice(&mut a[s..s + 4]);
        lo.shuffle(hi, [2, 3, 6, 7]).copy_to_slice(&mut a[s + 4..s + 8]);
        s += 8;
    }
    let mut h = 4;
    let radix4 = a.len() >= RADIX4_FROM;
    while radix4 && 4 * h <= a.len() {
        let q = h;
        let hh = 2 * h;
        let iq = &pl.inv[q - 1..2 * q - 1];
        let ih = &pl.inv[hh - 1..2 * hh - 1];
        let mut s = 0;
        while s < a.len() {
            let blk = &mut a[s..s + 2 * hh];
            let mut j = 0;
            while j < q {
                let w = V4::from_slice(&iq[j..j + 4]);
                let x0 = V4::from_slice(&blk[j..j + 4]);
                let y1 = vmulmod(p, pinv, V4::from_slice(&blk[j + q..j + q + 4]), w);
                let x2 = V4::from_slice(&blk[j + hh..j + hh + 4]);
                let y3 = vmulmod(p, pinv, V4::from_slice(&blk[j + hh + q..j + hh + q + 4]), w);
                let (v0, v1, s2, d2) = if LAZY {
                    (x0 + y1, x0 - y1, x2 + y3, x2 - y3)
                } else {
                    (vreduce(p, pinv, x0 + y1), vreduce(p, pinv, x0 - y1), vreduce(p, pinv, x2 + y3), vreduce(p, pinv, x2 - y3))
                };
                let z2 = vmulmod(p, pinv, s2, V4::from_slice(&ih[j..j + 4]));
                let z3 = vmulmod(p, pinv, d2, V4::from_slice(&ih[j + q..j + q + 4]));
                vreduce(p, pinv, v0 + z2).copy_to_slice(&mut blk[j..j + 4]);
                vreduce(p, pinv, v0 - z2).copy_to_slice(&mut blk[j + hh..j + hh + 4]);
                vreduce(p, pinv, v1 + z3).copy_to_slice(&mut blk[j + q..j + q + 4]);
                vreduce(p, pinv, v1 - z3).copy_to_slice(&mut blk[j + hh + q..j + hh + q + 4]);
                j += 4;
            }
            s += 2 * hh;
        }
        h *= 4;
    }
    // Levels in pairs again, the first unreduced; the output may then be up to 1.07 p.
    let mut lazy = LAZY;
    while h < a.len() {
        let tw = &pl.inv[h - 1..2 * h - 1];
        let mut s = 0;
        while s < a.len() {
            let (lo, hi) = a[s..s + 2 * h].split_at_mut(h);
            let mut j = 0;
            while j < h {
                let x = V4::from_slice(&lo[j..j + 4]);
                let y = vmulmod(p, pinv, V4::from_slice(&hi[j..j + 4]), V4::from_slice(&tw[j..j + 4]));
                if lazy {
                    (x + y).copy_to_slice(&mut lo[j..j + 4]);
                    (x - y).copy_to_slice(&mut hi[j..j + 4]);
                } else {
                    vreduce(p, pinv, x + y).copy_to_slice(&mut lo[j..j + 4]);
                    vreduce(p, pinv, x - y).copy_to_slice(&mut hi[j..j + 4]);
                }
                j += 4;
            }
            s += 2 * h;
        }
        lazy = LAZY && !lazy;
        h *= 2;
    }
}

/// Lazy sums. With the rounding by one FMA, `mulmod(a, w)` for |a| ≤ K p and |w| ≤ p/2 is exact
/// while K < 4 (then |a w / p| < 2^51) and lies within (1/2 + K/8) p. In bounds, as multiples of p,
/// with B the size of a transform's input:
/// - forward, a pair of levels: the first level's sums stay unreduced (≤ 2B), its differences
///   (≤ 2B) go into products; the second level reduces its sums and multiplies differences of at
///   most 4B, giving at most 1/2 + B/2. From residues (B ≈ 1/2) every pair ends below 1, so every
///   product's input stays below 4, and the last levels, which reduce, end at 1/2 or at most 1;
/// - backward from inputs of at most 1/2 (reduced, or from a product): the first level of a pair
///   leaves x ± w·y unreduced (≤ 1.07), the second multiplies that and reduces, so outputs are at
///   most 1.07; every consumer (the next level, twists, combining pieces, the CRT) multiplies or
///   reduces such inputs within the same bounds.
/// Sums stay below 8 p < 2^53, so they are exact.
const LAZY: bool = true;

/// Transforms longer than this many points go depth first: one level across the whole array,
/// then each half on its own, so that every transform at or below it runs in L1.
const BLOCK: usize = 4096;

/// `forward`, depth first above `BLOCK` points.
fn forward_rec(pl: &Plan, a: &mut [f64]) {
    if a.len() <= BLOCK {
        forward(pl, a);
        return;
    }
    let h = a.len() / 2;
    let p = V4::splat(pl.f.p);
    let pinv = V4::splat(pl.f.pinv);
    let tw = &pl.fwd[h - 1..2 * h - 1];
    {
        let (lo, hi) = a.split_at_mut(h);
        let mut j = 0;
        while j < h {
            let x = V4::from_slice(&lo[j..j + 4]);
            let y = V4::from_slice(&hi[j..j + 4]);
            vreduce(p, pinv, x + y).copy_to_slice(&mut lo[j..j + 4]);
            vmulmod(p, pinv, x - y, V4::from_slice(&tw[j..j + 4])).copy_to_slice(&mut hi[j..j + 4]);
            j += 4;
        }
    }
    forward_rec(pl, &mut a[..h]);
    forward_rec(pl, &mut a[h..]);
}

/// `backward`, depth first above `BLOCK` points.
fn backward_rec(pl: &Plan, a: &mut [f64]) {
    if a.len() <= BLOCK {
        backward(pl, a);
        return;
    }
    let h = a.len() / 2;
    backward_rec(pl, &mut a[..h]);
    backward_rec(pl, &mut a[h..]);
    let p = V4::splat(pl.f.p);
    let pinv = V4::splat(pl.f.pinv);
    let tw = &pl.inv[h - 1..2 * h - 1];
    let (lo, hi) = a.split_at_mut(h);
    let mut j = 0;
    while j < h {
        let x = V4::from_slice(&lo[j..j + 4]);
        let y = vmulmod(p, pinv, V4::from_slice(&hi[j..j + 4]), V4::from_slice(&tw[j..j + 4]));
        vreduce(p, pinv, x + y).copy_to_slice(&mut lo[j..j + 4]);
        vreduce(p, pinv, x - y).copy_to_slice(&mut hi[j..j + 4]);
        j += 4;
    }
}

/// The radix-3 step of a transform of length 3m (m = 2^k): y_r[j] = Σ_s x_s[j] ω_3^(rs) ω_L^(rj),
/// into three blocks; each block then has a power-of-two transform.
#[inline(never)]
fn forward3(pl: &Plan, a: &mut [f64], k: usize) {
    let m = a.len() / 3;
    let p = V4::splat(pl.f.p);
    let pinv = V4::splat(pl.f.pinv);
    let c = V4::splat(pl.w3);
    let (r1, r2) = (&pl.r3[k], &pl.r3sq[k]);
    let mut j = 0;
    while j < m {
        let x0 = V4::from_slice(&a[j..j + 4]);
        let x1 = V4::from_slice(&a[j + m..j + m + 4]);
        let x2 = V4::from_slice(&a[j + 2 * m..j + 2 * m + 4]);
        let t = vmulmod(p, pinv, x1 - x2, c);
        vreduce(p, pinv, x0 + x1 + x2).copy_to_slice(&mut a[j..j + 4]);
        let y1 = vreduce(p, pinv, x0 - x2 + t);
        let y2 = vreduce(p, pinv, x0 - x1 - t);
        vmulmod(p, pinv, y1, V4::from_slice(&r1[j..j + 4])).copy_to_slice(&mut a[j + m..j + m + 4]);
        vmulmod(p, pinv, y2, V4::from_slice(&r2[j..j + 4])).copy_to_slice(&mut a[j + 2 * m..j + 2 * m + 4]);
        j += 4;
    }
    forward_rec(pl, &mut a[..m]);
    forward_rec(pl, &mut a[m..2 * m]);
    forward_rec(pl, &mut a[2 * m..]);
}

/// The inverse of `forward3`, times the length.
#[inline(never)]
fn backward3(pl: &Plan, a: &mut [f64], k: usize) {
    let m = a.len() / 3;
    backward_rec(pl, &mut a[..m]);
    backward_rec(pl, &mut a[m..2 * m]);
    backward_rec(pl, &mut a[2 * m..]);
    let p = V4::splat(pl.f.p);
    let pinv = V4::splat(pl.f.pinv);
    let c = V4::splat(pl.w3i);
    let (r1, r2) = (&pl.i3[k], &pl.i3sq[k]);
    let mut j = 0;
    while j < m {
        let y0 = V4::from_slice(&a[j..j + 4]);
        let z1 = vmulmod(p, pinv, V4::from_slice(&a[j + m..j + m + 4]), V4::from_slice(&r1[j..j + 4]));
        let z2 = vmulmod(p, pinv, V4::from_slice(&a[j + 2 * m..j + 2 * m + 4]), V4::from_slice(&r2[j..j + 4]));
        let t = vmulmod(p, pinv, z1 - z2, c);
        vreduce(p, pinv, y0 + z1 + z2).copy_to_slice(&mut a[j..j + 4]);
        vreduce(p, pinv, y0 - z2 + t).copy_to_slice(&mut a[j + m..j + m + 4]);
        vreduce(p, pinv, y0 - z1 - t).copy_to_slice(&mut a[j + 2 * m..j + 2 * m + 4]);
        j += 4;
    }
}

/// The halves of each limb as doubles, once per operand: `hi[i] · 2^32 + lo[i]` is limb `i`.
/// Each limb as `hi + lo`, both exact doubles: `hi` its top 32 bits in place, `lo` the bottom 32.
#[inline(never)]
fn halves(x: &[u64], hi: &mut [f64], lo: &mut [f64]) {
    let mut i = 0;
    while i < x.len() {
        // Exponents 52 and 84 put the 32-bit halves in the significand's low bits.
        hi[i] = f64::from_bits(0x4530_0000_0000_0000 | (x[i] >> 32)) - 19342813113834066795298816.0;
        lo[i] = f64::from_bits(0x4330_0000_0000_0000 | (x[i] & 0xffff_ffff)) - TWO52;
        i += 1;
    }
    while i < hi.len() {
        hi[i] = 0.0;
        lo[i] = 0.0;
        i += 1;
    }
}

/// The residues of the limbs, from their halves (zero beyond the operand).
#[inline(never)]
fn residues(f: Field, out: &mut [f64], hi: &[f64], lo: &[f64]) {
    let p = V4::splat(f.p);
    let pinv = V4::splat(f.pinv);
    let r = V4::splat(ROUNDER);
    let mut i = 0;
    while i < out.len() {
        // hi − q p is an exact integer below p in size, so adding lo (below 2^32) is exact too.
        let h = V4::from_slice(&hi[i..i + 4]);
        let q = h.mul_add(pinv, r) - r;
        ((-q).mul_add(p, h) + V4::from_slice(&lo[i..i + 4])).copy_to_slice(&mut out[i..i + 4]);
        i += 4;
    }
}

fn ntt_mul(pls: &[Plan; 3], a: &[u64], b: &[u64]) -> Vec<u64> {
    let total = a.len() + b.len();
    // The least length 2^k or 3·2^k (blocks of at least 8) that holds the product.
    let mut lg: u32 = 3;
    while (1usize << lg) < total {
        lg += 1;
    }
    let three = RADIX3 && lg >= 5 && 3 * (1usize << (lg - 2)) >= total;
    let len = if three { 3 << (lg - 2) } else { 1usize << lg };
    let k3 = (lg - 2) as usize;
    let mut res: [Vec<f64>; 3] = [vec![0.0; len], vec![0.0; len], vec![0.0; len]];
    let mut tb: Vec<f64> = vec![0.0; len];
    let mut ah: Vec<f64> = vec![0.0; len];
    let mut al: Vec<f64> = vec![0.0; len];
    let mut bh: Vec<f64> = vec![0.0; len];
    let mut bl: Vec<f64> = vec![0.0; len];
    halves(a, &mut ah, &mut al);
    halves(b, &mut bh, &mut bl);
    let mut which = 0;
    while which < 3 {
        let pl = &pls[which];
        let f = pl.f;
        let scale = pow_mod(len as u64 % pl.p, pl.p - 2, pl.p) as f64;
        let ta = &mut res[which];
        residues(f, ta, &ah, &al);
        residues(f, &mut tb, &bh, &bl);
        if three {
            forward3(pl, ta, k3);
            forward3(pl, &mut tb, k3);
        } else {
            forward_rec(pl, ta);
            forward_rec(pl, &mut tb);
        }
        let vp = V4::splat(f.p);
        let vpinv = V4::splat(f.pinv);
        let vs = V4::splat(if scale > (pl.p / 2) as f64 { scale - f.p } else { scale });
        let mut i = 0;
        while i < len {
            let x = vmulmod(vp, vpinv, V4::from_slice(&ta[i..i + 4]), V4::from_slice(&tb[i..i + 4]));
            vmulmod(vp, vpinv, x, vs).copy_to_slice(&mut ta[i..i + 4]);
            i += 4;
        }
        if three {
            backward3(pl, ta, k3);
        } else {
            backward_rec(pl, ta);
        }
        which += 1;
    }
    let [r0, r1, r2] = &mut res;
    crt(r0, r1, r2, total, [1, 1, 1])
}

// ---- Pieces: x^T' − 1 replaced by coprime x^(2^j) − 1 and x^(2^i) + 1 (i ≥ j, distinct)
//
// Their degrees add up to T', any multiple of 2^j, so the padding is fine. A negacyclic piece of
// size n is a cyclic transform after a twist by ω_{2n}^i (the forward table's level n). The pieces
// are combined in order of size: if B, the product of the smaller ones, divides x^N − 1, then
// c ≡ u (mod x^N + 1) and c ≡ v (mod B) give c = u + (x^N + 1) w with w = (v − u mod B)/2 mod B.

/// At most this many pieces.
const MAX_PIECES: usize = 4;

/// The pieces for a product of `total` coefficients: (size, negacyclic), smallest first, and
/// whether every size is 3·2^i (each piece then has a radix-3 pass) rather than 2^i.
fn choose_pieces(total: usize) -> (Vec<(usize, bool)>, bool) {
    let mut best: Vec<(usize, bool)> = Vec::new();
    let mut best_three = false;
    let mut best_cost = usize::MAX;
    let mut three = 0;
    while three < 2 {
        let unit = if three == 1 { 3 } else { 1 };
        // Sizes unit·2^i with 2^i at least 8; the cyclic piece alone, or with smaller ones.
        let mut lg = 3;
        while (unit << lg) < total {
            lg += 1;
        }
        let mut j = 3;
        while j <= lg {
            let g = unit << j;
            let tp = (total + g - 1) / g * g;
            let mut pieces: Vec<(usize, bool)> = vec![(g, false)];
            if tp > g {
                let m = (tp - g) / unit;
                let mut i = j;
                while (1usize << i) <= m {
                    if (m >> i) & 1 == 1 {
                        pieces.push((unit << i, true));
                    }
                    i += 1;
                }
            }
            if pieces.len() <= MAX_PIECES {
                let mut c = 0;
                for &(n, _) in pieces.iter() {
                    let levels = (n / unit).trailing_zeros() as usize + 3 + if unit == 3 { 2 } else { 0 };
                    c += n * levels;
                }
                c += PIECE_OVERHEAD * tp * (pieces.len() - 1);
                if c < best_cost {
                    best_cost = c;
                    best = pieces;
                    best_three = three == 1;
                }
            }
            j += 1;
        }
        three += 1;
    }
    (best, best_three)
}

/// Per point and piece, the folding and combining, in units of a transform level.
const PIECE_OVERHEAD: usize = 2;

/// `src` reduced modulo x^n − 1 or x^n + 1 (`nega`); `src.len()` and `n` are multiples of 4.
fn fold(f: Field, src: &[f64], n: usize, nega: bool) -> Vec<f64> {
    let p = V4::splat(f.p);
    let pinv = V4::splat(f.pinv);
    let mut out: Vec<f64> = vec![0.0; n];
    let first = if src.len() < n { src.len() } else { n };
    out[..first].copy_from_slice(&src[..first]);
    let mut t = 1;
    while t * n < src.len() {
        let end = if (t + 1) * n < src.len() { (t + 1) * n } else { src.len() };
        let chunk = &src[t * n..end];
        let sub = nega && t % 2 == 1;
        let mut i = 0;
        while i < chunk.len() {
            let x = V4::from_slice(&out[i..i + 4]);
            let y = V4::from_slice(&chunk[i..i + 4]);
            let r = if sub { x - y } else { x + y };
            vreduce(p, pinv, r).copy_to_slice(&mut out[i..i + 4]);
            i += 4;
        }
        t += 1;
    }
    out
}

/// `x[i] ← x[i] · t[i]`.
fn twist(f: Field, x: &mut [f64], t: &[f64]) {
    let p = V4::splat(f.p);
    let pinv = V4::splat(f.pinv);
    let mut i = 0;
    while i < x.len() {
        vmulmod(p, pinv, V4::from_slice(&x[i..i + 4]), V4::from_slice(&t[i..i + 4])).copy_to_slice(&mut x[i..i + 4]);
        i += 4;
    }
}

/// The coefficients modulo the product of `pieces`, from those modulo each piece.
fn combine(f: Field, half: f64, pieces: &[(usize, bool)], parts: &[Vec<f64>]) -> Vec<f64> {
    let p = V4::splat(f.p);
    let pinv = V4::splat(f.pinv);
    let vh = V4::splat(half);
    let mut acc: Vec<f64> = parts[0].clone();
    let mut i = 1;
    while i < pieces.len() {
        let nn = pieces[i].0;
        let u = &parts[i];
        let mut folds: Vec<Vec<f64>> = Vec::new();
        let mut k = 0;
        while k < i {
            folds.push(fold(f, u, pieces[k].0, pieces[k].1));
            k += 1;
        }
        let umod = combine(f, half, &pieces[..i], &folds);
        let db = acc.len();
        let mut out: Vec<f64> = vec![0.0; nn + db];
        out[..nn].copy_from_slice(u);
        let mut t = 0;
        while t < db {
            let w = vmulmod(p, pinv, V4::from_slice(&acc[t..t + 4]) - V4::from_slice(&umod[t..t + 4]), vh);
            vreduce(p, pinv, V4::from_slice(&out[t..t + 4]) + w).copy_to_slice(&mut out[t..t + 4]);
            w.copy_to_slice(&mut out[nn + t..nn + t + 4]);
            t += 4;
        }
        acc = out;
        i += 1;
    }
    acc
}

/// `a · b`, or `a²` when `sq` (then `b` is ignored): one forward transform per prime fewer.
fn ntt_mul_pieces(pls: &[Plan; 3], a: &[u64], b: &[u64], sq: bool) -> Vec<u64> {
    let b = if sq { a } else { b };
    let total = a.len() + b.len();
    let (pieces, three) = choose_pieces(total);
    let mut tp = 0;
    for &(n, _) in pieces.iter() {
        tp += n;
    }
    let mut ah: Vec<f64> = vec![0.0; tp];
    let mut al: Vec<f64> = vec![0.0; tp];
    let mut bh: Vec<f64> = vec![0.0; tp];
    let mut bl: Vec<f64> = vec![0.0; tp];
    halves(a, &mut ah, &mut al);
    if !sq {
        halves(b, &mut bh, &mut bl);
    }
    let mut ra: Vec<f64> = vec![0.0; tp];
    let mut rb: Vec<f64> = vec![0.0; tp];
    // The CRT applies 1/n0 for the longest piece, so that only shorter ones need a scale.
    let mut n0 = 0;
    for &(n, _) in pieces.iter() {
        if n > n0 {
            n0 = n;
        }
    }
    let mut res: [Vec<f64>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let mut which = 0;
    while which < 3 {
        let pl = &pls[which];
        let f = pl.f;
        let vp = V4::splat(f.p);
        let vpinv = V4::splat(f.pinv);
        residues(f, &mut ra, &ah, &al);
        if !sq {
            residues(f, &mut rb, &bh, &bl);
        }
        let mut parts: Vec<Vec<f64>> = Vec::new();
        for &(n, nega) in pieces.iter() {
            // One piece: the residues themselves, moved rather than copied.
            let single = pieces.len() == 1;
            let mut fa = if single { core::mem::take(&mut ra) } else { fold(f, &ra, n, nega) };
            let mut fb = if sq { Vec::new() } else if single { core::mem::take(&mut rb) } else { fold(f, &rb, n, nega) };
            // A twist by ω_{2n}^i: for n = 3·2^k, the radix-3 table of length 2n = 3·2^(k+1).
            let k3 = if three { (n / 3).trailing_zeros() as usize } else { 0 };
            if nega {
                let t: &[f64] = if three { &pl.r3[k3 + 1][..n] } else { &pl.fwd[n - 1..2 * n - 1] };
                twist(f, &mut fa, t);
                if !sq {
                    twist(f, &mut fb, t);
                }
            }
            if three {
                forward3(pl, &mut fa, k3);
                if !sq {
                    forward3(pl, &mut fb, k3);
                }
            } else {
                forward_rec(pl, &mut fa);
                if !sq {
                    forward_rec(pl, &mut fb);
                }
            }
            // The CRT applies 1/n0; a piece of another length needs n0/n here.
            let mut i = 0;
            if n == n0 {
                while i < n {
                    let x = V4::from_slice(&fa[i..i + 4]);
                    let y = if sq { x } else { V4::from_slice(&fb[i..i + 4]) };
                    vmulmod(vp, vpinv, x, y).copy_to_slice(&mut fa[i..i + 4]);
                    i += 4;
                }
            } else {
                let scale = ((n0 as u128 * pow_mod(n as u64 % pl.p, pl.p - 2, pl.p) as u128) % pl.p as u128) as u64;
                let vs = V4::splat(symmetric(scale, pl.p));
                while i < n {
                    let x = V4::from_slice(&fa[i..i + 4]);
                    let y = if sq { x } else { V4::from_slice(&fb[i..i + 4]) };
                    vmulmod(vp, vpinv, vmulmod(vp, vpinv, x, y), vs).copy_to_slice(&mut fa[i..i + 4]);
                    i += 4;
                }
            }
            if three {
                backward3(pl, &mut fa, k3);
            } else {
                backward_rec(pl, &mut fa);
            }
            if nega {
                let t: &[f64] = if three { &pl.i3[k3 + 1][..n] } else { &pl.inv[n - 1..2 * n - 1] };
                twist(f, &mut fa, t);
            }
            if single {
                if !sq {
                    rb = fb;
                }
                ra = vec![0.0; tp];
            }
            parts.push(fa);
        }
        let half = symmetric((pl.p + 1) / 2, pl.p);
        res[which] = if parts.len() == 1 { parts.pop().unwrap() } else { combine(f, half, &pieces, &parts) };
        which += 1;
    }
    let [r0, r1, r2] = &mut res;
    let inv_n0 = |p: u64| pow_mod(n0 as u64 % p, p - 2, p);
    crt(r0, r1, r2, total, [inv_n0(PRIMES[0]), inv_n0(PRIMES[1]), inv_n0(PRIMES[2])])
}

/// Points of a transform, times its levels: the cost estimate for choosing lengths.
fn transform_cost(len: usize) -> usize {
    let three = len % 3 == 0;
    let m = if three { len / 3 } else { len };
    len * (m.trailing_zeros() as usize + 3 + if three { 2 } else { 0 })
}

/// For a short operand of `m` limbs and a long one of `n`: the transform length `L` (2^k or 3·2^k)
/// for chunks of `L − m` limbs of the long operand, each with two transforms against the short
/// one's, transformed once; or 0 when the whole product in one go is estimated cheaper.
fn choose_chunks(n: usize, m: usize) -> usize {
    // The whole product: the pieces `choose_pieces` would take, three transforms each.
    let (pieces, _) = choose_pieces(n + m);
    let mut whole = 0;
    let mut tp = 0;
    for &(len, _) in pieces.iter() {
        whole += 3 * transform_cost(len);
        tp += len;
    }
    whole += PIECE_OVERHEAD * tp * (pieces.len() - 1);
    let mut best = 0;
    let mut best_cost = whole;
    let mut k = 3;
    while (1usize << k) < 2 * (n + m) {
        let mut t = 0;
        while t < 2 {
            let len = if t == 0 { 1usize << k } else { 3usize << k };
            if len >= 2 * m && len < n + m {
                let c = len - m;
                let chunks = (n + c - 1) / c;
                let cost = transform_cost(len) * (1 + 2 * chunks) + CHUNK_OVERHEAD * len * chunks;
                if cost < best_cost {
                    best_cost = cost;
                    best = len;
                }
            }
            t += 1;
        }
        k += 1;
    }
    best
}

/// Per point of each chunk, the residues, pointwise products and adding up, in transform levels.
const CHUNK_OVERHEAD: usize = 2;

/// `a · b` for `a` much longer than `b`: `b` transformed once per prime, `a` in chunks.
fn ntt_mul_chunked(pls: &[Plan; 3], a: &[u64], b: &[u64], len: usize) -> Vec<u64> {
    let n = a.len();
    let m = b.len();
    let total = n + m;
    let c = len - m;
    let three = len % 3 == 0;
    let k3 = if three { (len / 3).trailing_zeros() as usize } else { 0 };
    let padded = (total + 3) / 4 * 4;
    let mut bh: Vec<f64> = vec![0.0; len];
    let mut bl: Vec<f64> = vec![0.0; len];
    halves(b, &mut bh, &mut bl);
    let mut ch: Vec<f64> = vec![0.0; len];
    let mut cl: Vec<f64> = vec![0.0; len];
    let mut tb: Vec<f64> = vec![0.0; len];
    let mut ta: Vec<f64> = vec![0.0; len];
    let mut res: [Vec<f64>; 3] = [vec![0.0; padded], vec![0.0; padded], vec![0.0; padded]];
    let mut which = 0;
    while which < 3 {
        let pl = &pls[which];
        let f = pl.f;
        let vp = V4::splat(f.p);
        let vpinv = V4::splat(f.pinv);
        let scale = pow_mod(len as u64 % pl.p, pl.p - 2, pl.p);
        let vs = V4::splat(symmetric(scale, pl.p));
        residues(f, &mut tb, &bh, &bl);
        if three { forward3(pl, &mut tb, k3) } else { forward_rec(pl, &mut tb) }
        // The scale goes into b's transform once.
        let mut i = 0;
        while i < len {
            vmulmod(vp, vpinv, V4::from_slice(&tb[i..i + 4]), vs).copy_to_slice(&mut tb[i..i + 4]);
            i += 4;
        }
        let acc = &mut res[which];
        let mut at = 0;
        while at < n {
            let end = if at + c < n { at + c } else { n };
            halves(&a[at..end], &mut ch, &mut cl);
            residues(f, &mut ta, &ch, &cl);
            if three { forward3(pl, &mut ta, k3) } else { forward_rec(pl, &mut ta) }
            i = 0;
            while i < len {
                let x = vmulmod(vp, vpinv, V4::from_slice(&ta[i..i + 4]), V4::from_slice(&tb[i..i + 4]));
                x.copy_to_slice(&mut ta[i..i + 4]);
                i += 4;
            }
            if three { backward3(pl, &mut ta, k3) } else { backward_rec(pl, &mut ta) }
            // Add the chunk's product (end − at + m − 1 coefficients) in at `at`.
            let used = end - at + m;
            let mut t = 0;
            while t < used {
                acc[at + t] = reduce(f, acc[at + t] + ta[t]);
                t += 1;
            }
            at = end;
        }
        which += 1;
    }
    let [r0, r1, r2] = &mut res;
    crt(r0, r1, r2, total, [1, 1, 1])
}

/// The multiplication the timings and tests use: chunks of the longer operand when the estimate
/// says so, else pieces (or lengths 2^k and 3·2^k).
fn ntt(pls: &[Plan; 3], a: &[u64], b: &[u64]) -> Vec<u64> {
    let (a, b) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let len = if CHUNKS { choose_chunks(a.len(), b.len()) } else { 0 };
    if len != 0 {
        ntt_mul_chunked(pls, a, b, len)
    } else if PIECES {
        ntt_mul_pieces(pls, a, b, false)
    } else {
        ntt_mul(pls, a, b)
    }
}

fn ntt_square(pls: &[Plan; 3], a: &[u64]) -> Vec<u64> {
    ntt_mul_pieces(pls, a, a, true)
}

/// 2^52: a double in [0, 2^52) plus this has the integer in its low mantissa bits.
const TWO52: f64 = 4503599627370496.0;

/// The representative in [0, p) of residues near zero, plus 2^52 (so its bits give the integer).
#[inline(always)]
fn vcanonical_biased(p: V4, pinv: V4, x: V4) -> V4 {
    let r = vreduce(p, pinv, x);
    let fix = r.simd_lt(V4::splat(0.0)).select(p, V4::splat(0.0));
    r + fix + V4::splat(TWO52)
}

/// Garner's method, x = t0 + t1 p0 + t2 p0 p1, in lanes, from residues still to be multiplied by
/// `scale[j]` (an integer mod p_j); then x is added into the result at each limb. The scale goes
/// into the constants: with the residues r_j,
/// t0 = r0 s0, t1 = r1 (s1 / p0) − t0 / p0, t2 = r2 (s2 / p0p1) − t0 / p0p1 − t1 (p0 / p0p1),
/// each mod its prime. A product of `mulmod` lies in (−p, p), so t0 needs only the sign fixed;
/// the sums are reduced once. The residue arrays are overwritten by t0, t1 and t2 plus 2^52.
#[inline(never)]
fn crt(r0: &mut [f64], r1: &mut [f64], r2: &mut [f64], total: usize, scale: [u64; 3]) -> Vec<u64> {
    let (p0, p1, p2) = (PRIMES[0], PRIMES[1], PRIMES[2]);
    let mm = |a: u64, b: u64, p: u64| ((a as u128 * b as u128) % p as u128) as u64;
    let inv01 = pow_mod(p0 % p1, p1 - 2, p1);
    let p01 = (p0 as u128) * (p1 as u128);
    let inv012 = pow_mod((p01 % p2 as u128) as u64, p2 - 2, p2);
    let sym = |x: u64, p: u64| V4::splat(symmetric(x, p));
    let c0 = sym(scale[0] % p0, p0);
    let c1a = sym(mm(scale[1] % p1, inv01, p1), p1);
    let c1b = sym(inv01, p1);
    let c2a = sym(mm(scale[2] % p2, inv012, p2), p2);
    let c2b = sym(inv012, p2);
    let c2c = sym(mm(p0 % p2, inv012, p2), p2);
    let (q0, q1, q2) = (V4::splat(p0 as f64), V4::splat(p1 as f64), V4::splat(p2 as f64));
    let (i0, i1, i2) = (V4::splat(1.0 / p0 as f64), V4::splat(1.0 / p1 as f64), V4::splat(1.0 / p2 as f64));
    let bias = V4::splat(TWO52);
    let zero = V4::splat(0.0);
    let mut i = 0;
    while i + 4 <= r0.len() {
        let m0 = vmulmod(q0, i0, V4::from_slice(&r0[i..i + 4]), c0);
        let t0 = m0 + m0.simd_lt(zero).select(q0, zero);
        let d1 = vmulmod(q1, i1, V4::from_slice(&r1[i..i + 4]), c1a) - vmulmod(q1, i1, t0, c1b);
        let m1 = vreduce(q1, i1, d1);
        let t1 = m1 + m1.simd_lt(zero).select(q1, zero);
        let d2 = vmulmod(q2, i2, V4::from_slice(&r2[i..i + 4]), c2a) - vmulmod(q2, i2, t0, c2b)
            - vmulmod(q2, i2, t1, c2c);
        let m2 = vreduce(q2, i2, d2);
        let t2 = m2 + m2.simd_lt(zero).select(q2, zero);
        (t0 + bias).copy_to_slice(&mut r0[i..i + 4]);
        (t1 + bias).copy_to_slice(&mut r1[i..i + 4]);
        (t2 + bias).copy_to_slice(&mut r2[i..i + 4]);
        i += 4;
    }
    let p01_lo = p01 as u64 as u128;
    let p01_hi = p01 >> 64;
    let base = TWO52.to_bits();
    let mut out: Vec<u64> = vec![0; total];
    let mut carry: u128 = 0;
    i = 0;
    while i < total {
        let t0 = r0[i].to_bits() - base;
        let t1 = r1[i].to_bits() - base;
        let t2 = (r2[i].to_bits() - base) as u128;
        // x = s + t2 p01, with s = t0 + t1 p0 below 2^100.
        let s = t0 as u128 + (t1 as u128) * (p0 as u128);
        let lo = t2 * p01_lo; // below 2^114
        let hi = t2 * p01_hi; // below 2^86, at 2^64
        let (sum0, c0) = (s as u64).overflowing_add(lo as u64);
        let (sum1, c1) = sum0.overflowing_add(carry as u64);
        out[i] = sum1;
        carry = (carry >> 64) + (s >> 64) + (lo >> 64) + hi + c0 as u128 + c1 as u128;
        i += 1;
    }
    out
}

// ---- Schönhage–Strassen (MCA §2.3): K = 2^k pieces of m limbs in Z/(2^N + 1), ω = 2^(2N/K)
//
// An element has n + 1 limbs, n = N/64, and is kept normalized: at most 2^N.

/// Normalizes `x` (n + 1 limbs, top limb t, value lo + t 2^N ≡ lo − t).
fn f_norm(x: &mut [u64]) {
    let n = x.len() - 1;
    let t = x[n];
    if t == 0 || (t == 1 && x[..n].iter().all(|&l| l == 0)) {
        return;
    }
    x[n] = 0;
    let tt = [t];
    if sub_assign(&mut x[..n], &tt) != 0 {
        let one = [1u64];
        if add_assign(&mut x[..n], &one) != 0 {
            x[n] = 1;
        }
    }
}

fn f_add(x: &mut [u64], y: &[u64]) {
    add_assign(x, y);
    f_norm(x);
}

fn f_sub(x: &mut [u64], y: &[u64]) {
    let n = x.len() - 1;
    if sub_assign(x, y) != 0 {
        // x − y + 2^(64(n+1)); add 2^N + 1 and wrap.
        let one = [1u64];
        add_assign(x, &one);
        x[n] = x[n].wrapping_add(1);
    }
    f_norm(x);
}

/// `x ← x · 2^e` for `e < 2N`, using `tmp` of 2n + 2 limbs.
fn f_shl(x: &mut [u64], e: usize, tmp: &mut [u64]) {
    let n = x.len() - 1;
    let big_n = 64 * n;
    let (e, negate) = if e >= big_n { (e - big_n, true) } else { (e, false) };
    if x[n] == 1 {
        // x = 2^N ≡ −1: the result is −2^e.
        let mut i = 0;
        while i <= n {
            x[i] = 0;
            i += 1;
        }
        x[e / 64] = 1u64 << (e % 64);
        if !negate {
            f_neg(x);
        }
        return;
    }
    let q = e / 64;
    let r = (e % 64) as u32;
    let mut i = 0;
    while i < tmp.len() {
        tmp[i] = 0;
        i += 1;
    }
    if r == 0 {
        tmp[q..q + n].copy_from_slice(&x[..n]);
    } else {
        let mut prev: u64 = 0;
        let mut j = 0;
        while j < n {
            tmp[q + j] = (x[j] << r) | (prev >> (64 - r));
            prev = x[j];
            j += 1;
        }
        tmp[q + n] = prev >> (64 - r);
    }
    // x = L − H with L = tmp[..n], H = tmp[n..2n].
    x[..n].copy_from_slice(&tmp[..n]);
    x[n] = 0;
    f_sub(x, &tmp[n..2 * n + 1]);
    if negate {
        f_neg(x);
    }
}

fn f_neg(x: &mut [u64]) {
    let n = x.len() - 1;
    if x.iter().all(|&l| l == 0) {
        return;
    }
    // 2^N + 1 − x
    let mut i = 0;
    while i <= n {
        x[i] = !x[i];
        i += 1;
    }
    // !x = 2^(64(n+1)) − 1 − x; add 2^N + 2 − 2^(64(n+1)).
    let two = [2u64];
    add_assign(x, &two);
    x[n] = x[n].wrapping_add(1);
    f_norm(x);
}

/// `x ← x · y mod 2^N + 1`.
fn f_mul(th: &Th, x: &mut [u64], y: &[u64], prod: &mut [u64], scratch: &mut [u64]) {
    let n = x.len() - 1;
    if x[n] == 1 {
        x.copy_from_slice(y);
        f_neg(x);
        return;
    }
    if y[n] == 1 {
        f_neg(x);
        return;
    }
    mul_balanced(th, prod, &x[..n], &y[..n], scratch, false);
    x[..n].copy_from_slice(&prod[..n]);
    x[n] = 0;
    let mut hi: Vec<u64> = vec![0; n + 1];
    hi[..n].copy_from_slice(&prod[n..2 * n]);
    f_sub(x, &hi);
}

fn ssa_mul(th: &Th, a: &[u64], b: &[u64], k: u32) -> Vec<u64> {
    let total = a.len() + b.len();
    let big_k = 1usize << k;
    let m = (total + big_k - 1) / big_k;
    let unit = if big_k / 2 > 64 { big_k / 2 } else { 64 };
    let need = 128 * m + k as usize;
    let big_n = (need + unit - 1) / unit * unit;
    let n = big_n / 64;
    let n1 = n + 1;
    let mut ea: Vec<u64> = vec![0; big_k * n1];
    let mut eb: Vec<u64> = vec![0; big_k * n1];
    let mut i = 0;
    while i < big_k {
        let lo = i * m;
        if lo < a.len() {
            let hi = if lo + m < a.len() { lo + m } else { a.len() };
            ea[i * n1..i * n1 + hi - lo].copy_from_slice(&a[lo..hi]);
        }
        if lo < b.len() {
            let hi = if lo + m < b.len() { lo + m } else { b.len() };
            eb[i * n1..i * n1 + hi - lo].copy_from_slice(&b[lo..hi]);
        }
        i += 1;
    }
    let mut tmp: Vec<u64> = vec![0; 2 * n + 2];
    let mut t: Vec<u64> = vec![0; n1];
    let step = 2 * big_n / big_k; // ω = 2^step
    ssa_forward(&mut ea, n1, big_k, step, &mut tmp, &mut t);
    ssa_forward(&mut eb, n1, big_k, step, &mut tmp, &mut t);
    let mut prod: Vec<u64> = vec![0; 2 * n];
    let mut scratch: Vec<u64> = vec![0; scratch_len(th, n)];
    i = 0;
    while i < big_k {
        f_mul(th, &mut ea[i * n1..(i + 1) * n1], &eb[i * n1..(i + 1) * n1], &mut prod, &mut scratch);
        i += 1;
    }
    ssa_backward(&mut ea, n1, big_k, step, &mut tmp, &mut t);
    let mut out: Vec<u64> = vec![0; total + n1];
    i = 0;
    while i < big_k {
        let e = &mut ea[i * n1..(i + 1) * n1];
        f_shl(e, 2 * big_n - k as usize, &mut tmp); // divide by K
        if i * m < total {
            add_at(&mut out, i * m, e);
        }
        i += 1;
    }
    out.truncate(total);
    out
}

fn ssa_forward(e: &mut [u64], n1: usize, big_k: usize, step: usize, tmp: &mut [u64], t: &mut [u64]) {
    let mut h = big_k / 2;
    while h >= 1 {
        let stride = big_k / (2 * h); // ω_{2h} = ω^stride
        let mut s = 0;
        while s < big_k {
            let mut j = 0;
            while j < h {
                let (lo, hi) = e.split_at_mut((s + j + h) * n1);
                let x = &mut lo[(s + j) * n1..(s + j + 1) * n1];
                let y = &mut hi[..n1];
                t.copy_from_slice(x);
                f_add(x, y);
                f_sub(t, y);
                y.copy_from_slice(t);
                if j > 0 {
                    f_shl(y, j * stride * step, tmp);
                }
                j += 1;
            }
            s += 2 * h;
        }
        h /= 2;
    }
}

fn ssa_backward(e: &mut [u64], n1: usize, big_k: usize, step: usize, tmp: &mut [u64], t: &mut [u64]) {
    let two_n = step * big_k; // 2N
    let mut h = 1;
    while h < big_k {
        let stride = big_k / (2 * h);
        let mut s = 0;
        while s < big_k {
            let mut j = 0;
            while j < h {
                let (lo, hi) = e.split_at_mut((s + j + h) * n1);
                let x = &mut lo[(s + j) * n1..(s + j + 1) * n1];
                let y = &mut hi[..n1];
                if j > 0 {
                    f_shl(y, two_n - j * stride * step, tmp);
                }
                t.copy_from_slice(x);
                f_add(x, y);
                f_sub(t, y);
                y.copy_from_slice(t);
                j += 1;
            }
            s += 2 * h;
        }
        h *= 2;
    }
}

fn test_square() {
    let mut state: u64 = 0x5eed_0f5e_ed0f_5eed;
    let ladders = [
        Th { kara: 4, toom3: 1000000, toom4: 1000000, toom6: 1000000 },
        Th { kara: 4, toom3: 9, toom4: 16, toom6: 1000000 },
        Th { kara: 4, toom3: 9, toom4: 16, toom6: 26 },
        Th { kara: 1000000, toom3: 6, toom4: 1000000, toom6: 1000000 },
        Th { kara: 1000000, toom3: 1000000, toom4: 12, toom6: 1000000 },
        Th { kara: 1000000, toom3: 1000000, toom4: 1000000, toom6: 26 },
        Th { kara: 24, toom3: 60, toom4: 120, toom6: 200 },
    ];
    let pls = plans(13);
    let mut checked = 0;
    let mut failed = 0;
    let mut n = 1;
    while n < 1500 {
        let a = random_limbs(&mut state, n);
        let want = limbs_mul::square(&a);
        for th in ladders.iter() {
            checked += 1;
            if square(th, &a) != want {
                failed += 1;
                if failed < 10 {
                    println!("SQUARE MISMATCH length {}", n);
                }
            }
        }
        checked += 1;
        if ntt_square(&pls, &a) != want {
            failed += 1;
            if failed < 10 {
                println!("NTT SQUARE MISMATCH length {}", n);
            }
        }
        n += if n < 60 { 1 } else { 1 + n / 10 };
    }
    println!("{} squares checked, {} wrong", checked, failed);
}

fn test_fft() {
    let mut state: u64 = 0x1234_5678_9abc_def1;
    let th = Th { kara: 24, toom3: 130, toom4: 400, toom6: 300 };
    let pls = plans(13);
    let mut checked = 0;
    let mut failed = 0;
    // Totals that take lengths 3·2^k (24, 48, .., 3072) and 2^k, at both radix-4 settings.
    let fixed: [(usize, usize); 17] = [(13, 7), (17, 23), (40, 50), (700, 700), (1100, 1100), (2000, 900), (1, 1), (4, 4), (2048, 2048), (1500, 1400), (4000, 100), (3000, 37), (5000, 1000), (2000, 8), (6000, 300), (4097, 255), (300, 5000)];
    let mut chunked = 0;
    for &(la, lb) in fixed.iter() {
        let (x, y) = if la >= lb { (la, lb) } else { (lb, la) };
        if choose_chunks(x, y) != 0 {
            chunked += 1;
        }
    }
    println!("{} of the fixed products take chunks", chunked);
    for &(la, lb) in fixed.iter() {
        let a = random_limbs(&mut state, la);
        let b = random_limbs(&mut state, lb);
        checked += 1;
        if ntt(&pls, &a, &b) != limbs_mul::mul(&a, &b) {
            failed += 1;
            println!("NTT MISMATCH lengths {} {}", la, lb);
        }
    }
    let mut rep = 0;
    while rep < 120 {
        let lb = 1 + (next(&mut state) % 1500) as usize;
        let la = lb + (next(&mut state) % 3) as usize * (next(&mut state) % (lb as u64 + 1)) as usize;
        let a = random_limbs(&mut state, la);
        let b = random_limbs(&mut state, lb);
        let want = limbs_mul::mul(&a, &b);
        let got = ntt(&pls, &a, &b);
        checked += 1;
        if got != want {
            failed += 1;
            if failed < 10 {
                println!("NTT MISMATCH lengths {} {}", la, lb);
            }
        }
        let k = 2 + (next(&mut state) % 8) as u32;
        let got = ssa_mul(&th, &a, &b, k);
        checked += 1;
        if got != want {
            failed += 1;
            if failed < 10 {
                println!("SSA MISMATCH lengths {} {} k {}", la, lb, k);
            }
        }
        rep += 1;
    }
    // Which shapes the random products took: [power-of-two family, 3·2^k family] × piece count.
    let mut shapes = [[0usize; MAX_PIECES + 1]; 2];
    let mut st: u64 = 0x1234_5678_9abc_def1;
    let mut r = 0;
    while r < 120 {
        let lb = 1 + (next(&mut st) % 1500) as usize;
        let la = lb + (next(&mut st) % 3) as usize * (next(&mut st) % (lb as u64 + 1)) as usize;
        let (pieces, three) = choose_pieces(la + lb);
        shapes[three as usize][pieces.len()] += 1;
        r += 1;
    }
    // One product for each shape the chooser makes, for totals up to 6000.
    let mut seen = [[false; MAX_PIECES + 1]; 2];
    let mut total = 16;
    while total <= 6000 {
        let (pieces, three) = choose_pieces(total);
        if !seen[three as usize][pieces.len()] {
            seen[three as usize][pieces.len()] = true;
            shapes[three as usize][pieces.len()] += 1000;
            let la = total / 2 + 1;
            let a = random_limbs(&mut state, la);
            let b = random_limbs(&mut state, total - la);
            checked += 1;
            if ntt(&pls, &a, &b) != limbs_mul::mul(&a, &b) {
                failed += 1;
                println!("NTT MISMATCH total {} pieces {:?} three {}", total, pieces, three);
            }
        }
        total += 1;
    }
    println!("{} transform products checked, {} wrong; shapes (2^k, 3·2^k by pieces; +1000 per fixed test) {:?}", checked, failed, shapes);
}

fn time_fft() {
    let lengths: [usize; 8] = [256, 512, 1024, 1100, 2048, 3000, 4096, 8192];
    let th = Th { kara: 32, toom3: 130, toom4: 400, toom6: 300 };
    let pls = plans(15);
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    println!("{:>8} {:>12} {:>12} {:>12} {:>4}", "limbs", "toom", "ntt", "ssa best", "k");
    let only = arg(2, 0);
    let only_alg = arg(3, 9);
    for &n in lengths.iter() {
        let mut a: Vec<u64> = Vec::with_capacity(n);
        let mut b: Vec<u64> = Vec::with_capacity(n);
        let mut i = 0;
        while i < n {
            a.push(next(&mut state));
            b.push(next(&mut state));
            i += 1;
        }
        if only != 0 && n != only {
            continue;
        }
        let rounds = core::cmp::max(4, (1usize << 28) / (n * n));
        let mut best = [f64::MAX; 3];
        let mut best_k = 0;
        let mut alg = 0;
        while alg < 3 {
            if only_alg != 9 && alg != only_alg {
                alg += 1;
                continue;
            }
            let mut k: u32 = if alg == 2 { 3 } else { 0 };
            let k_end: u32 = if alg == 2 { 11 } else { 0 };
            loop {
                let mut rep = 0;
                while rep < 3 {
                    let start = Instant::now();
                    let mut r = 0;
                    while r < rounds {
                        let p = match alg {
                            0 => mul(&th, &a, &b),
                            1 => ntt(&pls, &a, &b),
                            _ => ssa_mul(&th, &a, &b, k),
                        };
                        checksum = checksum.wrapping_add(p[n]);
                        r += 1;
                    }
                    let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                    if ns < best[alg] {
                        best[alg] = ns;
                        if alg == 2 {
                            best_k = k;
                        }
                    }
                    rep += 1;
                }
                k += 1;
                if k > k_end {
                    break;
                }
            }
            alg += 1;
        }
        println!("{:>8} {:>12.0} {:>12.0} {:>12.0} {:>4}", n, best[0], best[1], best[2], best_k);
    }
    println!("checksum {}", checksum);
}

/// Toom ladder against the small-prime transform over many lengths, to place the crossover.
fn sweep() {
    let th = Th { kara: 32, toom3: 130, toom4: 400, toom6: 300 };
    let pls = plans(15);
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    let mut n = 160;
    while n <= 1600 {
        let a = random_limbs(&mut state, n);
        let b = random_limbs(&mut state, n);
        let rounds = core::cmp::max(4, (1usize << 27) / (n * n));
        let mut best = [f64::MAX; 2];
        let mut rep = 0;
        while rep < 3 {
            let mut alg = 0;
            while alg < 2 {
                let start = Instant::now();
                let mut r = 0;
                while r < rounds {
                    let p = if alg == 0 { mul(&th, &a, &b) } else { ntt(&pls, &a, &b) };
                    checksum = checksum.wrapping_add(p[n]);
                    r += 1;
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best[alg] {
                    best[alg] = ns;
                }
                alg += 1;
            }
            rep += 1;
        }
        println!("{:>6} {:>10.0} {:>10.0} {:>6.2}", n, best[0], best[1], best[1] / best[0]);
        n += n / 8;
    }
    println!("checksum {}", checksum);
}

/// Whether the transform beats the ladder for `la × lb` (`la ≥ lb`), from `crossover`: the
/// shorter operand's length from which it wins falls with the ratio `la/lb`.
fn use_transform(la: usize, lb: usize, sq: bool) -> bool {
    if sq {
        return la >= 320;
    }
    let from = if 2 * la < 3 * lb {
        300
    } else if 2 * la < 5 * lb {
        200
    } else if la < 6 * lb {
        140
    } else if la < 12 * lb {
        85
    } else if la < 32 * lb {
        60
    } else if la < 128 * lb {
        40
    } else {
        32
    };
    lb >= from
}

/// The whole multiplication: the ladder or the transform.
fn multiply(th: &Th, pls: &[Plan; 3], a: &[u64], b: &[u64]) -> Vec<u64> {
    let (la, lb) = if a.len() >= b.len() { (a.len(), b.len()) } else { (b.len(), a.len()) };
    if use_transform(la, lb, false) { ntt(pls, a, b) } else { mul(th, a, b) }
}

/// Each stage of a balanced transform product of `n` limbs (one piece of 2n points), timed on
/// buffers kept between runs, in ns per call.
fn parts(n: usize) {
    let pls = plans(17);
    let pl = &pls[0];
    let f = pl.f;
    let len = 2 * n;
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let a = random_limbs(&mut state, n);
    let mut hi: Vec<f64> = vec![0.0; len];
    let mut lo: Vec<f64> = vec![0.0; len];
    let mut r: Vec<f64> = vec![0.0; len];
    let mut r1: Vec<f64> = vec![0.0; len];
    let mut r2: Vec<f64> = vec![0.0; len];
    let rounds = core::cmp::max(20, (1usize << 25) / len);
    let mut sink = 0.0;
    let mut stage = 0;
    while stage < 7 {
        let mut best = f64::MAX;
        let mut rep = 0;
        while rep < 5 {
            let start = Instant::now();
            let mut k = 0;
            while k < rounds {
                match stage {
                    0 => halves(&a, &mut hi, &mut lo),
                    1 => residues(f, &mut r, &hi, &lo),
                    2 => forward_rec(pl, &mut r),
                    3 => backward_rec(pl, &mut r),
                    4 => {
                        let vp = V4::splat(f.p);
                        let vpinv = V4::splat(f.pinv);
                        let mut i = 0;
                        while i < len {
                            let x = V4::from_slice(&r[i..i + 4]);
                            vmulmod(vp, vpinv, x, x).copy_to_slice(&mut r[i..i + 4]);
                            i += 4;
                        }
                    }
                    5 => {
                        r1.copy_from_slice(&r);
                        r2.copy_from_slice(&r);
                        let out = crt(&mut r, &mut r1, &mut r2, len, [1, 1, 1]);
                        sink += out[n] as f64;
                        residues(f, &mut r, &hi, &lo);
                    }
                    _ => {
                        let v: Vec<f64> = vec![0.0; 6 * len];
                        sink += v[len];
                    }
                }
                k += 1;
            }
            let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
            if ns < best {
                best = ns;
            }
            rep += 1;
        }
        let names = ["halves", "residues", "forward", "backward", "pointwise", "crt (+2 copies, residues)", "allocate 6 arrays"];
        println!("{:>28} {:>10.0}", names[stage], best);
        sink += r[1];
        stage += 1;
    }
    println!("sink {}", sink);
}

/// The schoolbook kernels at small lengths: ns per product, and per limb².
fn base() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let lengths: [usize; 9] = [2, 4, 8, 12, 16, 24, 32, 48, 64];
    let mut checksum: u64 = 0;
    println!("{:>4} {:>9} {:>7} {:>9} {:>7} {:>9} {:>7}", "n", "mul2", "/n²", "mul1", "/n²", "sqr", "/n²");
    for &n in lengths.iter() {
        let a = random_limbs(&mut state, n);
        let b = random_limbs(&mut state, n);
        let mut r: Vec<u64> = vec![0; 2 * n];
        let rounds = (1usize << 24) / (n * n);
        let mut best = [f64::MAX; 3];
        let mut rep = 0;
        while rep < 5 {
            let mut alg = 0;
            while alg < 3 {
                let start = Instant::now();
                let mut k = 0;
                while k < rounds {
                    match alg {
                        0 => mul_basecase2(&mut r, &a, &b),
                        1 => mul_basecase(&mut r, &a, &b),
                        _ => sqr_basecase(&mut r, &a),
                    }
                    checksum = checksum.wrapping_add(r[n]);
                    k += 1;
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best[alg] {
                    best[alg] = ns;
                }
                alg += 1;
            }
            rep += 1;
        }
        let nn = (n * n) as f64;
        println!("{:>4} {:>9.1} {:>7.3} {:>9.1} {:>7.3} {:>9.1} {:>7.3}", n, best[0], best[0] / nn, best[1], best[1] / nn, best[2], best[2] / nn);
    }
    println!("checksum {}", checksum);
}

/// Where the transform overtakes the ladder: for each ratio `la/lb` (0 for squares), `lb` grows
/// by eighths and each line gives transform time / ladder time.
fn crossover() {
    let th = Th { kara: 32, toom3: 130, toom4: 400, toom6: 300 };
    let pls = plans(17);
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    let runs: [(usize, usize, usize); 10] =
        [(0, 96, 900), (1, 96, 900), (2, 64, 600), (3, 64, 600), (4, 64, 600), (8, 48, 400),
         (16, 32, 300), (64, 32, 300), (256, 32, 300), (1024, 24, 120)];
    for &(ratio, from, to) in runs.iter() {
        let mut m = from;
        while m <= to {
            let sq = ratio == 0;
            let n = if sq { m } else { ratio * m };
            let a = random_limbs(&mut state, n);
            let b = random_limbs(&mut state, m);
            let rounds = core::cmp::max(4, (1usize << 26) / (n * m));
            let mut best = [f64::MAX; 2];
            let mut rep = 0;
            while rep < 3 {
                let mut alg = 0;
                while alg < 2 {
                    let start = Instant::now();
                    let mut r = 0;
                    while r < rounds {
                        let p = match (alg, sq) {
                            (0, true) => square(&th, &a),
                            (0, false) => mul(&th, &a, &b),
                            (_, true) => ntt_square(&pls, &a),
                            _ => ntt(&pls, &a, &b),
                        };
                        checksum = checksum.wrapping_add(p[m / 2]);
                        r += 1;
                    }
                    let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                    if ns < best[alg] {
                        best[alg] = ns;
                    }
                    alg += 1;
                }
                rep += 1;
            }
            println!("ratio {} lb {} ladder {:.0} ntt {:.0} {:.2}", ratio, m, best[0], best[1], best[1] / best[0]);
            m += m / 8;
        }
    }
    println!("checksum {}", checksum);
}

/// Squares and unbalanced products: the Toom ladder (chunks of the longer operand) and the
/// transform; the same list as the Malachite and GMP harnesses.
fn shapes() {
    let list: [(usize, usize); 21] = [
        (32, 0), (64, 0), (128, 0), (256, 0), (512, 0), (1024, 0), (2048, 0), (4096, 0), (8192, 0),
        (256, 128), (256, 64), (256, 16), (1024, 512), (1024, 256), (1024, 64),
        (4096, 2048), (4096, 1024), (4096, 256), (16384, 8192), (16384, 4096), (16384, 1024),
    ];
    let th = Th { kara: 32, toom3: 130, toom4: 400, toom6: 300 };
    let pls = plans(15);
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    for &(n, m0) in list.iter() {
        let sq = m0 == 0;
        let m = if sq { n } else { m0 };
        let a = random_limbs(&mut state, n);
        let b = random_limbs(&mut state, m);
        let rounds = core::cmp::max(4, (1usize << 27) / (n * m));
        let mut best = [f64::MAX; 2];
        let mut rep = 0;
        while rep < 3 {
            let mut alg = 0;
            while alg < 2 {
                let start = Instant::now();
                let mut r = 0;
                while r < rounds {
                    let p = match (alg, sq) {
                        (0, true) => square(&th, &a),
                        (0, false) => mul(&th, &a, &b),
                        (_, true) => ntt_square(&pls, &a),
                        _ => ntt(&pls, &a, &b),
                    };
                    checksum = checksum.wrapping_add(p[n / 2]);
                    r += 1;
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best[alg] {
                    best[alg] = ns;
                }
                alg += 1;
            }
            rep += 1;
        }
        if sq {
            println!("sq {} {:.0} {:.0}", n, best[0], best[1]);
        } else {
            println!("mul {} {} {:.0} {:.0}", n, m, best[0], best[1]);
        }
    }
    println!("checksum {}", checksum);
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
        test_fft();
        test_square();
    } else if what == "crossover" {
        crossover();
    } else if what == "shapes" {
        shapes();
    } else if what == "sweep" {
        sweep();
    } else if what == "base" {
        base();
    } else if what == "loop" {
        // One shape many times, for profiles: `loop la lb count`.
        let pls = plans(17);
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let a = random_limbs(&mut state, arg(2, 1024));
        let b = random_limbs(&mut state, arg(3, 1024));
        let mut sum: u64 = 0;
        let mut k = 0;
        while k < arg(4, 1000) {
            sum = sum.wrapping_add(ntt(&pls, &a, &b)[7]);
            k += 1;
        }
        println!("{}", sum);
    } else if what == "parts" {
        parts(arg(2, 4096));
    } else if what == "pieces" {
        let mut i = 2;
        while let Some(t) = std::env::args().nth(i) {
            let total: usize = t.parse().unwrap();
            let (pieces, three) = choose_pieces(total);
            println!("{} {:?} three {}", total, pieces, three);
            i += 1;
        }
    } else if what == "fft" {
        time_fft();
    } else {
        let th = Th { kara: arg(2, 32), toom3: arg(3, 100000000), toom4: arg(4, 100000000), toom6: arg(6, 100000000) };
        time(&th, "ns per balanced product");
    }
}
