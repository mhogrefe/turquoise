// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Float-valued functions of rational numbers: hashes them in five rounding modes, for comparison with other libraries: small
//! numbers, mixed random numbers, squares and powers and their neighbors, and long and short ones. With the argument `time` it times them
//! instead, to the nearest, in nanoseconds, best of six: on operands of the result's precision, and on small ones. After `hash` or
//! `time`, arguments name the functions to run.

use base::rounding::RoundingMode;
use core::cmp::Ordering;
use float::Float;
use natural::Natural;
use rational::Rational;
use std::time::Instant;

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


const NAMES: [&str; 19] = ["sqrt", "reciprocal_sqrt", "exp", "agm", "ln", "ln_1_plus_x", "exp_x_minus_1", "log_base_2", "log_base_10", "power_of_2", "power_of_10", "log_base_2_1_plus_x", "log_base_10_1_plus_x", "power_of_2_x_minus_1", "power_of_10_x_minus_1", "log_base", "log_base_1_plus_x", "log_base_power_of_2", "log_base_power_of_2_1_plus_x"];

// A base, and the exponent of a base that is a power of 2, taken from the precision.
fn base_of(prec: u64) -> u64 {
    match prec % 16 {
        0 => 3,
        1 => 5,
        2 => 6,
        3 => 7,
        4 => 9,
        5 => 10,
        6 => 12,
        7 => 36,
        8 => 100,
        9 => 1000,
        10 => 4,
        11 => 8,
        12 => 2,
        13 => 1000003,
        14 => 1 << 63,
        _ => u64::MAX,
    }
}

fn pow_of(prec: u64) -> i64 {
    match prec % 12 {
        0 => 3,
        1 => -1,
        2 => 1,
        3 => -3,
        4 => 7,
        5 => 64,
        6 => -100,
        7 => 1000003,
        8 => -1000003,
        9 => 2,
        10 => 10,
        _ => i64::MAX,
    }
}

// `1 / q`, or 0 for 0.
fn turned(q: &Rational) -> Rational {
    let zero = Rational::from_naturals(word(0), word(1));
    if *q == zero { zero } else { q.reciprocal() }
}

fn apply(which: u64, q: &Rational, prec: u64, m: u64) -> (Float, Ordering) {
    let prec = if prec == 0 { 1 } else { prec };
    let base = base_of(prec);
    let base = if base < 2 { 2 } else { base };
    let pow = pow_of(prec);
    let pow = if pow == 0 { 1 } else { pow };
    let mode = match m {
        0 => RoundingMode::Floor,
        1 => RoundingMode::Ceiling,
        2 => RoundingMode::Down,
        3 => RoundingMode::Up,
        _ => RoundingMode::Nearest,
    };
    match which {
        0 => Float::sqrt_rational_prec_round_ref(q, prec, mode),
        1 => Float::reciprocal_sqrt_rational_prec_round_ref(q, prec, mode),
        2 => Float::exp_rational_prec_round_ref(q, prec, mode),
        3 => Float::agm_rational_prec_round_ref_ref(q, &turned(q), prec, mode),
        4 => Float::ln_rational_prec_round_ref(q, prec, mode),
        5 => Float::ln_1_plus_x_rational_prec_round_ref(q, prec, mode),
        6 => Float::exp_x_minus_1_rational_prec_round_ref(q, prec, mode),
        7 => Float::log_base_2_rational_prec_round_ref(q, prec, mode),
        8 => Float::log_base_10_rational_prec_round_ref(q, prec, mode),
        9 => Float::power_of_2_rational_prec_round_ref(q, prec, mode),
        10 => Float::power_of_10_rational_prec_round_ref(q, prec, mode),
        11 => Float::log_base_2_1_plus_x_rational_prec_round_ref(q, prec, mode),
        12 => Float::log_base_10_1_plus_x_rational_prec_round_ref(q, prec, mode),
        13 => Float::power_of_2_x_minus_1_rational_prec_round_ref(q, prec, mode),
        14 => Float::power_of_10_x_minus_1_rational_prec_round_ref(q, prec, mode),
        15 => Float::log_base_rational_prec_round_ref(q, base, prec, mode),
        16 => Float::log_base_1_plus_x_rational_prec_round_ref(q, base, prec, mode),
        17 => Float::log_base_power_of_2_rational_prec_round_ref(q, pow, prec, mode),
        _ => Float::log_base_power_of_2_1_plus_x_rational_prec_round_ref(q, pow, prec, mode),
    }
}

// Adds a function's results in five modes to its hash.
fn hash_of(h: u64, which: u64, q: &Rational, prec: u64) -> u64 {
    let mut h = h;
    for m in 0..5u64 {
        let (z, o) = apply(which, q, prec, m);
        h = mix(h, match o {
            Ordering::Less => 1,
            Ordering::Equal => 2,
            Ordering::Greater => 3,
        });
        h = float_code(h, &z);
    }
    h
}

fn all(h: &mut Vec<u64>, q: &Rational, prec: u64) {
    for which in 0..NAMES.len() {
        if wanted(NAMES[which]) {
            h[which] = hash_of(h[which], which as u64, q, prec);
        }
    }
}

fn show(name: &str, h: &[u64]) {
    print!("{}", name);
    for i in 0..NAMES.len() {
        if wanted(NAMES[i]) {
            print!(" {} {:016x}", NAMES[i], h[i]);
        }
    }
    println!();
}

fn none() -> Vec<u64> {
    vec![0; NAMES.len()]
}

fn word(n: u64) -> Natural {
    Natural::from_owned_limbs_asc(vec![n])
}

// Whether to run a function: `hash NAME …` and `time NAME …` run only those named.
fn wanted(name: &str) -> bool {
    let args: Vec<String> = std::env::args().collect();
    let mut found = args.len() < 3;
    for i in 2..args.len() {
        if args[i] == name {
            found = true;
        }
    }
    found
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && args[1] == "time" { times(); } else { hashes(); }
}

fn hashes() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut h = none();
    for n in 0..40u64 {
        for d in 1..40u64 {
            all(&mut h, &fraction(word(n), word(d), false), 1);
            all(&mut h, &fraction(word(n), word(d), true), 5);
            all(&mut h, &fraction(word(n), word(d), false), 64);
        }
    }
    show("small", &h);
    h = none();
    for _ in 0..12000 {
        let q = some_rational(&mut state, 300, 300);
        let prec = 1 + next(&mut state) % 300;
        all(&mut h, &q, prec);
    }
    show("mixed", &h);
    // Squares, and numbers next to them.
    h = none();
    for i in 0..12000u64 {
        let n = natural(&mut state, 150);
        let d = if i % 2 == 0 { natural(&mut state, 150) } else { &word(1) << (next(&mut state) % 150) };
        let (n, d) = (&n * &n, &d * &d);
        let j = next(&mut state) % 300;
        let q = if i % 3 == 0 {
            fraction(n, d, false)
        } else if i % 3 == 1 {
            fraction((n << j) + &word(1), d << j, false)
        } else {
            fraction(n << j, (d << j) + &word(1), false)
        };
        let prec = 1 + next(&mut state) % 200;
        all(&mut h, &q, prec);
    }
    show("squares", &h);
    h = none();
    for i in 0..1500u64 {
        let q = if i % 3 == 0 {
            some_rational(&mut state, 5000, 100)
        } else if i % 3 == 1 {
            some_rational(&mut state, 100, 5000)
        } else {
            some_rational(&mut state, 64, 64)
        };
        let prec = 1 + next(&mut state) % 3000;
        all(&mut h, &q, prec);
    }
    show("uneven", &h);
    // Numbers from about 2^-120 to 2^33: next to 1, within range, and out of it.
    h = none();
    for _ in 0..6000 {
        let b = next(&mut state) % 154;
        let n = natural(&mut state, 60);
        let d = natural(&mut state, 60);
        let negative = next(&mut state) % 2 == 0;
        let q = if b < 120 { fraction(n, d << (120 - b), negative) } else { fraction(n << (b - 120), d, negative) };
        let prec = 1 + next(&mut state) % 150;
        all(&mut h, &q, prec);
    }
    show("sizes", &h);
    // Powers of bases, and numbers next to them; the same less 1.
    h = none();
    for i in 0..3000u64 {
        let root = [2u64, 3, 5, 6, 7, 10, 12, 1000003][(i % 8) as usize];
        let mut n = word(1);
        for _ in 0..next(&mut state) % 40 {
            n = n * word(root);
        }
        let n = if i % 5 == 0 { n + word(1) } else { n };
        let one = word(1);
        let q = if i % 3 == 0 { fraction(one, n, false) } else { fraction(n, one, false) };
        let prec = 1 + next(&mut state) % 200;
        all(&mut h, &q, prec);
        all(&mut h, &(&q - &fraction(word(1), word(1), false)), prec);
    }
    show("powers", &h);
}

fn times() {
    let sizes: Vec<u64> = vec![64, 128, 256, 1024, 4096, 16384, 65536];
    let mut checksum = 0u64;
    for shape in 0..2u64 {
        println!("{}", if shape == 0 { "operands of the precision" } else { "small rational numbers" });
        print!("{:>8}", "bits");
        for name in NAMES.iter() {
            print!(" {:>16}", name);
        }
        println!();
        for &w in sizes.iter() {
            let mut state: u64 = 0x1234_5678_9abc_def1;
            let mut qs = Vec::new();
            for _ in 0..16 {
                let b = if shape == 1 { 6 } else { w };
                let n = Natural::from_owned_limbs_asc(limbs(&mut state, b));
                let d = Natural::from_owned_limbs_asc(limbs(&mut state, b));
                qs.push(fraction(n, d, false));
            }
            print!("{:>8}", w);
            for which in 0..NAMES.len() {
                if !wanted(NAMES[which]) {
                    print!(" {:>16}", "-");
                    continue;
                }
                let mut best = f64::MAX;
                // The first pass sets how many passes a trial takes: about 4 ms, or one pass if that is longer.
                let mut rounds = 1u64;
                for trial in 0..6 {
                    let start = Instant::now();
                    for _ in 0..rounds {
                        for i in 0..16usize {
                            let (z, _) = apply(which as u64, &qs[i], w, 4);
                            checksum = checksum.wrapping_add(z.get_exponent().unwrap_or(1) as u64);
                        }
                    }
                    let t = start.elapsed().as_secs_f64() * 1e9 / rounds as f64 / 16.0;
                    if trial == 0 {
                        rounds = if t < 250000.0 { 1 + (250000.0 / (t + 1.0)) as u64 } else { 1 };
                    }
                    if t < best {
                        best = t;
                    }
                }
                print!(" {:>16.0}", best);
            }
            println!();
        }
    }
    println!("checksum {}", if checksum == 0 { 0 } else { 1 });
}
