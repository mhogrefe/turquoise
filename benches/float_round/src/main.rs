// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `BigExponentFloat::from_natural_prec_round` and `Float::from_natural_prec_round` in
//! Nearest on random numbers of `n` limbs, to precisions `64n/2 + 7` and 53, best of three, in
//! nanoseconds per call, less the clone of the input that each call consumes (timed alone and
//! subtracted). The last two columns time `from_float_prec_round` from a float of the input's
//! full precision `64n` to the same precisions, for `BigExponentFloat` and `Float`: each round
//! makes that float from a clone of the input, and the time of making it alone is subtracted.

use base::rounding::RoundingMode;
use big_exponent_float::BigExponentFloat;
use float::Float;
use natural::Natural;
use std::time::Instant;

fn next(state: &mut u64) -> u64 {
    // xorshift64
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

fn random(state: &mut u64, n: usize) -> Natural {
    let mut xs = Vec::with_capacity(n);
    for _ in 0..n {
        xs.push(next(state));
    }
    xs[n - 1] |= 1u64 << 63;
    Natural::from_owned_limbs_asc(xs)
}

fn main() {
    let lengths: Vec<usize> = vec![1, 2, 4, 16, 64, 256, 1024];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    println!("{:>6} {:>8} {:>12} {:>12} {:>12} {:>12}", "limbs", "prec", "big", "float", "big<-big", "float<-float");
    for &n in lengths.iter() {
        let count = 64;
        let mut pool: Vec<Natural> = Vec::with_capacity(count);
        for _ in 0..count {
            pool.push(random(&mut state, n));
        }
        let rounds = core::cmp::max(256, (1usize << 22) / n);
        for prec in [(64 * n / 2 + 7) as u64, 53u64] {
            if prec == 0 || prec >= 64 * n as u64 {
                continue;
            }
            let mut best = f64::MAX;
            let mut best_float = f64::MAX;
            let mut best_make = [f64::MAX; 2];
            let mut best_both = [f64::MAX; 2];
            let full = 64 * n as u64;
            let mut best_clone = f64::MAX;
            for _ in 0..3 {
                let start = Instant::now();
                for round in 0..rounds {
                    let x = pool[round % count].clone();
                    checksum = checksum.wrapping_add(x.limb_count());
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best_clone {
                    best_clone = ns;
                }
                let start = Instant::now();
                for round in 0..rounds {
                    let (f, o) = BigExponentFloat::from_natural_prec_round(pool[round % count].clone(), prec, RoundingMode::Nearest);
                    checksum = checksum.wrapping_add(o as u64);
                    drop(f);
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best {
                    best = ns;
                }
                let start = Instant::now();
                for round in 0..rounds {
                    let (f, o) = Float::from_natural_prec_round(pool[round % count].clone(), prec, RoundingMode::Nearest);
                    checksum = checksum.wrapping_add(o as u64);
                    drop(f);
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best_float {
                    best_float = ns;
                }
                for which in 0..2 {
                    for both in [false, true] {
                        let start = Instant::now();
                        for round in 0..rounds {
                            let x = pool[round % count].clone();
                            if which == 0 {
                                let (f, _) = BigExponentFloat::from_natural_prec_round(x, full, RoundingMode::Nearest);
                                if both {
                                    let (g, o) = BigExponentFloat::from_float_prec_round(f, prec, RoundingMode::Nearest);
                                    checksum = checksum.wrapping_add(o as u64);
                                    drop(g);
                                } else {
                                    drop(f);
                                }
                            } else {
                                let (f, _) = Float::from_natural_prec_round(x, full, RoundingMode::Nearest);
                                if both {
                                    let (g, o) = Float::from_float_prec_round(f, prec, RoundingMode::Nearest);
                                    checksum = checksum.wrapping_add(o as u64);
                                    drop(g);
                                } else {
                                    drop(f);
                                }
                            }
                        }
                        let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                        if both {
                            if ns < best_both[which] {
                                best_both[which] = ns;
                            }
                        } else if ns < best_make[which] {
                            best_make[which] = ns;
                        }
                    }
                }
            }
            println!(
                "{:>6} {:>8} {:>12.1} {:>12.1} {:>12.1} {:>12.1}",
                n,
                prec,
                best - best_clone,
                best_float - best_clone,
                best_both[0] - best_make[0],
                best_both[1] - best_make[1]
            );
        }
    }
    println!("checksum {}", checksum);
}
