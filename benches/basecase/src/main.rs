// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `n` by `m` limb products, schoolbook: `limbs_mul::mul_basecase`, rows of the machine-code
//! `add_mul_1`, against `limbs_mul::mul`, compiled rows of `add_mul_limb_at`. Best of five, in
//! nanoseconds a limb product (`n * m`). Both must give the same limbs.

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
    let shapes: Vec<(usize, usize)> = vec![
        (1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (7, 7), (8, 8), (12, 12), (16, 16), (24, 24), (32, 32), (48, 48), (64, 64),
        (16, 8), (32, 8), (64, 16), (96, 32),
    ];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    let mut wrong = 0;
    for n in 1..40 {
        for m in 1..12 {
            for kind in 0..4 {
                let mut xs: Vec<u64> = Vec::with_capacity(n);
                let mut ys: Vec<u64> = Vec::with_capacity(m);
                for _ in 0..n {
                    xs.push(if kind == 0 || kind == 3 { next(&mut state) } else { u64::MAX });
                }
                for _ in 0..m {
                    ys.push(if kind == 0 || kind == 2 { next(&mut state) } else { u64::MAX });
                }
                if limbs_mul::mul_basecase(&xs, &ys) != limbs_mul::mul(&xs, &ys) {
                    wrong += 1;
                }
            }
        }
    }
    println!("{} wrong", wrong);
    println!("{:>5} {:>5} {:>10} {:>10} {:>8} {:>8}", "n", "m", "asm ns", "rt ns", "asm/l2", "rt/l2");
    for &(n, m) in shapes.iter() {
        let mut xs: Vec<u64> = Vec::with_capacity(n);
        let mut ys: Vec<u64> = Vec::with_capacity(m);
        for _ in 0..n {
            xs.push(next(&mut state));
        }
        for _ in 0..m {
            ys.push(next(&mut state));
        }
        let rounds = core::cmp::max(64, (1usize << 24) / (n * m));
        let mut best_asm = f64::MAX;
        let mut best_rt = f64::MAX;
        for _ in 0..5 {
            let start = Instant::now();
            for _ in 0..rounds {
                let p = limbs_mul::mul_basecase(&xs, &ys);
                checksum = checksum.wrapping_add(p[0]);
            }
            let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
            if ns < best_asm {
                best_asm = ns;
            }
            let start = Instant::now();
            for _ in 0..rounds {
                let p = limbs_mul::mul(&xs, &ys);
                checksum = checksum.wrapping_add(p[0]);
            }
            let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
            if ns < best_rt {
                best_rt = ns;
            }
        }
        let per = 1.0 / (n * m) as f64;
        println!("{:>5} {:>5} {:>10.1} {:>10.1} {:>8.3} {:>8.3}", n, m, best_asm, best_rt, best_asm * per, best_rt * per);
    }
    println!("checksum {}", checksum);
}
