// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `Rational` addition and multiplication on random fractions whose parts have `n` limbs
//! each, against the plain way: `(a·d + c·b) / (b·d)` or `(a·c) / (b·d)`, reduced by one GCD of the
//! products. Best of three, in nanoseconds per operation.

use base::arithmetic::Gcd;
use natural::Natural;
use rational::Rational;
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

fn random(state: &mut u64, n: usize) -> Natural {
    let mut xs = Vec::with_capacity(n);
    for _ in 0..n {
        xs.push(next(state));
    }
    xs[n - 1] |= 1u64 << 63;
    Natural::from_owned_limbs_asc(xs)
}

fn plain(num: Natural, den: Natural) -> u64 {
    let g = (&num).gcd(&den);
    let n = &num / &g;
    let d = &den / &g;
    (n.limb_count() + d.limb_count()) as u64
}

fn time<F: FnMut(usize) -> u64>(rounds: usize, mut f: F) -> (f64, u64) {
    let mut best = f64::MAX;
    let mut sum: u64 = 0;
    for _ in 0..3 {
        let start = Instant::now();
        for round in 0..rounds {
            sum = sum.wrapping_add(f(round));
        }
        let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
        if ns < best {
            best = ns;
        }
    }
    (best, sum)
}

fn main() {
    let lengths: Vec<usize> = vec![1, 2, 4, 16, 64, 256];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    println!("{:>6} {:>12} {:>12} {:>12} {:>12}", "limbs", "ns/add", "ns/add-plain", "ns/mul", "ns/mul-plain");
    for &n in lengths.iter() {
        let count = 64;
        let mut pool: Vec<(Rational, Rational, Natural, Natural, Natural, Natural)> = Vec::with_capacity(count);
        for _ in 0..count {
            let x = Rational::from_naturals(random(&mut state, n), random(&mut state, n));
            let y = Rational::from_naturals(random(&mut state, n), random(&mut state, n));
            let (a, b) = (x.numerator().unsigned_abs(), x.denominator());
            let (c, d) = (y.numerator().unsigned_abs(), y.denominator());
            pool.push((x, y, a, b, c, d));
        }
        let rounds = core::cmp::max(16, (1usize << 20) / (n * n));
        let (add, s1) = time(rounds, |r| { let p = &pool[r % count]; (&p.0 + &p.1).denominator().limb_count() as u64 });
        let (add_plain, s2) = time(rounds, |r| { let p = &pool[r % count]; plain(&(&p.2 * &p.5) + &(&p.4 * &p.3), &p.3 * &p.5) });
        let (mul, s3) = time(rounds, |r| { let p = &pool[r % count]; (&p.0 * &p.1).denominator().limb_count() as u64 });
        let (mul_plain, s4) = time(rounds, |r| { let p = &pool[r % count]; plain(&p.2 * &p.4, &p.3 * &p.5) });
        checksum = checksum.wrapping_add(s1).wrapping_add(s2).wrapping_add(s3).wrapping_add(s4);
        println!("{:>6} {:>12.0} {:>12.0} {:>12.0} {:>12.0}", n, add, add_plain, mul, mul_plain);
    }
    println!("checksum {}", checksum);
}
