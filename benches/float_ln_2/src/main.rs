// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! `ln 2` as a float: hashes `ln_2_prec_round` in five rounding modes at every precision up to 1,500 and at some up to
//! 40,000, and times `ln_2_prec`, in microseconds, best of three. The hash is for comparison with other libraries.

use base::rounding::RoundingMode;
use core::cmp::Ordering;
use float::Float;
use std::time::Instant;

fn mix(h: u64, x: u64) -> u64 {
    (h ^ x).wrapping_mul(0x100_0000_01b3).rotate_left(23)
}

fn rounded(prec: u64, mode: u64) -> (Float, Ordering) {
    let prec = if prec == 0 { 1 } else { prec };
    match mode {
        0 => Float::ln_2_prec_round(prec, RoundingMode::Floor),
        1 => Float::ln_2_prec_round(prec, RoundingMode::Ceiling),
        2 => Float::ln_2_prec_round(prec, RoundingMode::Down),
        3 => Float::ln_2_prec_round(prec, RoundingMode::Up),
        _ => Float::ln_2_prec(prec),
    }
}

fn hash_of(h: u64, prec: u64) -> u64 {
    let mut h = h;
    for mode in 0..5u64 {
        let (x, o) = rounded(prec, mode);
        h = mix(h, match o {
            Ordering::Less => 1,
            Ordering::Equal => 2,
            Ordering::Greater => 3,
        });
        h = mix(h, match x.get_exponent() {
            Some(e) => e as u64,
            None => 77,
        });
        if let Some(m) = x.significand_ref() {
            for limb in m.to_limbs_asc() {
                h = mix(h, limb);
            }
        }
    }
    h
}

fn main() {
    let mut h: u64 = 0;
    for prec in 1..1501u64 {
        h = hash_of(h, prec);
    }
    let mut prec = 1501;
    while prec < 40000 {
        h = hash_of(h, prec);
        prec = prec + prec / 40 + 1;
    }
    println!("hash {:x}", h);
    let all: Vec<u64> = vec![53, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 65536, 262144, 1048576, 4194304];
    let mut checksum: u64 = 0;
    for &p in all.iter() {
        let rounds = core::cmp::max(1, 40000000 / (p * 20 + 4000));
        let mut best = f64::MAX;
        for _ in 0..3 {
            let start = Instant::now();
            for _ in 0..rounds {
                checksum = checksum.wrapping_add(match rounded(p, 4).1 {
                    Ordering::Less => 1,
                    _ => 2,
                });
            }
            let t = start.elapsed().as_nanos() as f64 / rounds as f64;
            if t < best {
                best = t;
            }
        }
        println!("{:>8} {:>10.2}", p, best / 1000.0);
    }
    println!("checksum {}", checksum);
}
