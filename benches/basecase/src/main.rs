// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `n` by `m` limb products, schoolbook: `limbs_mul::mul`, whose rows from 4 limbs on are the
//! machine-code `limbs_asm::add_mul_1`, and `limbs_mul::square`. Each is checked against a
//! reference built from compiled parts only (`mul_limb` rows added with `add_at`), whose time is
//! shown too. Best of five, in nanoseconds a limb product (`n * m`).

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

/// The product from compiled parts: each row `xs * ys[j]` by `mul_limb`, added in at limb `j`.
fn reference(xs: &[u64], ys: &[u64]) -> Vec<u64> {
    let n = xs.len();
    let m = ys.len();
    let mut out: Vec<u64> = Vec::new();
    out.resize_with_copies(n + m, 0);
    let mut j = 0;
    while j < m {
        let row = limbs_mul::mul_limb(xs, ys[j]);
        if j <= out.len() && row.len() <= out.len() - j {
            limbs_add::add_at(&mut out, j, &row);
        }
        j += 1;
    }
    out
}

fn main() {
    let shapes: Vec<(usize, usize)> = vec![
        (1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (7, 7), (8, 8), (12, 12), (16, 16), (24, 24),
        (32, 32), (48, 48), (64, 64), (16, 8), (32, 8), (64, 16), (96, 32),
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
                if limbs_mul::mul(&xs, &ys) != reference(&xs, &ys) {
                    wrong += 1;
                }
                if limbs_mul::square(&xs) != reference(&xs, &xs) {
                    wrong += 1;
                }
            }
        }
    }
    println!("{} wrong", wrong);
    println!("{:>5} {:>5} {:>9} {:>9} {:>9}", "n", "m", "mul", "square", "ref");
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
        let mut best = [f64::MAX, f64::MAX, f64::MAX];
        for _ in 0..5 {
            for k in 0..3 {
                let start = Instant::now();
                for _ in 0..rounds {
                    let p = if k == 0 {
                        limbs_mul::mul(&xs, &ys)
                    } else if k == 1 {
                        limbs_mul::square(&xs)
                    } else {
                        reference(&xs, &ys)
                    };
                    checksum = checksum.wrapping_add(p[0]);
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best[k] {
                    best[k] = ns;
                }
            }
        }
        // `square` is timed on `n` by `n`.
        println!("{:>5} {:>5} {:>9.3} {:>9.3} {:>9.3}", n, m, best[0] / (n * m) as f64,
            best[1] / (n * n) as f64, best[2] / (n * m) as f64);
    }
    println!("checksum {}", checksum);
}
