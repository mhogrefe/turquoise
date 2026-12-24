// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `Rational::cmp` on pairs whose numerators and denominators have `n` limbs each, for
//! several `n`, against comparing the cross products `a · d` and `c · b` of the same numbers,
//! best of three, in nanoseconds per comparison. Two kinds of pair: independent random fractions,
//! and "near" pairs `a / b` against `(a + 1) / (b + 1)`, which pass every screen.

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
    Natural::from_owned_limbs_asc(xs)
}

fn main() {
    let lengths: Vec<usize> = vec![1, 2, 4, 16, 64, 256, 1024];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    println!("{:>6} {:>6} {:>12} {:>12}", "kind", "limbs", "ns/cmp", "ns/cross");
    for near in [false, true] {
        for &n in lengths.iter() {
            let count = 64;
            let mut pool: Vec<(Rational, Rational, Natural, Natural, Natural, Natural)> =
                Vec::with_capacity(count);
            for _ in 0..count {
                let a = random(&mut state, n);
                let b = random(&mut state, n);
                let (c, d) = if near {
                    (&a + &Natural::from(1u64), &b + &Natural::from(1u64))
                } else {
                    (random(&mut state, n), random(&mut state, n))
                };
                let x = Rational::from_naturals(a.clone(), b.clone());
                let y = Rational::from_naturals(c.clone(), d.clone());
                pool.push((x, y, a, b, c, d));
            }
            let rounds = core::cmp::max(64, (1usize << 24) / (n * n));
            let mut best = f64::MAX;
            let mut best_cross = f64::MAX;
            for _ in 0..3 {
                let start = Instant::now();
                for round in 0..rounds {
                    let p = &pool[round % count];
                    checksum = checksum.wrapping_add(p.0.cmp(&p.1) as u64);
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best {
                    best = ns;
                }
                let start = Instant::now();
                for round in 0..rounds {
                    let p = &pool[round % count];
                    checksum = checksum.wrapping_add((&p.2 * &p.5).cmp(&(&p.4 * &p.3)) as u64);
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best_cross {
                    best_cross = ns;
                }
            }
            println!("{:>6} {:>6} {:>12.1} {:>12.1}", if near { "near" } else { "random" }, n, best, best_cross);
        }
    }
    println!("checksum {}", checksum);
}
