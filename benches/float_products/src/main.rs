// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Runs `x·y + z·w` and `x·y − z·w` on `Float`s: hashes the results over special values, small numbers, random
//! ones (near each other, cancelling, or far apart) and the ends of the range, then times them on operands
//! of `n` limbs.

use base::arithmetic::{MulAddMul, MulAddMulAssign, MulSubMul, MulSubMulAssign};
use base::rounding::RoundingMode;
use core::cmp::Ordering;
use float::Float;
use natural::Natural;
use std::time::Instant;

fn from_limbs(xs: Vec<u64>) -> Natural {
    Natural::from_owned_limbs_asc(xs)
}

fn nan() -> Float { Float::nan() }
fn infinity() -> Float { Float::infinity() }
fn negative_infinity() -> Float { Float::negative_infinity() }
fn zero() -> Float { Float::zero() }
fn negative_zero() -> Float { Float::negative_zero() }

// `±n / 2^k`, with `n` rounded to `prec` bits.
fn build(n: Natural, prec: u64, k: u64, negative: bool) -> Float {
    if prec == 0 {
        panic!("precision 0");
    }
    let x = Float::from_natural_prec_round(n, prec, RoundingMode::Nearest).0 >> k;
    if negative { -x } else { x }
}

// In hexadecimal, with the precision.
fn show(x: &Float) -> String { format!("{:#x}", x) }

// `x·y + z·t` or, if `sub`, `x·y − z·t`, by mode `w`: Floor, Ceiling, Down, Up, Nearest.
fn fused(x: &Float, y: &Float, z: &Float, t: &Float, sub: bool, prec: u64, w: usize) -> (Float, Ordering) {
    if prec == 0 {
        panic!("precision 0");
    }
    if sub {
        match w {
            0 => x.mul_sub_mul_prec_round_ref_ref_ref_ref(y, z, t, prec, RoundingMode::Floor),
            1 => x.mul_sub_mul_prec_round_ref_ref_ref_ref(y, z, t, prec, RoundingMode::Ceiling),
            2 => x.mul_sub_mul_prec_round_ref_ref_ref_ref(y, z, t, prec, RoundingMode::Down),
            3 => x.mul_sub_mul_prec_round_ref_ref_ref_ref(y, z, t, prec, RoundingMode::Up),
            _ => x.mul_sub_mul_prec_round_ref_ref_ref_ref(y, z, t, prec, RoundingMode::Nearest),
        }
    } else {
        match w {
            0 => x.mul_add_mul_prec_round_ref_ref_ref_ref(y, z, t, prec, RoundingMode::Floor),
            1 => x.mul_add_mul_prec_round_ref_ref_ref_ref(y, z, t, prec, RoundingMode::Ceiling),
            2 => x.mul_add_mul_prec_round_ref_ref_ref_ref(y, z, t, prec, RoundingMode::Down),
            3 => x.mul_add_mul_prec_round_ref_ref_ref_ref(y, z, t, prec, RoundingMode::Up),
            _ => x.mul_add_mul_prec_round_ref_ref_ref_ref(y, z, t, prec, RoundingMode::Nearest),
        }
    }
}

// Every other way to call them.
fn forms(hash: &mut u64, x: &Float, y: &Float, z: &Float, t: &Float, prec: u64) {
    if prec == 0 {
        panic!("precision 0");
    }
    add(hash, &x.clone().mul_add_mul_prec_round(y.clone(), z.clone(), t.clone(), prec, RoundingMode::Floor));
    add(hash, &x.clone().mul_add_mul_prec_round_val_val_val_ref(y.clone(), z.clone(), t, prec, RoundingMode::Ceiling));
    add(hash, &x.clone().mul_add_mul_prec_round_val_val_ref_val(y.clone(), z, t.clone(), prec, RoundingMode::Down));
    add(hash, &x.clone().mul_add_mul_prec_round_val_val_ref_ref(y.clone(), z, t, prec, RoundingMode::Up));
    add(hash, &x.clone().mul_add_mul_prec_round_val_ref_val_val(y, z.clone(), t.clone(), prec, RoundingMode::Nearest));
    add(hash, &x.clone().mul_add_mul_prec_round_val_ref_val_ref(y, z.clone(), t, prec, RoundingMode::Floor));
    add(hash, &x.clone().mul_add_mul_prec_round_val_ref_ref_val(y, z, t.clone(), prec, RoundingMode::Ceiling));
    add(hash, &x.clone().mul_add_mul_prec_round_val_ref_ref_ref(y, z, t, prec, RoundingMode::Down));
    add(hash, &x.mul_add_mul_prec_round_ref_ref_ref_ref(y, z, t, prec, RoundingMode::Up));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_round_assign(y.clone(), z.clone(), t.clone(), prec, RoundingMode::Nearest);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_round_assign_val_val_ref(y.clone(), z.clone(), t, prec, RoundingMode::Floor);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_round_assign_val_ref_val(y.clone(), z, t.clone(), prec, RoundingMode::Ceiling);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_round_assign_val_ref_ref(y.clone(), z, t, prec, RoundingMode::Down);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_round_assign_ref_val_val(y, z.clone(), t.clone(), prec, RoundingMode::Up);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_round_assign_ref_val_ref(y, z.clone(), t, prec, RoundingMode::Nearest);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_round_assign_ref_ref_val(y, z, t.clone(), prec, RoundingMode::Floor);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_round_assign_ref_ref_ref(y, z, t, prec, RoundingMode::Ceiling);
    add(hash, &(r, o));
    add(hash, &x.clone().mul_add_mul_prec(y.clone(), z.clone(), t.clone(), prec));
    add(hash, &x.clone().mul_add_mul_prec_val_val_val_ref(y.clone(), z.clone(), t, prec));
    add(hash, &x.clone().mul_add_mul_prec_val_val_ref_val(y.clone(), z, t.clone(), prec));
    add(hash, &x.clone().mul_add_mul_prec_val_val_ref_ref(y.clone(), z, t, prec));
    add(hash, &x.clone().mul_add_mul_prec_val_ref_val_val(y, z.clone(), t.clone(), prec));
    add(hash, &x.clone().mul_add_mul_prec_val_ref_val_ref(y, z.clone(), t, prec));
    add(hash, &x.clone().mul_add_mul_prec_val_ref_ref_val(y, z, t.clone(), prec));
    add(hash, &x.clone().mul_add_mul_prec_val_ref_ref_ref(y, z, t, prec));
    add(hash, &x.mul_add_mul_prec_ref_ref_ref_ref(y, z, t, prec));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_assign(y.clone(), z.clone(), t.clone(), prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_assign_val_val_ref(y.clone(), z.clone(), t, prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_assign_val_ref_val(y.clone(), z, t.clone(), prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_assign_val_ref_ref(y.clone(), z, t, prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_assign_ref_val_val(y, z.clone(), t.clone(), prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_assign_ref_val_ref(y, z.clone(), t, prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_assign_ref_ref_val(y, z, t.clone(), prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_prec_assign_ref_ref_ref(y, z, t, prec);
    add(hash, &(r, o));
    add(hash, &x.clone().mul_add_mul_round(y.clone(), z.clone(), t.clone(), RoundingMode::Nearest));
    add(hash, &x.clone().mul_add_mul_round_val_val_val_ref(y.clone(), z.clone(), t, RoundingMode::Floor));
    add(hash, &x.clone().mul_add_mul_round_val_val_ref_val(y.clone(), z, t.clone(), RoundingMode::Ceiling));
    add(hash, &x.clone().mul_add_mul_round_val_val_ref_ref(y.clone(), z, t, RoundingMode::Down));
    add(hash, &x.clone().mul_add_mul_round_val_ref_val_val(y, z.clone(), t.clone(), RoundingMode::Up));
    add(hash, &x.clone().mul_add_mul_round_val_ref_val_ref(y, z.clone(), t, RoundingMode::Nearest));
    add(hash, &x.clone().mul_add_mul_round_val_ref_ref_val(y, z, t.clone(), RoundingMode::Floor));
    add(hash, &x.clone().mul_add_mul_round_val_ref_ref_ref(y, z, t, RoundingMode::Ceiling));
    add(hash, &x.mul_add_mul_round_ref_ref_ref_ref(y, z, t, RoundingMode::Down));
    let mut r = x.clone();
    let o = r.mul_add_mul_round_assign(y.clone(), z.clone(), t.clone(), RoundingMode::Up);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_round_assign_val_val_ref(y.clone(), z.clone(), t, RoundingMode::Nearest);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_round_assign_val_ref_val(y.clone(), z, t.clone(), RoundingMode::Floor);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_round_assign_val_ref_ref(y.clone(), z, t, RoundingMode::Ceiling);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_round_assign_ref_val_val(y, z.clone(), t.clone(), RoundingMode::Down);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_round_assign_ref_val_ref(y, z.clone(), t, RoundingMode::Up);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_round_assign_ref_ref_val(y, z, t.clone(), RoundingMode::Nearest);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_add_mul_round_assign_ref_ref_ref(y, z, t, RoundingMode::Floor);
    add(hash, &(r, o));
    add(hash, &(x.clone().mul_add_mul(y.clone(), z.clone(), t.clone()), Ordering::Equal));
    add(hash, &(x.clone().mul_add_mul(y.clone(), z.clone(), t), Ordering::Equal));
    add(hash, &(x.clone().mul_add_mul(y.clone(), z, t.clone()), Ordering::Equal));
    add(hash, &(x.clone().mul_add_mul(y.clone(), z, t), Ordering::Equal));
    add(hash, &(x.clone().mul_add_mul(y, z.clone(), t.clone()), Ordering::Equal));
    add(hash, &(x.clone().mul_add_mul(y, z.clone(), t), Ordering::Equal));
    add(hash, &(x.clone().mul_add_mul(y, z, t.clone()), Ordering::Equal));
    add(hash, &(x.clone().mul_add_mul(y, z, t), Ordering::Equal));
    add(hash, &(x.mul_add_mul(y, z, t), Ordering::Equal));
    let mut r = x.clone();
    r.mul_add_mul_assign(y.clone(), z.clone(), t.clone());
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_add_mul_assign(y.clone(), z.clone(), t);
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_add_mul_assign(y.clone(), z, t.clone());
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_add_mul_assign(y.clone(), z, t);
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_add_mul_assign(y, z.clone(), t.clone());
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_add_mul_assign(y, z.clone(), t);
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_add_mul_assign(y, z, t.clone());
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_add_mul_assign(y, z, t);
    add(hash, &(r, Ordering::Equal));
    add(hash, &x.clone().mul_sub_mul_prec_round(y.clone(), z.clone(), t.clone(), prec, RoundingMode::Ceiling));
    add(hash, &x.clone().mul_sub_mul_prec_round_val_val_val_ref(y.clone(), z.clone(), t, prec, RoundingMode::Down));
    add(hash, &x.clone().mul_sub_mul_prec_round_val_val_ref_val(y.clone(), z, t.clone(), prec, RoundingMode::Up));
    add(hash, &x.clone().mul_sub_mul_prec_round_val_val_ref_ref(y.clone(), z, t, prec, RoundingMode::Nearest));
    add(hash, &x.clone().mul_sub_mul_prec_round_val_ref_val_val(y, z.clone(), t.clone(), prec, RoundingMode::Floor));
    add(hash, &x.clone().mul_sub_mul_prec_round_val_ref_val_ref(y, z.clone(), t, prec, RoundingMode::Ceiling));
    add(hash, &x.clone().mul_sub_mul_prec_round_val_ref_ref_val(y, z, t.clone(), prec, RoundingMode::Down));
    add(hash, &x.clone().mul_sub_mul_prec_round_val_ref_ref_ref(y, z, t, prec, RoundingMode::Up));
    add(hash, &x.mul_sub_mul_prec_round_ref_ref_ref_ref(y, z, t, prec, RoundingMode::Nearest));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_round_assign(y.clone(), z.clone(), t.clone(), prec, RoundingMode::Floor);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_round_assign_val_val_ref(y.clone(), z.clone(), t, prec, RoundingMode::Ceiling);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_round_assign_val_ref_val(y.clone(), z, t.clone(), prec, RoundingMode::Down);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_round_assign_val_ref_ref(y.clone(), z, t, prec, RoundingMode::Up);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_round_assign_ref_val_val(y, z.clone(), t.clone(), prec, RoundingMode::Nearest);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_round_assign_ref_val_ref(y, z.clone(), t, prec, RoundingMode::Floor);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_round_assign_ref_ref_val(y, z, t.clone(), prec, RoundingMode::Ceiling);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_round_assign_ref_ref_ref(y, z, t, prec, RoundingMode::Down);
    add(hash, &(r, o));
    add(hash, &x.clone().mul_sub_mul_prec(y.clone(), z.clone(), t.clone(), prec));
    add(hash, &x.clone().mul_sub_mul_prec_val_val_val_ref(y.clone(), z.clone(), t, prec));
    add(hash, &x.clone().mul_sub_mul_prec_val_val_ref_val(y.clone(), z, t.clone(), prec));
    add(hash, &x.clone().mul_sub_mul_prec_val_val_ref_ref(y.clone(), z, t, prec));
    add(hash, &x.clone().mul_sub_mul_prec_val_ref_val_val(y, z.clone(), t.clone(), prec));
    add(hash, &x.clone().mul_sub_mul_prec_val_ref_val_ref(y, z.clone(), t, prec));
    add(hash, &x.clone().mul_sub_mul_prec_val_ref_ref_val(y, z, t.clone(), prec));
    add(hash, &x.clone().mul_sub_mul_prec_val_ref_ref_ref(y, z, t, prec));
    add(hash, &x.mul_sub_mul_prec_ref_ref_ref_ref(y, z, t, prec));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_assign(y.clone(), z.clone(), t.clone(), prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_assign_val_val_ref(y.clone(), z.clone(), t, prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_assign_val_ref_val(y.clone(), z, t.clone(), prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_assign_val_ref_ref(y.clone(), z, t, prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_assign_ref_val_val(y, z.clone(), t.clone(), prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_assign_ref_val_ref(y, z.clone(), t, prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_assign_ref_ref_val(y, z, t.clone(), prec);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_prec_assign_ref_ref_ref(y, z, t, prec);
    add(hash, &(r, o));
    add(hash, &x.clone().mul_sub_mul_round(y.clone(), z.clone(), t.clone(), RoundingMode::Floor));
    add(hash, &x.clone().mul_sub_mul_round_val_val_val_ref(y.clone(), z.clone(), t, RoundingMode::Ceiling));
    add(hash, &x.clone().mul_sub_mul_round_val_val_ref_val(y.clone(), z, t.clone(), RoundingMode::Down));
    add(hash, &x.clone().mul_sub_mul_round_val_val_ref_ref(y.clone(), z, t, RoundingMode::Up));
    add(hash, &x.clone().mul_sub_mul_round_val_ref_val_val(y, z.clone(), t.clone(), RoundingMode::Nearest));
    add(hash, &x.clone().mul_sub_mul_round_val_ref_val_ref(y, z.clone(), t, RoundingMode::Floor));
    add(hash, &x.clone().mul_sub_mul_round_val_ref_ref_val(y, z, t.clone(), RoundingMode::Ceiling));
    add(hash, &x.clone().mul_sub_mul_round_val_ref_ref_ref(y, z, t, RoundingMode::Down));
    add(hash, &x.mul_sub_mul_round_ref_ref_ref_ref(y, z, t, RoundingMode::Up));
    let mut r = x.clone();
    let o = r.mul_sub_mul_round_assign(y.clone(), z.clone(), t.clone(), RoundingMode::Nearest);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_round_assign_val_val_ref(y.clone(), z.clone(), t, RoundingMode::Floor);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_round_assign_val_ref_val(y.clone(), z, t.clone(), RoundingMode::Ceiling);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_round_assign_val_ref_ref(y.clone(), z, t, RoundingMode::Down);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_round_assign_ref_val_val(y, z.clone(), t.clone(), RoundingMode::Up);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_round_assign_ref_val_ref(y, z.clone(), t, RoundingMode::Nearest);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_round_assign_ref_ref_val(y, z, t.clone(), RoundingMode::Floor);
    add(hash, &(r, o));
    let mut r = x.clone();
    let o = r.mul_sub_mul_round_assign_ref_ref_ref(y, z, t, RoundingMode::Ceiling);
    add(hash, &(r, o));
    add(hash, &(x.clone().mul_sub_mul(y.clone(), z.clone(), t.clone()), Ordering::Equal));
    add(hash, &(x.clone().mul_sub_mul(y.clone(), z.clone(), t), Ordering::Equal));
    add(hash, &(x.clone().mul_sub_mul(y.clone(), z, t.clone()), Ordering::Equal));
    add(hash, &(x.clone().mul_sub_mul(y.clone(), z, t), Ordering::Equal));
    add(hash, &(x.clone().mul_sub_mul(y, z.clone(), t.clone()), Ordering::Equal));
    add(hash, &(x.clone().mul_sub_mul(y, z.clone(), t), Ordering::Equal));
    add(hash, &(x.clone().mul_sub_mul(y, z, t.clone()), Ordering::Equal));
    add(hash, &(x.clone().mul_sub_mul(y, z, t), Ordering::Equal));
    add(hash, &(x.mul_sub_mul(y, z, t), Ordering::Equal));
    let mut r = x.clone();
    r.mul_sub_mul_assign(y.clone(), z.clone(), t.clone());
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_sub_mul_assign(y.clone(), z.clone(), t);
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_sub_mul_assign(y.clone(), z, t.clone());
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_sub_mul_assign(y.clone(), z, t);
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_sub_mul_assign(y, z.clone(), t.clone());
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_sub_mul_assign(y, z.clone(), t);
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_sub_mul_assign(y, z, t.clone());
    add(hash, &(r, Ordering::Equal));
    let mut r = x.clone();
    r.mul_sub_mul_assign(y, z, t);
    add(hash, &(r, Ordering::Equal));
}

fn next(state: &mut u64) -> u64 {
    // xorshift64
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

fn random_bits(state: &mut u64, bits: u64) -> Vec<u64> {
    let n = ((bits + 63) / 64) as usize;
    let mut xs = Vec::with_capacity(n);
    for _ in 0..n {
        xs.push(next(state));
    }
    let r = bits % 64;
    if r != 0 {
        xs[n - 1] &= (1u64 << r) - 1;
    }
    xs[n - 1] |= 1u64 << ((bits + 63) % 64);
    if next(state) % 2 == 0 {
        let zeros = (next(state) % bits) as usize;
        for i in 0..zeros / 64 {
            xs[i] = 0;
        }
        if zeros % 64 != 0 && zeros / 64 < n - 1 {
            xs[zeros / 64] &= !((1u64 << (zeros % 64)) - 1);
        }
    }
    xs
}

fn mix(hash: &mut u64, c: u64) {
    *hash = hash.wrapping_mul(0x100000001b3).wrapping_add(c);
}

fn add(hash: &mut u64, r: &(Float, Ordering)) {
    for b in show(&r.0).bytes() {
        mix(hash, b as u64);
    }
    mix(hash, match r.1 {
        Ordering::Less => 1,
        Ordering::Equal => 2,
        Ordering::Greater => 3,
    });
}

fn less(o: Ordering) -> u64 { (o == Ordering::Less) as u64 }

// `prec` random bits, times `2^e`.
fn full(state: &mut u64, prec: u64, e: i64) -> Float {
    let n = ((prec + 63) / 64) as usize;
    let mut xs = Vec::with_capacity(n);
    for _ in 0..n {
        xs.push(next(state) | 1);
    }
    if n == 0 || prec == 0 {
        panic!("precision 0");
    }
    xs[n - 1] = (xs[n - 1] | (1u64 << 63)) >> ((64 - prec % 64) % 64);
    let x = build(from_limbs(xs), prec, 0, false);
    if e >= 0 { x << (e as u64) } else { x >> (e.unsigned_abs()) }
}

// `±n · 2^e`, with `n` of `bits` random bits, kept to `prec` bits.
fn random(state: &mut u64, bits: u64, prec: u64, e: i64) -> Float {
    let negative = next(state) % 2 == 1;
    if bits == 0 {
        panic!("no bits");
    }
    let x = build(from_limbs(random_bits(state, bits)), prec, 0, negative);
    if e >= 0 { x << (e as u64) } else { x >> (e.unsigned_abs()) }
}

fn over(y: &Float, z: &Float, prec: u64) -> Float {
    if prec == 0 {
        panic!("precision 0");
    }
    y.div_prec_ref_ref(z, prec).0
}

fn times(y: &Float, z: &Float, prec: u64) -> Float {
    if prec == 0 {
        panic!("precision 0");
    }
    y.mul_prec_ref_ref(z, prec).0
}

fn all(h: &mut [u64; 5], x: &Float, y: &Float, z: &Float, t: &Float, prec: u64) {
    for w in 0..5usize {
        add(&mut h[w], &fused(x, y, z, t, false, prec, w));
        add(&mut h[w], &fused(x, y, z, t, true, prec, w));
    }
}

fn hashes(state: &mut u64) {
    let mut h = [0u64; 5];
    let mut cases = 0u64;
    let special = [nan(), infinity(), negative_infinity(), zero(), negative_zero(), build(Natural::from(3u64), 2, 0, false), build(Natural::from(5u64), 70, 1, true)];
    let mut form = 0u64;
    for x in special.iter() {
        for y in special.iter() {
            for z in special.iter() {
                for t in special.iter() {
                    all(&mut h, x, y, z, t, 3);
                    if cases % 5 == 0 {
                        forms(&mut form, x, y, z, t, 4);
                    }
                    cases += 1;
                }
            }
        }
    }
    println!("special {:016x} forms {:016x}", h[0] ^ h[4], form);
    // Few bits: every sum of small numbers, ties and cancellations among them.
    for x in 0..40u64 {
        for y in 1..12u64 {
            for z in 1..8u64 {
                let a = build(Natural::from(x), 6, x % 3, x % 2 == 1);
                let b = build(Natural::from(y), 4, y % 2, false);
                let c = build(Natural::from(z), 67, 0, z % 2 == 0);
                let d = build(Natural::from(1 + (3 * x + z) % 13), 4, 1, false);
                all(&mut h, &a, &b, &c, &d, 1 + (x + y) % 5);
                cases += 1;
            }
        }
    }
    println!("small {:016x}", h[1] ^ h[2] ^ h[3]);
    for i in 0..12000u64 {
        let top = if i % 8 == 0 { 700 } else if i % 2 == 0 { 64 } else { 200 };
        let (p, q, r) = (1 + next(state) % top, 1 + next(state) % top, 1 + next(state) % top);
        let g = next(state);
        let y = random(state, p, p + g % 3 * 40, 0);
        let z = random(state, q, q, 0);
        let prec = 1 + next(state) % (if i % 3 == 0 { 64 } else { top });
        let x = match i % 6 {
            // Near the product, on either side.
            0 => random(state, r, r, (p + q) as i64 - r as i64 + (g % 5) as i64 - 2),
            // The product to some precision, exact or not, for cancellation.
            1 => times(&y, &z, r),
            2 => times(&y, &z, p + q - g % 3 % (p + q)),
            // Any gap.
            3 => random(state, r, r, (g % (2 * top + 300)) as i64),
            4 => random(state, r, r, -((g % (2 * top + 300)) as i64)),
            // Close to the end of each other's bits.
            _ => random(state, r, r, (p + q + prec) as i64 - r as i64 + (g % 9) as i64 - 4),
        };
        // `x·t`: `t` is 1, or `x` is split between the two factors.
        let s = 1 + next(state) % top;
        let (x, t) = if i % 5 == 0 {
            (x, build(Natural::from(1u64), s, 0, i % 2 == 0))
        } else if i % 5 == 1 {
            (-y.clone(), z.clone())
        } else {
            let t = random(state, s, s, -(s as i64));
            (x, t)
        };
        all(&mut h, &x, &t, &y, &z, prec);
        all(&mut h, &y, &z, &x, &t, prec);
        if i % 60 == 0 {
            forms(&mut form, &x, &t, &y, &z, prec);
        }
        cases += 1;
    }
    println!("random {:016x} forms {:016x}", h[0] ^ h[4], form);
    // The ends of the range: products that overflow or underflow by themselves.
    let big = (1i64 << 30) - 1;
    for i in 0..3000u64 {
        let (p, q, r) = (1 + next(state) % 130, 1 + next(state) % 130, 1 + next(state) % 130);
        let j = (next(state) % 6) as i64;
        let prec = 1 + next(state) % 130;
        let up = i % 2 == 0;
        let g = next(state);
        let y = random(state, p, p, if up { big - p as i64 - j } else { -big - p as i64 + j });
        let z = random(state, q, q, if i % 4 < 2 { (g % 5) as i64 - q as i64 - 2 } else if up { big - q as i64 } else { -big - q as i64 });
        let x = match i % 5 {
            0 | 1 => random(state, r, r, if up { big - r as i64 - (g % 4) as i64 } else { -big - r as i64 + (g % 4) as i64 }),
            2 => times(&y, &z, 1 + r),
            3 => zero(),
            _ => random(state, r, r, 0),
        };
        let t = if i % 7 == 0 { build(Natural::from(1u64), 5, 0, true) } else { random(state, q, q, 0) };
        all(&mut h, &x, &t, &y, &z, prec);
        all(&mut h, &z, &y, &t, &x, prec);
        cases += 1;
    }
    println!("cases {}", cases);
    let names = ["floor", "ceiling", "down", "up", "nearest"];
    for w in 0..5 {
        println!("{:>8} hash {:016x}", names[w], h[w]);
    }
}

fn pick(which: usize, xs: &Vec<Vec<Float>>, i: usize) -> &Float {
    let k = match which { 0 | 5 | 6 | 7 => 0, 1 => 1, 2 => 2, 3 => 3, _ => 4 };
    &xs[k][i]
}

// Operation `which` of the table, to the nearest.
fn apply(which: usize, x: &Float, t: &Float, y: &Float, z: &Float, prec: u64) -> (Float, Ordering) {
    if prec == 0 {
        panic!("precision 0");
    }
    match which {
        5 => x.mul_sub_mul_prec_round_ref_ref_ref_ref(t, y, z, prec, RoundingMode::Nearest),
        6 => x.mul_add_mul_prec_round_ref_ref_ref_ref(t, y, z, 53, RoundingMode::Nearest),
        7 => {
            let (p, _) = y.mul_prec_round_ref_ref(z, prec, RoundingMode::Nearest);
            let (q, _) = x.mul_prec_round_ref_ref(t, prec, RoundingMode::Nearest);
            q.add_prec_round_ref_ref(&p, prec, RoundingMode::Nearest)
        }
        _ => x.mul_add_mul_prec_round_ref_ref_ref_ref(t, y, z, prec, RoundingMode::Nearest),
    }
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    hashes(&mut state);
    println!("ns: products near each other; nearly cancelling; x·t larger by half the precision; x·t negligible; y·z negligible; mul_sub_mul; to 53 bits; two muls, then add");
    let mut checksum = 0u64;
    for n in [0usize, 1, 2, 4, 8, 16, 64, 256] {
        // `n = 0`: 53 bits.
        let prec = if n == 0 { 53 } else { 64 * n as u64 };
        let e = prec as i64;
        let count = 64;
        let mut ys: Vec<Float> = Vec::with_capacity(count);
        let mut zs: Vec<Float> = Vec::with_capacity(count);
        let mut ts: Vec<Float> = Vec::with_capacity(count);
        let mut xs: Vec<Vec<Float>> = Vec::new();
        for _ in 0..5 {
            xs.push(Vec::with_capacity(count));
        }
        for _ in 0..count {
            let y = full(&mut state, prec, 0);
            let z = full(&mut state, prec, 0);
            let t = full(&mut state, prec, 0);
            xs[0].push(full(&mut state, prec, 0));
            // `−y·z / t`, rounded.
            xs[1].push(-over(&times(&y, &z, prec), &t, prec));
            xs[2].push(full(&mut state, prec, e / 2));
            xs[3].push(full(&mut state, prec, -3 * e - 70));
            xs[4].push(full(&mut state, prec, 3 * e + 70));
            ts.push(t);
            ys.push(y);
            zs.push(z);
        }
        let rounds = core::cmp::max(256, (1usize << 21) / (n * n + 16));
        let mut best = [f64::MAX; 8];
        for _ in 0..5 {
            for which in 0..8 {
                let start = Instant::now();
                for r in 0..rounds {
                    let i = r % count;
                    let (v, o) = apply(which, pick(which, &xs, i), &ts[i], &ys[i], &zs[i], prec);
                    checksum = checksum.wrapping_add(less(o));
                    drop(v);
                }
                let t = start.elapsed().as_nanos() as f64 / rounds as f64;
                if t < best[which] {
                    best[which] = t;
                }
            }
        }
        println!("turq {:>5} {:>8.1} {:>8.1} {:>8.1} {:>8.1} {:>8.1} {:>8.1} {:>8.1} {:>8.1}", n, best[0], best[1], best[2], best[3], best[4], best[5], best[6], best[7]);
    }
    println!("checksum {}", checksum);
}
