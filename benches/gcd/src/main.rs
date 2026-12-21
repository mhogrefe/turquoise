// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `Natural::gcd` on pairs of pseudo-random numbers of `n` limbs each, for several `n`: about
//! 2 ^ 22 limbs in all a length, best of three, in nanoseconds per call, with a checksum that keeps
//! the work from being optimized away. The pairs are the same, from the same xorshift seed, as
//! those of the Malachite harness kept beside the results in `docs/ALGORITHMS.md`.

use base::arithmetic::Gcd;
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

fn main() {
    let all: Vec<usize> = vec![1, 2, 4, 16, 64, 256, 1024];
    // One length, if given, for profiling.
    let lengths: Vec<usize> = match std::env::args().nth(1) {
        Some(n) => vec![n.parse().unwrap()],
        None => all,
    };
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    println!("{:>8} {:>14}", "limbs", "ns/gcd");
    for &n in lengths.iter() {
        if n == 0 {
            continue;
        }
        let count = 64;
        let mut pool: Vec<(Natural, Natural)> = Vec::with_capacity(count);
        for _ in 0..count {
            let mut xs = Vec::with_capacity(n);
            let mut ys = Vec::with_capacity(n);
            for _ in 0..n {
                xs.push(next(&mut state));
                ys.push(next(&mut state));
            }
            pool.push((Natural::from_owned_limbs_asc(xs), Natural::from_owned_limbs_asc(ys)));
        }
        let rounds = core::cmp::max(16, (1usize << 22) / (n * n));
        let mut best = f64::MAX;
        for _ in 0..3 {
            let start = Instant::now();
            for round in 0..rounds {
                let (x, y) = &pool[round % count];
                let g = x.gcd(y);
                checksum = checksum.wrapping_add(g.limb_count() as u64);
            }
            let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
            if ns < best {
                best = ns;
            }
        }
        println!("{:>8} {:>14.0}", n, best);
    }
    println!("checksum {}", checksum);
}
