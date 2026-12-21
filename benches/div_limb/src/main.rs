// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `limbs_div::div_mod_limb`. For each dividend length and divisor it divides about 2 ^ 26
//! limbs in all, cycling through 2 ^ 18 limbs of distinct pseudo-random dividends, so that the
//! branch predictor cannot learn the data; it prints nanoseconds per limb (best of three) with a
//! checksum that keeps the work from being optimized away. A second table compares the hardware
//! and reciprocal versions on short dividends, to set `DIV_MOD_LIMB_THRESHOLD`. A third times the
//! two ways to compute a reciprocal, each call's divisor depending on the last result, so that
//! it measures latency.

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
    let lengths: [usize; 7] = [1, 2, 4, 16, 128, 1024, 65536];
    let divisors: [u64; 4] = [3, 10_000_000_000_000_000_000, 0x8000_0000_0000_0001, 0x1234_5678_9abc_def1];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    println!("{:>8} {:>22} {:>10}", "limbs", "divisor", "ns/limb");
    for &n in lengths.iter() {
        let count = (1usize << 18) / n;
        let mut pool: Vec<Vec<u64>> = Vec::with_capacity(count);
        for _ in 0..count {
            let mut xs = Vec::with_capacity(n);
            for _ in 0..n {
                xs.push(next(&mut state));
            }
            pool.push(xs);
        }
        let rounds = (1usize << 26) / n;
        for &d in divisors.iter() {
            let mut best = f64::MAX;
            for _ in 0..3 {
                let start = Instant::now();
                if d == 0 {
                    panic!("zero divisor");
                } else {
                    for round in 0..rounds {
                        let xs = &pool[round % count];
                        let (q, r) = limbs_div::div_mod_limb(xs, d);
                        checksum = checksum.wrapping_add(r).wrapping_add(q[0]);
                    }
                }
                let ns = start.elapsed().as_nanos() as f64 / (rounds * n) as f64;
                if ns < best {
                    best = ns;
                }
            }
            println!("{:>8} {:>22} {:>10.2}", n, d, best);
        }
    }
    println!();
    println!("{:>8} {:>10} {:>10}", "limbs", "hardware", "reciprocal");
    let d: u64 = 0x1234_5678_9abc_def1;
    for n in 1..17usize {
        let count = (1usize << 18) / n;
        let mut pool: Vec<Vec<u64>> = Vec::with_capacity(count);
        for _ in 0..count {
            let mut xs = Vec::with_capacity(n);
            for _ in 0..n {
                xs.push(next(&mut state));
            }
            pool.push(xs);
        }
        let rounds = (1usize << 24) / n;
        let mut times: [f64; 2] = [0.0, 0.0];
        for which in 0..2usize {
            let mut best = f64::MAX;
            for _ in 0..3 {
                let start = Instant::now();
                for round in 0..rounds {
                    let xs = &pool[round % count];
                    let (q, r) = if which == 0 {
                        limbs_div::div_mod_limb_hardware(xs, d)
                    } else {
                        limbs_div::div_mod_limb_reciprocal(xs, d)
                    };
                    checksum = checksum.wrapping_add(r).wrapping_add(q[0]);
                }
                let ns = start.elapsed().as_nanos() as f64 / (rounds * n) as f64;
                if ns < best {
                    best = ns;
                }
            }
            times[which] = best;
        }
        println!("{:>8} {:>10.2} {:>10.2}", n, times[0], times[1]);
    }
    println!();
    println!("{:>22} {:>10}", "reciprocal", "ns/call");
    let mut divisors: Vec<u64> = Vec::with_capacity(1 << 16);
    for _ in 0..(1usize << 16) {
        divisors.push(next(&mut state) | (1u64 << 63));
    }
    for which in 0..2usize {
        let mut best = f64::MAX;
        for _ in 0..3 {
            let mut last: u64 = 0;
            let start = Instant::now();
            for round in 0..(1usize << 24) {
                let d = divisors[round % (1usize << 16)] ^ (last & 1);
                last = if d < (1u64 << 63) {
                    0
                } else if which == 0 {
                    limbs_div::reciprocal(d)
                } else {
                    limbs_div::reciprocal_by_table(d)
                };
            }
            let ns = start.elapsed().as_nanos() as f64 / (1usize << 24) as f64;
            checksum = checksum.wrapping_add(last);
            if ns < best {
                best = ns;
            }
        }
        println!("{:>22} {:>10.2}", if which == 0 { "one 128-bit division" } else { "table (Algorithm 2)" }, best);
    }
    println!("checksum {}", checksum);
}
