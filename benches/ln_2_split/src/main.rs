// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Hashes `⌊2^w · ln 2⌋` for many `w`, and times it, from `natural::splitting::ln_2_split` and one division. The hash is
//! for comparison with other libraries. `split` alone is the binary splitting; both are in microseconds, best of three.

use natural::splitting::ln_2_split;
use natural::Natural;
use std::time::Instant;

/// Enough terms for `w` bits: each gives more than 11.9.
fn split(w: u64) -> (Natural, Natural) {
    let terms = w / 11 + 2;
    if terms > 1 << 40 { ln_2_split(0) } else { ln_2_split(terms) }
}

fn digits(w: u64) -> Natural {
    let (q, t) = split(w);
    if q == Natural::from(0u64) {
        return q;
    }
    &(t << (w as u128)) / &(q << 1u128)
}

fn main() {
    let mut hash: u64 = 0;
    let mut w = 1;
    while w < 40000 {
        for limb in digits(w).to_limbs_asc() {
            hash = (hash ^ limb).wrapping_mul(0x100_0000_01b3).rotate_left(23);
        }
        w = w + w / 40 + 1;
    }
    println!("hash {:x}", hash);
    let all: Vec<u64> = vec![64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 65536, 262144, 1048576, 4194304];
    let mut checksum: u64 = 0;
    println!("{:>8} {:>10} {:>10}", "bits", "split", "ln 2");
    for &w in all.iter() {
        let rounds = core::cmp::max(1, 40000000 / (w * 20 + 4000));
        let mut best_split = f64::MAX;
        let mut best = f64::MAX;
        for _ in 0..3 {
            let start = Instant::now();
            for _ in 0..rounds {
                checksum = checksum.wrapping_add(split(w).0.limb_count());
            }
            let t = start.elapsed().as_nanos() as f64 / rounds as f64;
            if t < best_split {
                best_split = t;
            }
            let start = Instant::now();
            for _ in 0..rounds {
                checksum = checksum.wrapping_add(digits(w).limb_count());
            }
            let t = start.elapsed().as_nanos() as f64 / rounds as f64;
            if t < best {
                best = t;
            }
        }
        println!("{:>8} {:>10.2} {:>10.2}", w, best_split / 1000.0, best / 1000.0);
    }
    println!("checksum {}", checksum);
}
