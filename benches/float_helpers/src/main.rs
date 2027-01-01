// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! The small helpers of `Float`: hashes the results of `ulp`, `increment`, `decrement`, `max`, `min`, powers of 2
//! and the rest over small numbers, random ones and the ends of the range, then times some of them on floats of `n`
//! limbs.

use base::arithmetic::{IsPowerOf2, PowerOf2};
use base::rounding::RoundingMode;
use core::cmp::Ordering;
use float::Float;
use natural::Natural;
use std::time::Instant;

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

fn power(e: i64) -> Float { <Float as PowerOf2<_, i64>>::power_of_2(e) }
fn unsigned_power(e: u64) -> Float { <Float as PowerOf2<_, u64>>::power_of_2(e) }

// `±(2^bits - 1)`, moved to the exponent `e`, in the range.
fn at(bits: u64, e: i64, negative: bool) -> Float {
    let n = (Natural::from(1u64) << bits) - Natural::from(1u64);
    let x = build(n, if bits == 0 { 1 } else { bits }, 0, negative);
    if e >= 0 { x << (e as u64) } else { x >> (e.unsigned_abs()) }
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

fn flag(b: bool) -> u64 { if b { 1 } else { 0 } }

fn add_float(hash: &mut u64, x: &Float) {
    for b in show(x).bytes() {
        mix(hash, b as u64);
    }
}

fn add_natural(hash: &mut u64, x: Option<Natural>) {
    match x {
        Some(n) => {
            for limb in n.to_limbs_asc() {
                mix(hash, limb);
            }
        }
        None => mix(hash, 7),
    }
}

// Everything that takes one float.
fn one(h: &mut [u64; 8], x: &Float) {
    match x.ulp() {
        Some(u) => add_float(&mut h[0], &u),
        None => mix(&mut h[0], 7),
    }
    if x.is_normal() {
        let mut y = x.clone();
        y.increment();
        add_float(&mut h[1], &y);
        let mut z = x.clone();
        z.decrement();
        add_float(&mut h[2], &z);
    }
    mix(&mut h[3], flag(x.is_power_of_2()));
    mix(&mut h[3], flag(x.is_normal()));
    match x.get_min_prec() {
        Some(p) => mix(&mut h[3], p + 100),
        None => mix(&mut h[3], 7),
    }
    add_natural(&mut h[4], x.to_significand());
    match x.significand_ref() {
        Some(n) => mix(&mut h[4], flag(*n == Natural::from(1u64) << 63u64)),
        None => mix(&mut h[4], 8),
    }
    add_natural(&mut h[4], x.clone().into_significand());
}

// The forms of the larger and the smaller, by turns.
fn two(h: &mut [u64; 8], x: &Float, y: &Float, prec: u64, w: usize) {
    if prec == 0 {
        panic!("precision 0");
    }
    let r = match w {
        0 => x.max_prec_round_ref_ref(y, prec, RoundingMode::Floor),
        1 => x.clone().max_prec_round_val_ref(y, prec, RoundingMode::Ceiling),
        2 => x.max_prec_round_ref_val(y.clone(), prec, RoundingMode::Down),
        3 => x.clone().max_prec_round(y.clone(), prec, RoundingMode::Up),
        _ => x.max_prec_ref_ref(y, prec),
    };
    add(&mut h[5], &r);
    let s = match w {
        0 => x.min_prec_round_ref_ref(y, prec, RoundingMode::Floor),
        1 => x.clone().min_prec_round_val_ref(y, prec, RoundingMode::Ceiling),
        2 => x.min_prec_round_ref_val(y.clone(), prec, RoundingMode::Down),
        3 => x.clone().min_prec_round(y.clone(), prec, RoundingMode::Up),
        _ => x.min_prec_ref_ref(y, prec),
    };
    add(&mut h[6], &s);
    let (a, b) = match w {
        0 => (x.max_ref_ref(y), x.clone().min(y.clone())),
        1 => (x.clone().max_val_ref(y), x.min_ref_val(y.clone())),
        2 => (x.max_ref_val(y.clone()), x.clone().min_val_ref(y)),
        3 => (x.clone().max(y.clone()), x.min_ref_ref(y)),
        _ => (x.max_round_ref_ref(y, RoundingMode::Floor), x.clone().min_round(y.clone(), RoundingMode::Ceiling)),
    };
    add(&mut h[5], &a);
    add(&mut h[6], &b);
}

fn powers(h: &mut [u64; 8], e: i64, prec: u64) {
    if prec == 0 {
        panic!("precision 0");
    }
    add(&mut h[7], &Float::power_of_2_prec_round(e, prec, RoundingMode::Floor));
    add(&mut h[7], &Float::power_of_2_prec_round(e, prec, RoundingMode::Ceiling));
    add(&mut h[7], &Float::power_of_2_prec_round(e, prec, RoundingMode::Down));
    add(&mut h[7], &Float::power_of_2_prec_round(e, prec, RoundingMode::Up));
    add(&mut h[7], &Float::power_of_2_prec(e, prec));
    add_float(&mut h[7], &power(e));
    if e >= 0 {
        add_float(&mut h[7], &unsigned_power(e as u64));
    }
}

fn hashes(state: &mut u64) {
    let mut h: [u64; 8] = [0; 8];
    let mut cases = 0u64;
    let mut xs: Vec<Float> = Vec::new();
    xs.push(nan());
    xs.push(infinity());
    xs.push(negative_infinity());
    xs.push(zero());
    xs.push(negative_zero());
    for n in 1u64..70 {
        for prec in [1u64, 3, 6, 7, 64, 65] {
            let x = build(Natural::from(n), prec, 3, n % 2 == 0);
            one(&mut h, &x);
            one(&mut h, &-x.clone());
            cases += 2;
            if n % 9 == 0 || n == 4 || n == 5 {
                xs.push(x);
            }
        }
    }
    for i in 0..3000 {
        let bits = 1 + next(state) % 260;
        let x = build(Natural::from_owned_limbs_asc(random_bits(state, bits)), 1 + next(state) % 260, next(state) % 300, i % 2 == 0);
        one(&mut h, &x);
        cases += 1;
        if i % 100 == 0 {
            xs.push(x);
        }
    }
    let top = (1i64 << 30) - 1;
    for prec in [1u64, 2, 5, 63, 64, 65, 127, 128, 129, 200] {
        if prec == 0 {
            panic!("precision 0");
        }
        let mut ends: Vec<Float> = Vec::new();
        ends.push(Float::max_finite_value_with_prec(prec));
        ends.push(Float::min_positive_value_prec(prec));
        ends.push(Float::one_prec(prec));
        ends.push(Float::two_prec(prec));
        ends.push(Float::one_half_prec(prec));
        ends.push(Float::negative_one_prec(prec));
        for d in 0..4i64 {
            ends.push(at(prec, top - prec as i64 - d, d % 2 == 0));
            ends.push(at(prec, -top - prec as i64 + d, d % 2 == 0));
            ends.push(at(prec, -top + d - 1, d % 2 == 1));
            ends.push(at(prec, d - prec as i64, d % 2 == 1));
        }
        for x in &ends {
            one(&mut h, x);
            one(&mut h, &-x.clone());
            if x.is_normal() {
                // To the neighbour and back.
                let mut y = x.clone();
                y.increment();
                one(&mut h, &y);
                let mut z = x.clone();
                z.decrement();
                one(&mut h, &z);
            }
            cases += 2;
        }
        if prec == 5 || prec == 65 {
            for x in &ends {
                xs.push(x.clone());
            }
        }
        for d in 0..5i64 {
            powers(&mut h, top - 2 + d, prec);
            powers(&mut h, -top - 4 + d, prec);
            powers(&mut h, d - 2, prec);
            cases += 3;
        }
        powers(&mut h, i64::MAX - 1, prec);
        powers(&mut h, i64::MIN + 1, prec);
        cases += 2;
    }
    let mut w = 0;
    for x in &xs {
        for y in &xs {
            two(&mut h, x, y, 1 + next(state) % 70, w);
            w = (w + 1) % 5;
            cases += 1;
        }
    }
    println!("cases {}", cases);
    let names = ["ulp", "increment", "decrement", "bits", "significand", "max", "min", "power_of_2"];
    for w in 0..8 {
        println!("{:>12} hash {:016x}", names[w], h[w]);
    }
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    hashes(&mut state);
    println!("ns: increment; decrement; up over a power of 2 and back; ulp; max by reference; power_of_2_prec; is_power_of_2; get_min_prec");
    let mut checksum = 0u64;
    for n in [1usize, 2, 4, 16, 64, 1024] {
        let prec = 64 * n as u64 - 3;
        if prec == 0 {
            panic!("precision 0");
        }
        let count = 64;
        let mut xs: Vec<Float> = Vec::with_capacity(count);
        let mut ones: Vec<Float> = Vec::with_capacity(count);
        let mut twos: Vec<Float> = Vec::with_capacity(count);
        for i in 0..count {
            xs.push(build(Natural::from_owned_limbs_asc(random_bits(&mut state, prec)), prec, prec, i % 2 == 0));
            ones.push(at(prec, i as i64, false));
            twos.push(Float::power_of_2_prec(i as i64, prec).0);
        }
        let rounds = core::cmp::max(1024, (1usize << 22) / (n + 16));
        let mut best = [f64::MAX; 8];
        for _ in 0..5 {
            for which in 0..8 {
                let start = Instant::now();
                for r in 0..rounds {
                    let i = r % count;
                    match which {
                        0 => if xs[i].is_normal() { xs[i].increment() },
                        1 => if xs[i].is_normal() { xs[i].decrement() },
                        2 => {
                            if ones[i].is_normal() { ones[i].increment(); }
                            if ones[i].is_normal() { ones[i].decrement(); }
                        }
                        3 => {
                            if let Some(u) = xs[i].ulp() {
                                checksum = checksum.wrapping_add(flag(u.is_normal()));
                            }
                        }
                        4 => {
                            let (v, o) = xs[i].max_ref_ref(&xs[(i + 1) % count]);
                            checksum = checksum.wrapping_add(flag(o == Ordering::Less));
                            drop(v);
                        }
                        5 => {
                            let (v, o) = Float::power_of_2_prec(i as i64, prec);
                            checksum = checksum.wrapping_add(flag(o == Ordering::Less));
                            drop(v);
                        }
                        6 => checksum = checksum.wrapping_add(flag(twos[i].is_power_of_2())),
                        _ => {
                            if let Some(p) = twos[i].get_min_prec() {
                                checksum = checksum.wrapping_add(p);
                            }
                        }
                    }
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
