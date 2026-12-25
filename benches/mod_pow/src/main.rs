// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `Modulus::pow`, `Modulus::mul`, `Modulus::square` (each checked against the product reduced) and `Modulus::inverse` (checked by a product; once on the base, averaged over 16 bases, and on many new bases each inverted once; with a third argument, only the last, untimed, for a profiler) with an odd modulus of `n` limbs, and base, factors and
//! exponent of `n` limbs below it (a second argument `pow` skips `mul`, for profiling): best of three, in nanoseconds per call, with a checksum that
//! keeps the work from being optimized away; then even moduli of the same lengths, even moduli whose low half is zero, and a one-word modulus with exponents of 16 and 256
//! limbs. Proved, so that the machine-code kernels run: the base
//! and factors go through `reduce`, whose contract gives `pow`'s and `mul`'s preconditions. The numbers come from the same xorshift seed as those
//! of the Malachite harness kept beside the results in `docs/ALGORITHMS.md`.

use modular::Modulus;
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

fn limbs(state: &mut u64, n: usize) -> Vec<u64> {
    let mut xs = Vec::with_capacity(n);
    for _ in 0..n {
        xs.push(next(state));
    }
    xs
}

fn main() {
    let all: Vec<usize> = vec![1, 2, 4, 8, 16, 32, 64];
    let lengths: Vec<usize> = match std::env::args().nth(1) {
        Some(n) => vec![n.parse().unwrap()],
        None => all,
    };
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    println!("{:>6} {:>14} {:>14} {:>14} {:>14} {:>14} {:>14}", "limbs", "ns/pow", "ns/mul", "ns/square", "ns/inverse", "ns/inverse16", "ns/inv-fresh");
    // Bases for the average over 16 inverses, from their own generator so that the other operands
    // stay as they were.
    let mut state16: u64 = 0x2545_f491_4f6c_dd1d;
    for &n in lengths.iter() {
        let mut ms = limbs(&mut state, n);
        ms[0] |= 1;
        ms[n - 1] |= 1u64 << 63;
        let m = Natural::from_owned_limbs_asc(ms);
        let mut top = limbs(&mut state, n);
        top[n - 1] >>= 1;
        let a = Natural::from_owned_limbs_asc(top);
        let mut other = limbs(&mut state, n);
        other[n - 1] >>= 1;
        let b = Natural::from_owned_limbs_asc(other);
        let e = Natural::from_owned_limbs_asc(limbs(&mut state, n));
        if m.limb_count() == 0 {
            continue;
        }
        let modulus = Modulus::new(m);
        // Already reduced, but `reduce` says so in its contract, which `pow` and `mul` need.
        let a = modulus.reduce(&a);
        let b = modulus.reduce(&b);
        if std::env::args().nth(3).is_some() {
            // Only inverses of new bases, each once, for a profiler: `mod_pow N x fresh`.
            let count = core::cmp::max(4096usize, (1usize << 24) / (n * n));
            for _ in 0..count {
                let mut t = limbs(&mut state16, n);
                t[n - 1] >>= 1;
                let x = modulus.reduce(&Natural::from_owned_limbs_asc(t));
                if let Some(y) = modulus.inverse(&x) {
                    checksum = checksum.wrapping_add(y.limb_count() as u64);
                }
            }
            continue;
        }
        let rounds = core::cmp::max(3usize, 4096 / (n * n * n));
        let mut best = f64::MAX;
        for _ in 0..3 {
            let start = Instant::now();
            for _ in 0..rounds {
                let p = modulus.pow(&a, &e);
                checksum = checksum.wrapping_add(p.limb_count() as u64);
            }
            let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
            if ns < best {
                best = ns;
            }
        }
        let mul_rounds = if std::env::args().nth(2).is_some() { 0 } else { core::cmp::max(64usize, (1usize << 22) / (n * n)) };
        let mut best_mul = f64::MAX;
        for _ in 0..3 {
            let start = Instant::now();
            for _ in 0..mul_rounds {
                let p = modulus.mul(&a, &b);
                checksum = checksum.wrapping_add(p.limb_count() as u64);
            }
            let ns = start.elapsed().as_nanos() as f64 / core::cmp::max(mul_rounds, 1) as f64;
            if ns < best_mul {
                best_mul = ns;
            }
        }
        let mut best_square = f64::MAX;
        for _ in 0..3 {
            let start = Instant::now();
            for _ in 0..mul_rounds {
                let p = modulus.square(&a);
                checksum = checksum.wrapping_add(p.limb_count() as u64);
            }
            let ns = start.elapsed().as_nanos() as f64 / core::cmp::max(mul_rounds, 1) as f64;
            if ns < best_square {
                best_square = ns;
            }
        }
        let mut best_inv = f64::MAX;
        let inv_rounds = core::cmp::max(16usize, (1usize << 18) / (n * n));
        for _ in 0..3 {
            let start = Instant::now();
            for _ in 0..inv_rounds {
                if let Some(x) = modulus.inverse(&a) {
                    checksum = checksum.wrapping_add(x.limb_count() as u64);
                }
            }
            let ns = start.elapsed().as_nanos() as f64 / inv_rounds as f64;
            if ns < best_inv {
                best_inv = ns;
            }
        }
        if let Some(x) = modulus.inverse(&a) {
            if x >= modulus.modulus() || modulus.mul(&a, &x) != modulus.reduce(&Natural::from(1u64)) {
                println!("INVERSE WRONG at {} limbs", n);
            }
        }
        // The average over 16 bases of each one's best time: each base reduced outside the timed
        // region, for `inverse`'s precondition, and each call timed alone, less the cost of
        // reading the clock.
        let mut raw: Vec<Natural> = Vec::new();
        for _ in 0..16 {
            let mut t = limbs(&mut state16, n);
            t[n - 1] >>= 1;
            raw.push(Natural::from_owned_limbs_asc(t));
        }
        let one = modulus.reduce(&Natural::from(1u64));
        let mut clock = f64::MAX;
        for _ in 0..1000 {
            let start = Instant::now();
            let ns = start.elapsed().as_nanos() as f64;
            if ns < clock {
                clock = ns;
            }
        }
        let calls = core::cmp::max(8usize, inv_rounds / 16);
        let mut sum16 = 0f64;
        for r in raw.iter() {
            let x = modulus.reduce(r);
            let mut best_x = f64::MAX;
            for _ in 0..calls {
                let start = Instant::now();
                let y = modulus.inverse(&x);
                let ns = start.elapsed().as_nanos() as f64 - clock;
                if ns < best_x {
                    best_x = ns;
                }
                if let Some(y) = y {
                    if modulus.mul(&x, &y) != one {
                        println!("INVERSE WRONG at {} limbs", n);
                    }
                }
            }
            sum16 += best_x;
        }
        let best_inv16 = sum16 / 16.0;
        // The mean over many bases, each new and inverted once, so that the branch predictor
        // can't learn one base's quotients, as it does when a call is repeated.
        let fresh = core::cmp::max(64usize, inv_rounds / 4);
        let mut sum_fresh = 0f64;
        for _ in 0..fresh {
            let mut t = limbs(&mut state16, n);
            t[n - 1] >>= 1;
            let x = modulus.reduce(&Natural::from_owned_limbs_asc(t));
            let start = Instant::now();
            let y = modulus.inverse(&x);
            sum_fresh += start.elapsed().as_nanos() as f64 - clock;
            if let Some(y) = y {
                if modulus.mul(&x, &y) != one {
                    println!("INVERSE WRONG at {} limbs", n);
                }
            }
        }
        let best_fresh = sum_fresh / fresh as f64;
        if modulus.mul(&a, &b) != modulus.reduce(&(&a * &b)) || modulus.square(&a) != modulus.reduce(&(&a * &a)) {
            println!("MISMATCH at {} limbs", n);
        }
        println!("{:>6} {:>14.0} {:>14.0} {:>14.0} {:>14.0} {:>14.0} {:>14.0}", n, best, best_mul, best_square, best_inv, best_inv16, best_fresh);
    }
    if std::env::args().nth(1).is_none() {
        // Even moduli of `n` limbs.
        println!("{:>6} {:>14}", "even", "ns/pow");
        for &n in [1usize, 2, 4, 8, 16, 32, 64].iter() {
            let mut ms = limbs(&mut state, n);
            ms[0] &= !1u64;
            ms[n - 1] |= 1u64 << 63;
            let m = Natural::from_owned_limbs_asc(ms);
            let mut top = limbs(&mut state, n);
            top[n - 1] >>= 1;
            let a = Natural::from_owned_limbs_asc(top);
            let e = Natural::from_owned_limbs_asc(limbs(&mut state, n));
            if m.limb_count() == 0 {
                continue;
            }
            let modulus = Modulus::new(m);
            let a = modulus.reduce(&a);
            let rounds = core::cmp::max(3usize, 4096 / (n * n * n));
            let mut best = f64::MAX;
            for _ in 0..3 {
                let start = Instant::now();
                for _ in 0..rounds {
                    let p = modulus.pow(&a, &e);
                    checksum = checksum.wrapping_add(p.limb_count() as u64);
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best {
                    best = ns;
                }
            }
            println!("{:>6} {:>14.0}", n, best);
        }
        // Even moduli whose low half is zero, so that `2^k` is half of `m`.
        println!("{:>6} {:>14}", "half", "ns/pow");
        for &n in [2usize, 4, 16, 64].iter() {
            let mut ms = limbs(&mut state, n);
            for x in ms.iter_mut().take(n / 2) {
                *x = 0;
            }
            ms[n / 2] |= 1;
            ms[n - 1] |= 1u64 << 63;
            let m = Natural::from_owned_limbs_asc(ms);
            let mut top = limbs(&mut state, n);
            top[n - 1] >>= 1;
            let a = Natural::from_owned_limbs_asc(top);
            let e = Natural::from_owned_limbs_asc(limbs(&mut state, n));
            if m.limb_count() == 0 {
                continue;
            }
            let modulus = Modulus::new(m);
            let a = modulus.reduce(&a);
            let rounds = core::cmp::max(3usize, 4096 / (n * n * n));
            let mut best = f64::MAX;
            for _ in 0..3 {
                let start = Instant::now();
                for _ in 0..rounds {
                    let p = modulus.pow(&a, &e);
                    checksum = checksum.wrapping_add(p.limb_count() as u64);
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best {
                    best = ns;
                }
            }
            println!("{:>6} {:>14.0}", n, best);
        }
        // A one-word modulus with long exponents.
        println!("{:>6} {:>14}", "e limbs", "ns/pow");
        let mut ms = limbs(&mut state, 1);
        ms[0] |= 1u64 << 63 | 1;
        let m = Natural::from_owned_limbs_asc(ms);
        let mut top = limbs(&mut state, 1);
        top[0] >>= 1;
        let a = Natural::from_owned_limbs_asc(top);
        if m.limb_count() != 0 {
            let modulus = Modulus::new(m);
            let a = modulus.reduce(&a);
            for &k in [16usize, 256].iter() {
                let e = Natural::from_owned_limbs_asc(limbs(&mut state, k));
                let rounds = core::cmp::max(3usize, 4096 / k);
                let mut best = f64::MAX;
                for _ in 0..3 {
                    let start = Instant::now();
                    for _ in 0..rounds {
                        let p = modulus.pow(&a, &e);
                        checksum = checksum.wrapping_add(p.limb_count() as u64);
                    }
                    let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                    if ns < best {
                        best = ns;
                    }
                }
                println!("{:>6} {:>14.0}", k, best);
            }
        }
    }
    println!("checksum {}", checksum);
}
