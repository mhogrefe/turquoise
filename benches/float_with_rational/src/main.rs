// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Functions of a float and a rational number: hashes them in five rounding modes, for comparison with other libraries: special
//! values, mixed random numbers, sums that cancel and ties, and numbers far apart. With the argument `time` it times them to
//! the nearest, in nanoseconds, best of six: on operands of the result's precision, on a small rational number, and on
//! numbers `2^1000000` apart.

use base::rounding::RoundingMode;
use core::cmp::Ordering;
use float::Float;
use natural::Natural;
use rational::Rational;
use std::time::Instant;

fn specials() -> Vec<Float> {
    vec![Float::nan(), Float::infinity(), Float::negative_infinity(), Float::zero(), Float::negative_zero()]
}

fn fraction(n: Natural, d: Natural, negative: bool) -> Rational {
    let q = Rational::from_naturals(n, d);
    if negative { -q } else { q }
}

fn float_code(h: u64, x: &Float) -> u64 {
    match x {
        Float::NaN => mix(h, 1),
        Float::Infinity(s) => mix(h, if *s { 2 } else { 3 }),
        Float::Zero(s) => mix(h, if *s { 4 } else { 5 }),
        Float::Finite { sign, exponent, precision, significand, .. } => {
            let mut h = mix(h, if *sign { 6 } else { 7 });
            h = mix(h, *exponent as u64);
            h = mix(h, *precision);
            for &l in significand.to_limbs_asc().iter() {
                h = mix(h, l);
            }
            h
        }
    }
}

fn build(limbs: Vec<u64>, prec: u64, shift: i64, negative: bool) -> Float {
    let prec = if prec == 0 { 1 } else { prec };
    let x = Float::from_natural_prec_round(Natural::from_owned_limbs_asc(limbs), prec, RoundingMode::Nearest).0 << shift;
    if negative { -x } else { x }
}

fn mix(h: u64, x: u64) -> u64 {
    h.wrapping_mul(0x100000001b3).wrapping_add(x)
}

fn next(state: &mut u64) -> u64 {
    // xorshift64
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

// `bits` random bits, the highest 1.
fn limbs(state: &mut u64, bits: u64) -> Vec<u64> {
    let n = ((bits + 63) / 64) as usize;
    let mut xs = Vec::with_capacity(n);
    for _ in 0..n {
        xs.push(next(state));
    }
    if bits % 64 != 0 {
        xs[n - 1] &= (1u64 << (bits % 64)) - 1;
    }
    xs[n - 1] |= 1u64 << ((bits + 63) % 64);
    xs
}

fn natural(state: &mut u64, max_bits: u64) -> Natural {
    let bits = 1 + next(state) % max_bits;
    Natural::from_owned_limbs_asc(limbs(state, bits))
}

fn some_rational(state: &mut u64, max_n: u64, max_d: u64) -> Rational {
    let n = natural(state, max_n);
    let d = natural(state, max_d);
    let negative = next(state) % 2 == 0;
    fraction(n, d, negative)
}

fn some_float(state: &mut u64, max_bits: u64, e: i64) -> Float {
    let bits = 1 + next(state) % max_bits;
    let xs = limbs(state, bits);
    let negative = next(state) % 2 == 0;
    build(xs, bits, e - bits as i64, negative)
}

fn apply(which: u64, x: &Float, q: &Rational, prec: u64, m: u64) -> (Float, Ordering) {
    let prec = if prec == 0 { 1 } else { prec };
    let mode = match m {
        0 => RoundingMode::Floor,
        1 => RoundingMode::Ceiling,
        2 => RoundingMode::Down,
        3 => RoundingMode::Up,
        _ => RoundingMode::Nearest,
    };
    match which {
        0 => x.add_rational_prec_round_ref_ref(q, prec, mode),
        1 => x.sub_rational_prec_round_ref_ref(q, prec, mode),
        2 => x.mul_rational_prec_round_ref_ref(q, prec, mode),
        3 => x.div_rational_prec_round_ref_ref(q, prec, mode),
        4 => Float::rational_div_float_prec_round_ref_ref(q, x, prec, mode),
        5 => x.max_rational_prec_round_ref_ref(q, prec, mode),
        6 => x.min_rational_prec_round_ref_ref(q, prec, mode),
        _ => x.agm_float_rational_prec_round_ref_ref(q, prec, mode),
    }
}

// Adds a function's results in five modes to its hash.
fn hash_of(h: u64, which: u64, x: &Float, q: &Rational, prec: u64) -> u64 {
    let mut h = h;
    for m in 0..5u64 {
        let (z, o) = apply(which, x, q, prec, m);
        h = mix(h, match o {
            Ordering::Less => 1,
            Ordering::Equal => 2,
            Ordering::Greater => 3,
        });
        h = float_code(h, &z);
    }
    h
}

fn show(name: &str, h: &[u64; 8]) {
    println!("{} add {:016x} sub {:016x} mul {:016x} div {:016x} rdiv {:016x} max {:016x} min {:016x} agm {:016x}", name, h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
}

fn all_of(h: &mut [u64; 8], x: &Float, q: &Rational, prec: u64) {
    for which in 0..8usize {
        h[which] = hash_of(h[which], which as u64, x, q, prec);
    }
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let small: Vec<u64> = vec![0, 1, 2, 3, 5];
    let mut all = specials();
    all.push(build(vec![3], 2, -1, false));
    all.push(build(vec![3], 2, -1, true));
    let mut h = [0u64; 8];
    for x in all.iter() {
        for &n in small.iter() {
            for d in 1..4u64 {
                for s in 0..2u64 {
                    let q = fraction(Natural::from_owned_limbs_asc(vec![n]), Natural::from_owned_limbs_asc(vec![d]), s == 1);
                    all_of(&mut h, x, &q, 1);
                    all_of(&mut h, x, &q, 100);
                }
            }
        }
    }
    show("specials", &h);
    h = [0u64; 8];
    for _ in 0..20000 {
        let e = (next(&mut state) % 400) as i64 - 200;
        let x = some_float(&mut state, 300, e);
        let q = some_rational(&mut state, 300, 300);
        let prec = 1 + next(&mut state) % 300;
        all_of(&mut h, &x, &q, prec);
    }
    show("mixed", &h);
    // The rational number is the float, or close to it, or half a unit in some place of it.
    h = [0u64; 8];
    for i in 0..12000u64 {
        let bits = 1 + next(&mut state) % 200;
        let m = limbs(&mut state, bits);
        let k = next(&mut state) % 250;
        let x = build(m.clone(), bits, -(k as i64), next(&mut state) % 2 == 0);
        let one = Natural::from_owned_limbs_asc(vec![1]);
        let n = Natural::from_owned_limbs_asc(m);
        let negative = next(&mut state) % 2 == 0;
        let j = next(&mut state) % 300;
        let q = if i % 4 == 0 {
            fraction(n, &one << k, negative)
        } else if i % 4 == 1 {
            fraction((n << j) + &one, &one << (k + j), negative)
        } else if i % 4 == 2 {
            fraction(one.clone(), &one << j, negative)
        } else {
            let t = natural(&mut state, 60);
            fraction(&(n * &t) + &one, (&one << k) * &t, negative)
        };
        let prec = 1 + next(&mut state) % 300;
        all_of(&mut h, &x, &q, prec);
    }
    show("cancel", &h);
    // Exponents that differ by about the sizes, and now and then by up to 2^24.
    h = [0u64; 8];
    for i in 0..20000u64 {
        let prec = 1 + next(&mut state) % 200;
        let bound = if i % 2000 == 0 { 33554432 } else { 1000 };
        let e = (next(&mut state) % bound) as i64 - (bound / 2) as i64;
        let x = some_float(&mut state, 200, e);
        let q = if i % 5 == 0 { some_rational(&mut state, 3, 1) } else if i % 5 == 1 { some_rational(&mut state, 1, 5) } else { some_rational(&mut state, 200, 200) };
        all_of(&mut h, &x, &q, prec);
    }
    show("far", &h);
    if std::env::args().count() > 1 {
        times();
    }
}

fn times() {
    let sizes: Vec<u64> = vec![64, 128, 256, 1024, 4096, 16384, 65536];
    let mut checksum = 0u64;
    for shape in 0..3u64 {
        println!("{}", if shape == 0 { "operands of the precision" } else if shape == 1 { "a small rational number" } else { "far apart" });
        println!("{:>8} {:>12} {:>12} {:>12} {:>12} {:>12} {:>12} {:>12} {:>12}", "bits", "add", "sub", "mul", "div", "rdiv", "max", "min", "agm");
        for &w in sizes.iter() {
            let mut state: u64 = 0x1234_5678_9abc_def1;
            let mut xs = Vec::new();
            let mut qs = Vec::new();
            for _ in 0..16 {
                let e = if shape == 2 { 1000000 } else { 1 };
                let l = limbs(&mut state, w);
                xs.push(build(l, w, e - w as i64, false));
                let b = if shape == 1 { 6 } else { w };
                let n = Natural::from_owned_limbs_asc(limbs(&mut state, b));
                let d = Natural::from_owned_limbs_asc(limbs(&mut state, b));
                qs.push(fraction(n, d, false));
            }
            let mut best = [f64::MAX; 8];
            for which in 0..8usize {
                // The first pass sets how many passes a trial takes: about 4 ms, or one pass if that is longer.
                let mut rounds = 1u64;
                for trial in 0..6 {
                    let start = Instant::now();
                    for _ in 0..rounds {
                        for i in 0..16usize {
                            let (z, _) = apply(which as u64, &xs[i], &qs[i], w, 4);
                            checksum = checksum.wrapping_add(z.get_exponent().unwrap() as u64);
                        }
                    }
                    let t = start.elapsed().as_secs_f64() * 1e9 / rounds as f64 / 16.0;
                    if trial == 0 {
                        rounds = if t < 250000.0 { 1 + (250000.0 / (t + 1.0)) as u64 } else { 1 };
                    }
                    if t < best[which] {
                        best[which] = t;
                    }
                }
            }
            println!("{:>8} {:>12.0} {:>12.0} {:>12.0} {:>12.0} {:>12.0} {:>12.0} {:>12.0} {:>12.0}", w, best[0], best[1], best[2], best[3], best[4], best[5], best[6], best[7]);
        }
    }
    println!("checksum {}", if checksum == 0 { 0 } else { 1 });
}
