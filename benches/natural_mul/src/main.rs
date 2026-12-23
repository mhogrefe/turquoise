// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `&x * &y` and `(&x).square()` on pseudo-random `Natural`s of `n` limbs each, for several
//! `n`, best of three, in nanoseconds per limb of the result, with a checksum that keeps the work
//! from being optimized away. The operands are the same, from the same xorshift seed, as those of
//! the Malachite and GMP harnesses whose results are kept in `docs/MUL_PLAN.md`.

use base::arithmetic::Square;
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
    let all: Vec<usize> = vec![
        64, 256, 1024, 2048, 4096, 8000, 15625, 30516, 76290, 152580, 262144, 524288, 600000, 1048576,
    ];
    // One length, if given, for profiling.
    let lengths: Vec<usize> = match std::env::args().nth(1) {
        Some(n) => vec![n.parse().unwrap()],
        None => all,
    };
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    println!("{:>8} {:>9} {:>9}", "limbs", "mul", "square");
    for &n in lengths.iter() {
        if n == 0 {
            continue;
        }
        let mut xs = Vec::with_capacity(n);
        let mut ys = Vec::with_capacity(n);
        for _ in 0..n {
            xs.push(next(&mut state));
        }
        for _ in 0..n {
            ys.push(next(&mut state));
        }
        let x = Natural::from_owned_limbs_asc(xs);
        let y = Natural::from_owned_limbs_asc(ys);
        let rounds = core::cmp::max(1, (1usize << 24) / (n * 64));
        let mut best_mul = f64::MAX;
        let mut best_square = f64::MAX;
        for _ in 0..3 {
            let start = Instant::now();
            for _ in 0..rounds {
                let z = &x * &y;
                checksum = checksum.wrapping_add(z.limb_count() as u64);
            }
            let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
            if ns < best_mul {
                best_mul = ns;
            }
            let start = Instant::now();
            for _ in 0..rounds {
                let z = (&x).square();
                checksum = checksum.wrapping_add(z.limb_count() as u64);
            }
            let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
            if ns < best_square {
                best_square = ns;
            }
        }
        let per = (2 * n) as f64;
        println!("{:>8} {:>9.2} {:>9.2}", n, best_mul / per, best_square / per);
    }
    println!("checksum {}", checksum);
}
