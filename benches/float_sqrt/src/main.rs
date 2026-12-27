// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Square roots of `Float`s: hashes `sqrt_prec_round_ref` and `sqrt_round_ref` over
//! mixed random floats (NaN, the infinities, the zeros, and values of many precisions and
//! exponents), in five rounding modes at random precisions, over wide floats, and over squares
//! in `Exact`, then times square roots of floats of `n` limbs.

use base::rounding::RoundingMode;
use core::cmp::Ordering;
use float::Float;
use natural::Natural;
use std::time::Instant;

fn from_limbs(xs: Vec<u64>) -> Natural {
    Natural::from_owned_limbs_asc(xs)
}

fn from_natural_round(n: Natural, prec: u64) -> (Float, Ordering) {
    if prec == 0 {
        panic!("precision 0");
    }
    Float::from_natural_prec_round(n, prec, RoundingMode::Nearest)
}

fn nan() -> Float {
    Float::nan()
}

fn infinity() -> Float {
    Float::infinity()
}

fn negative_infinity() -> Float {
    Float::negative_infinity()
}

fn zero() -> Float {
    Float::zero()
}

fn negative_zero() -> Float {
    Float::negative_zero()
}

fn float_code(h: u64, x: &Float) -> u64 {
    match x {
        Float::NaN => mix(h, 1),
        Float::Infinity(s) => mix(h, if *s { 2 } else { 3 }),
        Float::Zero(s) => mix(h, if *s { 4 } else { 5 }),
        Float::Finite { sign, exponent, precision, significand, .. } => {
            let mut h = mix(h, if *sign { 6 } else { 7 });
            h = mix(h, *exponent as u64);
            h = mix(h, *precision);
            let limbs = significand.to_limbs_asc();
            for &l in limbs.iter() {
                h = mix(h, l);
            }
            h
        }
    }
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

// `n` random limbs with the top bit set.
fn random_limbs(state: &mut u64, n: usize) -> Vec<u64> {
    let mut xs = Vec::with_capacity(n);
    for _ in 0..n {
        xs.push(next(state));
    }
    xs[n - 1] |= 1u64 << 63;
    xs
}

// A random natural of exactly `bits` bits, often with long runs of zeros at the bottom.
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

// The float nearest the limbs' value at `prec` bits, times `2^shift`, negated if asked.
fn build(limbs: &Vec<u64>, prec: u64, shift: i64, negative: bool) -> Float {
    let (x, _) = from_natural_round(from_limbs(limbs.clone()), prec);
    let x = x << shift;
    if negative { -x } else { x }
}

// Specials, then values of many precisions; exponents near one another, and some far apart.
fn mixed(state: &mut u64) -> Vec<Float> {
    let mut xs = Vec::new();
    xs.push(nan());
    xs.push(infinity());
    xs.push(negative_infinity());
    xs.push(zero());
    xs.push(negative_zero());
    for i in 0..20000 {
        let bits = 1 + next(state) % 300;
        let limbs = random_bits(state, bits);
        let prec = 1 + next(state) % 260;
        let negative = next(state) % 8 == 1;
        let shift = if i % 10 == 0 {
            (next(state) % 20000) as i64 - 10000
        } else {
            (next(state) % 400) as i64 - 200 - bits as i64
        };
        xs.push(build(&limbs, prec, shift, negative));
        // A close neighbour: the same value at another precision, or rounded, for cancellation.
        let other = 1 + next(state) % 260;
        xs.push(build(&limbs, other, shift, negative));
    }
    xs
}

// Wide values, of 300 to 2600 bits, for square roots to a precision well below the operand's.
fn wide(state: &mut u64) -> Vec<Float> {
    let mut xs = Vec::new();
    for _ in 0..2000 {
        let bits = 300 + next(state) % 2300;
        let limbs = random_bits(state, bits);
        let prec = 1 + next(state) % 2600;
        let negative = next(state) % 8 == 1;
        let shift = (next(state) % 400) as i64 - 200 - bits as i64;
        xs.push(build(&limbs, prec, shift, negative));
    }
    xs
}

fn mode(i: u64) -> RoundingMode {
    match i {
        0 => RoundingMode::Floor,
        1 => RoundingMode::Ceiling,
        2 => RoundingMode::Down,
        3 => RoundingMode::Up,
        _ => RoundingMode::Nearest,
    }
}

fn order_code(o: Ordering) -> u64 {
    match o {
        Ordering::Less => 1,
        Ordering::Equal => 2,
        Ordering::Greater => 3,
    }
}

fn mix(h: u64, x: u64) -> u64 {
    h.wrapping_mul(0x100000001b3).wrapping_add(x)
}

// The square root to the nearest float of precision `prec`.
fn nearest(x: &Float, prec: u64) -> (Float, Ordering) {
    if prec == 0 {
        panic!("precision 0");
    }
    x.sqrt_prec_round_ref(prec, RoundingMode::Nearest)
}

// The exponent, which the timings read.
fn touch(x: &Float) -> u64 {
    match x {
        Float::Finite { exponent, .. } => *exponent as u64,
        _ => 0,
    }
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    // Mixed floats, in five modes, each at a random precision, and once to their own.
    let xs = mixed(&mut state);
    let mut hash: u64 = 0;
    let mut ops: u64 = 0;
    for i in 0..xs.len() {
        for m in 0..5 {
            let prec = 1 + next(&mut state) % 300;
            let (s, o) = xs[i].sqrt_prec_round_ref(prec, mode(m));
            hash = float_code(hash, &s);
            hash = mix(hash, order_code(o));
            ops += 1;
        }
        let (s, o) = xs[i].sqrt_round_ref(RoundingMode::Nearest);
        hash = float_code(hash, &s);
        hash = mix(hash, order_code(o));
        ops += 1;
    }
    println!("ops {} hash {:016x}", ops, hash);
    // Wide floats, in five modes, at a random precision of up to 1400 bits.
    let ws = wide(&mut state);
    let mut wide_hash: u64 = 0;
    let mut wide_ops: u64 = 0;
    for i in 0..ws.len() {
        for m in 0..5 {
            let prec = 1 + next(&mut state) % 1400;
            let (s, o) = ws[i].sqrt_prec_round_ref(prec, mode(m));
            wide_hash = float_code(wide_hash, &s);
            wide_hash = mix(wide_hash, order_code(o));
            wide_ops += 1;
        }
    }
    println!("wide ops {} hash {:016x}", wide_ops, wide_hash);
    // Squares, whose roots are exact in every mode.
    let mut square_hash: u64 = 0;
    for i in 0..600 {
        let k = next(&mut state) >> (i % 64);
        let square = (k as u128) * (k as u128);
        let mut limbs: Vec<u64> = vec![square as u64];
        if (square >> 64) != 0 {
            limbs.push((square >> 64) as u64);
        }
        let x = build(&limbs, 128 + next(&mut state) % 700, 2 * (i as i64 - 300), false);
        let (s, o) = x.sqrt_prec_round_ref(64 + next(&mut state) % 700, RoundingMode::Exact);
        square_hash = float_code(square_hash, &s);
        square_hash = mix(square_hash, order_code(o));
    }
    println!("squares hash {:016x}", square_hash);
    // The ends of the exponent range, whose square roots are well inside it.
    let mut edge_hash: u64 = 0;
    for i in 0..400 {
        let shift = if i % 2 == 0 { 1073741823 - i / 40 } else { i / 40 - 1073741824 };
        let limbs: Vec<u64> = vec![if i % 3 == 0 { 1 } else { 1 + next(&mut state) % 4 }];
        let x = build(&limbs, 1 + next(&mut state) % 100, shift as i64, i % 8 == 7);
        for m in 0..5 {
            let (s, o) = x.sqrt_prec_round_ref(1 + next(&mut state) % 100, mode(m));
            edge_hash = float_code(edge_hash, &s);
            edge_hash = mix(edge_hash, order_code(o));
        }
    }
    println!("edge hash {:016x}", edge_hash);
    // Timings, ns per square root in Nearest, best of three, of floats of `n` limbs, reading the
    // exponent of each. `sqrt`: to the operand's precision; `half`: to half of it; `double`: to
    // twice it.
    let lengths: Vec<usize> = vec![1, 2, 4, 8, 16, 32, 64, 256, 1024, 4096];
    let mut checksum: u64 = 0;
    println!("{:>6} {:>12} {:>12} {:>12}", "limbs", "sqrt", "half", "double");
    for &n in lengths.iter() {
        let count = 64;
        let prec = 64 * n as u64;
        let mut a: Vec<Float> = Vec::with_capacity(count);
        for i in 0..count {
            let x = random_limbs(&mut state, n);
            a.push(build(&x, prec, (i % 2) as i64, false));
        }
        let rounds = core::cmp::max(16, (1usize << 23) / (n * n / 2 + 16));
        let mut best = [f64::MAX; 3];
        for _ in 0..3 {
            for which in 0..3 {
                let start = Instant::now();
                for round in 0..rounds {
                    let i = round % count;
                    let (r, _) = match which {
                        0 => nearest(&a[i], prec),
                        1 => nearest(&a[i], prec / 2),
                        _ => nearest(&a[i], 2 * prec),
                    };
                    checksum = checksum.wrapping_add(touch(&r));
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best[which] {
                    best[which] = ns;
                }
            }
        }
        println!("{:>6} {:>12.1} {:>12.1} {:>12.1}", n, best[0], best[1], best[2]);
    }
    println!("checksum {:016x}", checksum);
}
