// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `from_rational_prec_round` in Nearest on random rationals whose numerator and
//! denominator have `n` limbs, to precisions 53 and `64n/2 + 7`, best of three, in nanoseconds
//! per call: `BigExponentFloat`'s, `Float`'s, and `Float`'s former route, the big float fitted
//! into the range by `fit_range`.

use base::rounding::RoundingMode;
use big_exponent_float::BigExponentFloat;
use float::Float;
use natural::Natural;
use rational::Rational;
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
    xs[0] |= 1;
    Natural::from_owned_limbs_asc(xs)
}

fn main() {
    let lengths: Vec<usize> = vec![1, 2, 4, 16, 64, 256];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    println!("{:>6} {:>8} {:>12} {:>12} {:>12}", "limbs", "prec", "big", "float", "big+fit");
    for &n in lengths.iter() {
        let count = 64;
        let mut pool: Vec<Rational> = Vec::with_capacity(count);
        for _ in 0..count {
            let a = random(&mut state, n);
            let b = random(&mut state, n);
            pool.push(Rational::from_naturals(a, b));
        }
        let rounds = core::cmp::max(256, (1usize << 20) / n);
        for prec in [53u64, (64 * n / 2 + 7) as u64] {
            if prec == 0 {
                continue;
            }
            let mut best = [f64::MAX; 3];
            for _ in 0..3 {
                for which in 0..3 {
                    let start = Instant::now();
                    for round in 0..rounds {
                        let q = &pool[round % count];
                        if which == 0 {
                            let (f, o) = BigExponentFloat::from_rational_prec_round(q, prec, RoundingMode::Nearest);
                            checksum = checksum.wrapping_add(o as u64);
                            drop(f);
                        } else if which == 1 {
                            let (f, o) = Float::from_rational_prec_round(q, prec, RoundingMode::Nearest);
                            checksum = checksum.wrapping_add(o as u64);
                            drop(f);
                        } else {
                            let (f, o) = Float::fit_range(
                                BigExponentFloat::from_rational_prec_round(q, prec, RoundingMode::Nearest),
                                prec,
                                RoundingMode::Nearest,
                                true,
                            );
                            checksum = checksum.wrapping_add(o as u64);
                            drop(f);
                        }
                    }
                    let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                    if ns < best[which] {
                        best[which] = ns;
                    }
                }
            }
            println!("{:>6} {:>8} {:>12.1} {:>12.1} {:>12.1}", n, prec, best[0], best[1], best[2]);
        }
    }
    println!("checksum {}", checksum);
}
