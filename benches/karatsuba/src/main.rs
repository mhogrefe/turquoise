// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Checks `limbs_product::mul` and `limbs_product::square` against schoolbook (`limbs_mul::mul`) on
//! random limbs and limbs of all ones, at every length up to 300 and at unequal lengths, then
//! times them against `limbs_mul::mul` and `limbs_mul::square`. Best of five, in nanoseconds a
//! limb product (`n * m`, and `n²` for squares).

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

fn limbs(state: &mut u64, n: usize, kind: usize) -> Vec<u64> {
    let mut xs: Vec<u64> = Vec::with_capacity(n);
    for i in 0..n {
        xs.push(if kind == 0 { next(state) } else if kind == 2 && i < n / 2 { 0 } else { u64::MAX });
    }
    xs
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    let mut wrong = 0;
    for n in 1..300 {
        for kind in 0..3 {
            let xs = limbs(&mut state, n, kind);
            let ys = limbs(&mut state, n, (kind + 1) % 3);
            if limbs_product::mul(&xs, &ys) != limbs_mul::mul(&xs, &ys) {
                if wrong < 5 {
                    println!("wrong product at {} by {}, kind {}", n, n, kind);
                }
                wrong += 1;
            }
            if limbs_product::square(&xs) != limbs_mul::mul(&xs, &xs) {
                wrong += 1;
            }
        }
    }
    // Toom-3 and Toom-4 sizes, through two levels of Toom-4 (a piece of `k + 1` limbs is itself
    // above the threshold from about 1600 limbs).
    let mut n = 300;
    while n < 4200 {
        for kind in 0..3 {
            let xs = limbs(&mut state, n, kind);
            let ys = limbs(&mut state, n, (kind + 1) % 3);
            if limbs_product::mul(&xs, &ys) != limbs_mul::mul(&xs, &ys) {
                if wrong < 5 {
                    println!("wrong product at {} by {}, kind {}", n, n, kind);
                }
                wrong += 1;
            }
            if limbs_product::square(&xs) != limbs_mul::mul(&xs, &xs) {
                if wrong < 5 {
                    println!("wrong square at {}, kind {}", n, kind);
                }
                wrong += 1;
            }
        }
        n += if n < 1300 { 7 } else { 191 };
    }
    let mut n = 40;
    while n < 700 {
        for m in [40, 41, 57, 80, 123] {
            for kind in 0..3 {
                let xs = limbs(&mut state, n, kind);
                let ys = limbs(&mut state, m, (kind + 2) % 3);
                if limbs_product::mul(&xs, &ys) != limbs_mul::mul(&xs, &ys) {
                    wrong += 1;
                }
            }
        }
        n += 37;
    }
    println!("{} wrong", wrong);
    println!("{:>5} {:>5} {:>9} {:>9} {:>9} {:>9}", "n", "m", "toom", "mul", "toom sq", "sq");
    let shapes: Vec<(usize, usize)> = vec![
        (32, 32), (48, 48), (64, 64), (80, 80), (96, 96), (128, 128), (160, 160), (192, 192),
        (256, 256), (384, 384), (512, 512), (768, 768), (1024, 1024), (2048, 2048), (4096, 4096), (128, 64), (256, 64), (512, 128), (1024, 256), (100, 60),
    ];
    for &(n, m) in shapes.iter() {
        let xs = limbs(&mut state, n, 0);
        let ys = limbs(&mut state, m, 0);
        let rounds = core::cmp::max(16, (1usize << 24) / (n * m));
        let mut best = [f64::MAX, f64::MAX, f64::MAX, f64::MAX];
        for _ in 0..5 {
            for k in 0..4 {
                let start = Instant::now();
                for _ in 0..rounds {
                    let p = if k == 0 {
                        limbs_product::mul(&xs, &ys)
                    } else if k == 1 {
                        limbs_mul::mul(&xs, &ys)
                    } else if k == 2 {
                        limbs_product::square(&xs)
                    } else {
                        limbs_mul::square(&xs)
                    };
                    checksum = checksum.wrapping_add(p[0]);
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best[k] {
                    best[k] = ns;
                }
            }
        }
        println!("{:>5} {:>5} {:>9.3} {:>9.3} {:>9.3} {:>9.3}", n, m, best[0] / (n * m) as f64,
            best[1] / (n * m) as f64, best[2] / (n * n) as f64, best[3] / (n * n) as f64);
    }
    println!("checksum {}", checksum);
}
