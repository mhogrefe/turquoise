// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times adding one `n`-limb number into another: the machine code of `limbs_asm::add_into` and the
//! compiled loop of `limbs_add::add_at`, best of five, in nanoseconds a call and cycles a limb
//! at 2.98 GHz. Both must give the same limbs and carry.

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

/// The machine code, if `ys` fits in `xs` from `at`.
fn asm_add(xs: &mut [u64], at: usize, ys: &[u64]) -> u64 {
    if at <= xs.len() && ys.len() <= xs.len() - at {
        limbs_asm::add_into(xs, at, ys)
    } else {
        0
    }
}

/// The compiled loop, if `ys` fits in `xs` from `at`.
fn rattle_add(xs: &mut [u64], at: usize, ys: &[u64]) -> u64 {
    if at <= xs.len() && ys.len() <= xs.len() - at {
        if limbs_add::add_at(xs, at, ys) {
            1
        } else {
            0
        }
    } else {
        0
    }
}

fn main() {
    let lengths: Vec<usize> = vec![1, 2, 3, 4, 5, 7, 8, 16, 32, 64, 128, 1024];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    let mut wrong = 0;
    // Check first, with the extremes too.
    for &n in lengths.iter() {
        for kind in 0..6 {
            // Kinds 3 to 5 add from limb 2 of a longer `xs`.
            let at = if kind < 3 { 0 } else { 2 };
            let mut xs: Vec<u64> = Vec::with_capacity(n + 2 * at);
            let mut ys: Vec<u64> = Vec::with_capacity(n);
            for _ in 0..n {
                let (x, y) = match kind % 3 {
                    0 => (next(&mut state), next(&mut state)),
                    1 => (u64::MAX, u64::MAX),
                    _ => (u64::MAX, next(&mut state) & 1),
                };
                xs.push(x);
                ys.push(y);
            }
            for _ in 0..2 * at {
                xs.push(next(&mut state));
            }
            let mut a = xs.clone();
            let mut b = xs.clone();
            let ca = asm_add(&mut a, at, &ys);
            let cb = rattle_add(&mut b, at, &ys);
            if a != b || ca != cb {
                wrong += 1;
            }
        }
    }
    println!("{} wrong", wrong);
    println!("{:>6} {:>10} {:>10} {:>8} {:>8}", "limbs", "asm ns", "rattle ns", "asm c/l", "rt c/l");
    for &n in lengths.iter() {
        let mut xs: Vec<u64> = Vec::with_capacity(n);
        let mut ys: Vec<u64> = Vec::with_capacity(n);
        for _ in 0..n {
            xs.push(next(&mut state));
            ys.push(next(&mut state));
        }
        let rounds = core::cmp::max(64, (1usize << 24) / n);
        let mut best_asm = f64::MAX;
        let mut best_rt = f64::MAX;
        for _ in 0..5 {
            let start = Instant::now();
            for _ in 0..rounds {
                checksum = checksum.wrapping_add(asm_add(&mut xs, 0, &ys));
            }
            let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
            if ns < best_asm {
                best_asm = ns;
            }
            let start = Instant::now();
            for _ in 0..rounds {
                checksum = checksum.wrapping_add(rattle_add(&mut xs, 0, &ys));
            }
            let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
            if ns < best_rt {
                best_rt = ns;
            }
        }
        let per = 2.98 / n as f64;
        println!("{:>6} {:>10.1} {:>10.1} {:>8.2} {:>8.2}", n, best_asm, best_rt, best_asm * per, best_rt * per);
    }
    println!("checksum {}", checksum);
}
