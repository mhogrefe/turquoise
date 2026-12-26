// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Multiplies `Float`s: hashes `mul_prec_round_ref_ref` and `mul_round_ref_ref` over
//! every pair of a set of mixed random floats (NaN, the infinities, the zeros, and values of many
//! precisions, near and far exponents, each with a close neighbour of the opposite sign), in
//! five rounding modes at random precisions, and over pairs of wide floats (for the short product),
//! then the squares of both sets, and times products and squares of floats of `n` limbs.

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
    for i in 0..150 {
        let bits = 1 + next(state) % 300;
        let limbs = random_bits(state, bits);
        let prec = 1 + next(state) % 260;
        let negative = next(state) % 2 == 1;
        let shift = if i % 10 == 0 {
            (next(state) % 20000) as i64 - 10000
        } else {
            (next(state) % 400) as i64 - 200 - bits as i64
        };
        xs.push(build(&limbs, prec, shift, negative));
        // A close neighbour: the same value at another precision, or rounded, for cancellation.
        let other = 1 + next(state) % 260;
        xs.push(build(&limbs, other, shift, !negative));
    }
    xs
}

// Wide values, of 300 to 2600 bits, for products to a precision well below the operands'.
fn wide(state: &mut u64) -> Vec<Float> {
    let mut xs = Vec::new();
    for _ in 0..40 {
        let bits = 300 + next(state) % 2300;
        let limbs = random_bits(state, bits);
        let prec = 1 + next(state) % 2600;
        let negative = next(state) % 2 == 1;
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

// The product to the nearest float of precision `prec`.
fn mul_nearest(x: &Float, y: &Float, prec: u64) -> (Float, Ordering) {
    if prec == 0 {
        panic!("precision 0");
    }
    x.mul_prec_round_ref_ref(y, prec, RoundingMode::Nearest)
}

fn square_nearest(x: &Float, prec: u64) -> (Float, Ordering) {
    if prec == 0 {
        panic!("precision 0");
    }
    x.square_prec_round_ref(prec, RoundingMode::Nearest)
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    // Every pair of mixed floats, in five modes, at a random precision, and once to the larger
    // precision: a hash of the products and their orderings.
    let xs = mixed(&mut state);
    let mut hash: u64 = 0;
    let mut ops: u64 = 0;
    for i in 0..xs.len() {
        for j in 0..xs.len() {
            for m in 0..5 {
                let prec = 1 + next(&mut state) % 300;
                let (s, o) = xs[i].mul_prec_round_ref_ref(&xs[j], prec, mode(m));
                hash = float_code(hash, &s);
                hash = mix(hash, order_code(o));
                ops += 1;
            }
            let (s, o) = xs[i].mul_round_ref_ref(&xs[j], RoundingMode::Nearest);
            hash = float_code(hash, &s);
            hash = mix(hash, order_code(o));
            ops += 1;
        }
    }
    println!("ops {} hash {:016x}", ops, hash);
    // Every pair of wide floats, in five modes, at a random precision of up to 1400 bits.
    let ws = wide(&mut state);
    let mut wide_hash: u64 = 0;
    let mut wide_ops: u64 = 0;
    for i in 0..ws.len() {
        for j in 0..ws.len() {
            for m in 0..5 {
                let prec = 1 + next(&mut state) % 1400;
                let (s, o) = ws[i].mul_prec_round_ref_ref(&ws[j], prec, mode(m));
                wide_hash = float_code(wide_hash, &s);
                wide_hash = mix(wide_hash, order_code(o));
                wide_ops += 1;
            }
        }
    }
    println!("wide ops {} hash {:016x}", wide_ops, wide_hash);
    // Squares: every mixed float in five modes at 40 random precisions and once to its own
    // precision, and every wide float in five modes at 40 random precisions of up to 1400 bits.
    let mut square_hash: u64 = 0;
    let mut square_ops: u64 = 0;
    for i in 0..xs.len() {
        for m in 0..5 {
            for _ in 0..40 {
                let prec = 1 + next(&mut state) % 300;
                let (s, o) = xs[i].square_prec_round_ref(prec, mode(m));
                square_hash = float_code(square_hash, &s);
                square_hash = mix(square_hash, order_code(o));
                square_ops += 1;
            }
        }
        let (s, o) = xs[i].square_round_ref(RoundingMode::Nearest);
        square_hash = float_code(square_hash, &s);
        square_hash = mix(square_hash, order_code(o));
        square_ops += 1;
    }
    for i in 0..ws.len() {
        for m in 0..5 {
            for _ in 0..40 {
                let prec = 1 + next(&mut state) % 1400;
                let (s, o) = ws[i].square_prec_round_ref(prec, mode(m));
                square_hash = float_code(square_hash, &s);
                square_hash = mix(square_hash, order_code(o));
                square_ops += 1;
            }
        }
    }
    println!("square ops {} hash {:016x}", square_ops, square_hash);
    // Timings, ns per product in Nearest, best of three, of floats of `n` limbs. `mul`: to the
    // operands' precision; `half`: to half of it; `word`: by a float of one limb; `square` and
    // `sqhalf`: the square to the operand's precision and to half of it.
    let lengths: Vec<usize> = vec![1, 2, 4, 8, 16, 32, 64, 256];
    let mut checksum: u64 = 0;
    println!("{:>6} {:>10} {:>10} {:>10} {:>10} {:>10}", "limbs", "mul", "half", "word", "square", "sqhalf");
    for &n in lengths.iter() {
        let count = 64;
        let prec = 64 * n as u64;
        let mut a: Vec<Float> = Vec::with_capacity(count);
        let mut b: Vec<Float> = Vec::with_capacity(count);
        let mut w: Vec<Float> = Vec::with_capacity(count);
        for _ in 0..count {
            let x = random_limbs(&mut state, n);
            let y = random_limbs(&mut state, n);
            let z = random_limbs(&mut state, 1);
            a.push(build(&x, prec, 0, false));
            b.push(build(&y, prec, 0, false));
            w.push(build(&z, 64, 0, false));
        }
        let rounds = core::cmp::max(2048, (1usize << 24) / (n * n + 16));
        let mut best = [f64::MAX; 5];
        for _ in 0..3 {
            for which in 0..5 {
                let start = Instant::now();
                for round in 0..rounds {
                    let i = round % count;
                    let (r, _) = match which {
                        0 => mul_nearest(&a[i], &b[i], prec),
                        1 => mul_nearest(&a[i], &b[i], prec / 2),
                        2 => mul_nearest(&a[i], &w[i], prec),
                        3 => square_nearest(&a[i], prec),
                        _ => square_nearest(&a[i], prec / 2),
                    };
                    checksum = float_code(checksum, &r);
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best[which] {
                    best[which] = ns;
                }
            }
        }
        println!("{:>6} {:>10.2} {:>10.2} {:>10.2} {:>10.2} {:>10.2}", n, best[0], best[1], best[2], best[3], best[4]);
    }
    println!("checksum {:016x}", checksum);
}
