// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Compares `Float`s: hashes `partial_cmp` and `==` over every pair of a set of mixed random floats
//! (NaN, the infinities, the zeros, and values of many precisions and exponents, each also copied
//! at a wider precision), then times `partial_cmp` on floats of `n` limbs.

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

fn from_float_round(x: Float, prec: u64) -> Float {
    if prec == 0 {
        panic!("precision 0");
    }
    Float::from_float_prec_round(x, prec, RoundingMode::Nearest).0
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

const MODES: u64 = 0;

fn mixed(state: &mut u64) -> Vec<Float> {
    let mut xs = Vec::new();
    xs.push(Float::nan());
    xs.push(Float::infinity());
    xs.push(Float::negative_infinity());
    xs.push(Float::zero());
    xs.push(Float::negative_zero());
    for _ in 0..400 {
        let bits = 1 + next(state) % 300;
        let limbs = random_bits(state, bits);
        let prec = 1 + next(state) % 320;
        let negative = next(state) % 2 == 1;
        let x = build(&limbs, prec, negative);
        // Copies at other precisions, which compare equal.
        let wider = prec + next(state) % 200;
        let y = from_float_round(build(&limbs, prec, negative), wider);
        xs.push(x);
        xs.push(y);
    }
    xs
}

// The float nearest the limbs' value at `prec` bits, negated if asked.
fn build(limbs: &Vec<u64>, prec: u64, negative: bool) -> Float {
    let (x, _) = from_natural_round(from_limbs(limbs.clone()), prec);
    if negative { -x } else { x }
}

fn code(o: Option<Ordering>) -> u64 {
    match o {
        None => 0,
        Some(Ordering::Less) => 1,
        Some(Ordering::Equal) => 2,
        Some(Ordering::Greater) => 3,
    }
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    // Every pair of mixed floats: a hash of the comparisons, and of `==`.
    let xs = mixed(&mut state);
    let mut hash: u64 = 0;
    let mut counts = [0u64; 4];
    for i in 0..xs.len() {
        for j in 0..xs.len() {
            let c = code(xs[i].partial_cmp(&xs[j]));
            counts[c as usize] += 1;
            let e = if xs[i] == xs[j] { 1 } else { 0 };
            hash = hash.wrapping_mul(0x100000001b3).wrapping_add(c * 2 + e);
        }
    }
    println!("pairs {} none {} less {} equal {} greater {} hash {:016x}", xs.len() * xs.len(), counts[0], counts[1], counts[2], counts[3], hash);
    // Timings, ns per comparison, best of three. `equal`: a float and its copy; `random`: two
    // random floats of one exponent and precision; `wider`: a float and its copy at a precision
    // one limb wider; `exponent`: two exponents.
    let lengths: Vec<usize> = vec![1, 2, 4, 16, 64, 256];
    let mut checksum: u64 = 0;
    println!("{:>6} {:>10} {:>10} {:>10} {:>10}", "limbs", "equal", "random", "wider", "exponent");
    for &n in lengths.iter() {
        let count = 64;
        let prec = 64 * n as u64;
        let mut a: Vec<Float> = Vec::with_capacity(count);
        let mut b: Vec<Float> = Vec::with_capacity(count);
        let mut w: Vec<Float> = Vec::with_capacity(count);
        let mut h: Vec<Float> = Vec::with_capacity(count);
        for _ in 0..count {
            let limbs = random_limbs(&mut state, n);
            let x = build(&limbs, prec, false);
            w.push(from_float_round(build(&limbs, prec, false), prec + 64));
            let mut half = limbs.clone();
            half[n - 1] >>= 1;
            let (y, _) = from_natural_round(from_limbs(half), prec);
            h.push(y);
            b.push(build(&limbs, prec, false));
            a.push(x);
        }
        let rounds = core::cmp::max(4096, (1usize << 24) / n);
        let mut best = [f64::MAX; 4];
        for _ in 0..3 {
            for which in 0..4 {
                let start = Instant::now();
                for round in 0..rounds {
                    let i = round % count;
                    let o = match which {
                        0 => a[i].partial_cmp(&b[i]),
                        1 => a[i].partial_cmp(&b[(i + 1) % count]),
                        2 => a[i].partial_cmp(&w[i]),
                        _ => a[i].partial_cmp(&h[i]),
                    };
                    checksum = checksum.wrapping_add(code(o));
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best[which] {
                    best[which] = ns;
                }
            }
        }
        println!("{:>6} {:>10.2} {:>10.2} {:>10.2} {:>10.2}", n, best[0], best[1], best[2], best[3]);
    }
    println!("checksum {} {}", checksum, MODES);
}
