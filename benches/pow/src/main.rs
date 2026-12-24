// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `Natural::pow` for bases of several lengths and exponents: best of three, in nanoseconds
//! per call, with a checksum that keeps the work from being optimized away. The bases come from the
//! same xorshift seed as those of the Malachite harness kept beside the results in
//! `docs/ALGORITHMS.md`. A base of length 0 stands for the base 3.

use base::arithmetic::Pow;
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
    // (base limbs, exponent)
    let cases: Vec<(usize, u64)> = vec![
        (0, 10), (0, 1000), (0, 100000), (1, 3), (1, 10), (1, 100), (1, 1000), (1, 10000),
        (1, 100000), (4, 100), (16, 10), (16, 1000), (256, 3), (256, 10), (1024, 7),
    ];
    let one: Option<usize> = match std::env::args().nth(1) {
        Some(i) => Some(i.parse().unwrap()),
        None => None,
    };
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    println!("{:>6} {:>8} {:>14}", "limbs", "exp", "ns/pow");
    let mut index = 0;
    for &(n, e) in cases.iter() {
        index += 1;
        let count = 8;
        let mut pool: Vec<Natural> = Vec::with_capacity(count);
        for _ in 0..count {
            if n == 0 {
                pool.push(Natural::from(3u64));
            } else {
                let mut xs = Vec::with_capacity(n);
                for _ in 0..n {
                    xs.push(next(&mut state));
                }
                pool.push(Natural::from_owned_limbs_asc(xs));
            }
        }
        match one {
            Some(i) => {
                if i != index - 1 {
                    continue;
                }
            }
            None => {}
        }
        // About 2 ^ 26 limb-operations of squaring a quarter of the result, at least 4 calls.
        let size = core::cmp::max(1, n) as u64 * e / 64 + 1;
        let rounds = core::cmp::max(4u64, (1u64 << 24) / (size * size + 1)) as usize;
        let mut best = f64::MAX;
        for _ in 0..3 {
            let start = Instant::now();
            for round in 0..rounds {
                let p = (&pool[round % count]).pow(e);
                checksum = checksum.wrapping_add(p.limb_count() as u64);
            }
            let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
            if ns < best {
                best = ns;
            }
        }
        println!("{:>6} {:>8} {:>14.0}", n, e, best);
    }
    println!("checksum {}", checksum);
}
