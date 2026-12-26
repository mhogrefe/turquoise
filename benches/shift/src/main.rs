// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `limbs_shift::shr` of an `n`-limb number by `64k` bits (whole limbs) and by `64k + 7`,
//! with `k = n/2`, against copying the `n - k` limbs that remain (`to_vec`), best of five, in ns a
//! call and ns a limb of the result.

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
    let lengths: Vec<usize> = vec![4, 16, 64, 256, 1024, 4096];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    println!("{:>6} {:>10} {:>10} {:>10} {:>10}", "limbs", "shr 64k", "shr 64k+7", "copy", "ns/limb");
    for &n in lengths.iter() {
        let mut xs = Vec::with_capacity(n);
        for _ in 0..n {
            xs.push(next(&mut state));
        }
        let k = n / 2;
        let rounds = core::cmp::max(1024, (1usize << 24) / n);
        let mut best = [f64::MAX; 3];
        for _ in 0..5 {
            for which in 0..3 {
                let start = Instant::now();
                for _ in 0..rounds {
                    let ys = if which == 0 {
                        limbs_shift::shr(&xs, 64 * k as u128)
                    } else if which == 1 {
                        limbs_shift::shr(&xs, 64 * k as u128 + 7)
                    } else {
                        xs[k..].to_vec()
                    };
                    checksum = checksum.wrapping_add(ys[0]);
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best[which] {
                    best[which] = ns;
                }
            }
        }
        println!("{:>6} {:>10.1} {:>10.1} {:>10.1} {:>10.3}", n, best[0], best[1], best[2], best[1] / (n - k) as f64);
    }
    println!("checksum {}", checksum);
}
