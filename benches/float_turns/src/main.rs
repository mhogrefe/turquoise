// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! The trigonometric functions of floats and rational numbers for parts of a turn and for multiples of π: hashes the `prec_round` forms in
//! five rounding modes, for comparison with other libraries: special values, short operands, operands of all sizes, tiny ones, large ones,
//! ones next to multiples of a 24th of a turn, and long results. Arguments name the functions to run. `time` before them times them instead
//! (for a turn of 360), in microseconds, best of three, and `each` prints a hash for each operand.

use base::rounding::RoundingMode;
use core::cmp::Ordering;
use float::Float;
use natural::Natural;
use rational::Rational;
use std::time::Instant;

fn special(k: u64) -> Float {
    match k {
        0 => Float::nan(),
        1 => Float::infinity(),
        2 => Float::negative_infinity(),
        3 => Float::zero(),
        _ => Float::negative_zero(),
    }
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

const NAMES: [&str; 28] = ["sin_with_period", "cos_with_period", "tan_with_period", "cot_with_period", "sec_with_period", "csc_with_period", "sin_cos_with_period", "sin_with_period_rational", "cos_with_period_rational", "tan_with_period_rational", "cot_with_period_rational", "sec_with_period_rational", "csc_with_period_rational", "sin_cos_with_period_rational", "sin_pi", "cos_pi", "tan_pi", "cot_pi", "sec_pi", "csc_pi", "sin_cos_pi", "sin_pi_rational", "cos_pi_rational", "tan_pi_rational", "cot_pi_rational", "sec_pi_rational", "csc_pi_rational", "sin_cos_pi_rational"];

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

/// `bits` random bits, the highest 1.
fn digits(state: &mut u64, bits: u64) -> Natural {
    let bits = if bits == 0 { 1 } else { bits };
    let n = ((bits + 63) / 64) as usize;
    let mut xs: Vec<u64> = Vec::with_capacity(n);
    for _ in 0..n {
        xs.push(next(state));
    }
    if bits % 64 != 0 {
        xs[n - 1] &= (1u64 << (bits % 64)) - 1;
    }
    xs[n - 1] |= 1u64 << ((bits + 63) % 64);
    Natural::from_owned_limbs_asc(xs)
}

fn small(n: u64) -> Natural {
    Natural::from_owned_limbs_asc(vec![n])
}

/// `±n · 2^e`, exactly, and for a number that isn't to be exact, `±n/d · 2^e`.
fn float_of(n: &Natural, e: i64, negative: bool) -> Float {
    let bits = n.significant_bits() as u64;
    let x = Float::from_natural_prec_round(n.clone(), if bits == 0 { 1 } else { bits }, RoundingMode::Nearest).0 << e;
    if negative { -x } else { x }
}

fn rational_of(n: &Natural, d: &Natural, e: i64, negative: bool) -> Rational {
    let e = if e > 3000 { 3000 } else if e < -3000 { -3000 } else { e };
    let q = if e >= 0 {
        Rational::from_naturals(n.clone() << (e as u64), d.clone())
    } else {
        Rational::from_naturals(n.clone(), d.clone() << ((-e) as u64))
    };
    if negative { -q } else { q }
}

/// `±n/d · 2^e` in five modes, for a turn of `u`. The denominator is only for rationals.
fn hash_number(h: u64, which: usize, n: &Natural, d: &Natural, e: i64, negative: bool, u: u64, prec: u64) -> u64 {
    hash_of(h, which, &float_of(n, e, negative), &rational_of(n, d, e, negative), u, prec)
}

fn hash_of(h: u64, which: usize, x: &Float, q: &Rational, u: u64, prec: u64) -> u64 {
    let mut h = h;
    for m in 0..5u64 {
        if which % 7 == 6 {
            let (s, c, a, b) = both(which, x, q, u, prec, m);
            h = code(h, &s, a);
            h = code(h, &c, b);
        } else {
            let (z, o) = rounded(which, x, q, u, prec, m);
            h = code(h, &z, o);
        }
    }
    h
}

fn code(h: u64, z: &Float, o: Ordering) -> u64 {
    let h = mix(h, match o {
        Ordering::Less => 1,
        Ordering::Equal => 2,
        Ordering::Greater => 3,
    });
    float_code(h, z)
}

fn both(which: usize, x: &Float, q: &Rational, u: u64, prec: u64, mode: u64) -> (Float, Float, Ordering, Ordering) {
    let prec = if prec == 0 { 1 } else { prec };
    let mode = match mode {
        0 => RoundingMode::Floor,
        1 => RoundingMode::Ceiling,
        2 => RoundingMode::Down,
        3 => RoundingMode::Up,
        _ => RoundingMode::Nearest,
    };
    match which / 7 {
        0 => x.sin_cos_with_period_prec_round_ref(u, prec, mode),
        1 => Float::sin_cos_with_period_rational_prec_round_ref(q, u, prec, mode),
        2 => x.sin_cos_pi_prec_round_ref(prec, mode),
        _ => Float::sin_cos_pi_rational_prec_round_ref(q, prec, mode),
    }
}

fn rounded(which: usize, x: &Float, q: &Rational, u: u64, prec: u64, mode: u64) -> (Float, Ordering) {
    let prec = if prec == 0 { 1 } else { prec };
    let mode = match mode {
        0 => RoundingMode::Floor,
        1 => RoundingMode::Ceiling,
        2 => RoundingMode::Down,
        3 => RoundingMode::Up,
        _ => RoundingMode::Nearest,
    };
    match which {
        0 => x.sin_with_period_prec_round_ref(u, prec, mode),
        1 => x.cos_with_period_prec_round_ref(u, prec, mode),
        2 => x.tan_with_period_prec_round_ref(u, prec, mode),
        3 => x.cot_with_period_prec_round_ref(u, prec, mode),
        4 => x.sec_with_period_prec_round_ref(u, prec, mode),
        5 => x.csc_with_period_prec_round_ref(u, prec, mode),
        7 => Float::sin_with_period_rational_prec_round_ref(q, u, prec, mode),
        8 => Float::cos_with_period_rational_prec_round_ref(q, u, prec, mode),
        9 => Float::tan_with_period_rational_prec_round_ref(q, u, prec, mode),
        10 => Float::cot_with_period_rational_prec_round_ref(q, u, prec, mode),
        11 => Float::sec_with_period_rational_prec_round_ref(q, u, prec, mode),
        12 => Float::csc_with_period_rational_prec_round_ref(q, u, prec, mode),
        14 => x.sin_pi_prec_round_ref(prec, mode),
        15 => x.cos_pi_prec_round_ref(prec, mode),
        16 => x.tan_pi_prec_round_ref(prec, mode),
        17 => x.cot_pi_prec_round_ref(prec, mode),
        18 => x.sec_pi_prec_round_ref(prec, mode),
        19 => x.csc_pi_prec_round_ref(prec, mode),
        21 => Float::sin_pi_rational_prec_round_ref(q, prec, mode),
        22 => Float::cos_pi_rational_prec_round_ref(q, prec, mode),
        23 => Float::tan_pi_rational_prec_round_ref(q, prec, mode),
        24 => Float::cot_pi_rational_prec_round_ref(q, prec, mode),
        25 => Float::sec_pi_rational_prec_round_ref(q, prec, mode),
        _ => Float::csc_pi_rational_prec_round_ref(q, prec, mode),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let time = args.len() > 1 && args[1] == "time";
    let each = args.len() > 1 && args[1] == "each";
    // Each `more` at the end takes other operands.
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    for i in 1..args.len() {
        if args[i] == "more" {
            for _ in 0..3 {
                next(&mut seed);
            }
        }
    }
    for which in 0..NAMES.len() {
        let first = if time || each { 2 } else { 1 };
        let mut wanted = args.len() <= first;
        for i in first..args.len() {
            if args[i] == NAMES[which] {
                wanted = true;
            }
        }
        if wanted {
            println!("{}", NAMES[which]);
            if time { times(which); } else { hashes(which, each, seed); }
        }
    }
}

fn done(label: &str, h: u64) {
    println!("{} {:016x}", label, h);
}

/// Lengths of a turn: small ones, usual ones, powers of 2 and any.
fn turn(state: &mut u64, i: u64) -> u64 {
    let r = next(state);
    match i % 8 {
        0 => 1 + r % 24,
        1 => 360,
        2 => 2,
        3 => 1u64 << (r % 64),
        4 => 1 + r % 10000,
        5 => 400,
        6 => 12 << (r % 40),
        _ => if r == 0 { 1 } else { r },
    }
}

fn hashes(which: usize, each: bool, seed: u64) {
    let mut state: u64 = seed;
    let one = small(1);
    let mut h: u64 = 0;
    for i in 0..5u64 {
        let q = Rational::from_naturals(small(0), small(1));
        for prec in [1u64, 2, 53, 100].iter() {
            for u in [0u64, 1, 2, 7, 360].iter() {
                h = hash_of(h, which, &special(i), &q, *u, *prec);
            }
        }
    }
    h = hash_number(h, which, &one, &one, 3, false, 0, 10);
    done("specials", h);
    // Small fractions of a turn, all special angles among them.
    h = 0;
    for m in 1..200u64 {
        for i in 0..16u64 {
            let r = next(&mut state);
            let e = (r % 12) as i64 - 8;
            let u = turn(&mut state, i);
            h = hash_number(h, which, &small(m), &small(1 + r / 1024 % 12), e, i % 2 == 1, u, 1 + next(&mut state) % 120);
            if each {
                println!("short {} {} {:016x}", m, i, h);
            }
        }
    }
    done("short", h);
    h = 0;
    for i in 0..5000u64 {
        let b = 1 + next(&mut state) % 300;
        let e = (next(&mut state) % 80) as i64 - 30 - b as i64;
        let n = digits(&mut state, b);
        let d = digits(&mut state, 1 + i % 70);
        let u = turn(&mut state, i);
        h = hash_number(h, which, &n, &d, e, i % 2 == 0, u, 1 + next(&mut state) % 400);
        if each {
            println!("mixed {} {:016x}", i, h);
        }
    }
    done("mixed", h);
    // Close to 0, down to the least exponents, and powers of 2 among them.
    h = 0;
    for i in 0..2000u64 {
        let b = 1 + next(&mut state) % if i % 4 == 0 { 1 } else { 150 };
        let e = match i % 5 {
            0 => if i % 200 == 0 { (i / 200) as i64 - 1073741823 + (next(&mut state) % 70) as i64 } else { -((next(&mut state) % 1000) as i64) - 200 },
            1 => -((next(&mut state) % 30000) as i64),
            _ => -((next(&mut state) % 300) as i64),
        } - b as i64;
        let n = digits(&mut state, b);
        let d = if i % 3 == 0 { small(1) } else { small(1 + 2 * (i % 9)) };
        let u = turn(&mut state, i);
        let e = if i % 200 == 0 && (which % 14 >= 7) { -(1000 + (i as i64)) } else { e };
        h = hash_number(h, which, &n, &d, e, i % 2 == 0, u, 1 + next(&mut state) % 150);
        if each {
            println!("tiny {} {:016x}", i, h);
        }
    }
    done("tiny", h);
    // Large ones.
    h = 0;
    for i in 0..1500u64 {
        let b = 1 + next(&mut state) % 200;
        let e = (next(&mut state) % if i % 50 == 0 { 40000 } else { 2500 }) as i64;
        let n = digits(&mut state, b);
        let u = turn(&mut state, i);
        h = hash_number(h, which, &n, &small(1 + i % 7), e, i % 2 == 0, u, 1 + next(&mut state) % 200);
        if each {
            println!("large {} {:016x}", i, h);
        }
    }
    done("large", h);
    // Next to multiples of a 24th of a turn: `(k 2^s ± 1) u / (24 · 2^s)`, where a float needs a turn that 24 divides.
    h = 0;
    for i in 0..3000u64 {
        let k = 1 + next(&mut state) % if i % 2 == 0 { 48 } else { 1000000 };
        let s = 1 + next(&mut state) % 400;
        let v = 1 + next(&mut state) % 1000;
        let u = if which >= 14 { 2 } else { 24 * v };
        let n = small(k) << s;
        let n = if i % 3 == 0 { n + small(1) } else { n - small(1) };
        let k24 = if which >= 14 { small(12) } else { small(1) };
        let n = if which >= 14 { n } else { n * small(v) };
        h = hash_number(h, which, &n, &k24, -(s as i64), i % 4 < 2, u, 1 + next(&mut state) % 250);
        if each {
            println!("near {} {:016x}", i, h);
        }
    }
    done("near", h);
    // Long results.
    h = 0;
    for i in 0..60u64 {
        let prec = 400 + next(&mut state) % if i % 6 == 0 { 20000 } else { 4000 };
        let b = if i % 3 == 0 { 53 } else { prec };
        let e = (next(&mut state) % 12) as i64 - 8 - b as i64;
        let n = digits(&mut state, b);
        let d = digits(&mut state, 1 + i);
        let u = turn(&mut state, i);
        h = hash_number(h, which, &n, &d, e, i % 2 == 0, u, prec);
        if each {
            println!("long {} {:016x}", i, h);
        }
    }
    // The special angles, at a high precision.
    for k in 0..24u64 {
        let u = if which >= 14 { 2 } else { 24 };
        let d = if which >= 14 { small(12) } else { small(1) };
        h = hash_number(h, which, &small(k + 24), &d, 0, k % 2 == 0, u, 3000 + k);
        if each {
            println!("long {} {:016x}", 60 + k, h);
        }
    }
    done("long", h);
}

fn times(which: usize) {
    let mut checksum: u64 = 0;
    println!("{:>8} {:>12} {:>12} {:>12} {:>12} {:>12} {:>12}", "bits", "long", "short", "large", "small", "45", "18");
    let all: [u64; 14] = [53, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768, 65536, 262144, 1048576];
    let few = std::env::args().any(|a| a == "few");
    for &w in all.iter() {
        if few && w > 70000 {
            continue;
        }
        print!("{:>8}", w);
        for shape in 0..6u64 {
            let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
            let b = if shape == 0 { w } else { 53 };
            let n = digits(&mut state, b);
            let e = match shape { 0 | 1 => 1, 2 => 100, _ => -20 } - b as i64;
            let x = float_of(&n, e, false);
            let q = Rational::from_naturals(n, digits(&mut state, b));
            let k = if shape == 4 { 45 } else { 18 };
            let x = if shape < 4 { x } else { float_of(&small(k), 0, false) };
            let q = if shape < 4 { q } else { Rational::from_naturals(small(k), small(1)) };
            let rounds = core::cmp::max(1, 5000000 / (w * 40 + 1000));
            let mut best = f64::MAX;
            for _ in 0..if w > 200000 { 1 } else { 3 } {
                let start = Instant::now();
                for _ in 0..rounds {
                    let o = if which % 7 == 6 { both(which, &x, &q, 360, w, 4).2 } else { rounded(which, &x, &q, 360, w, 4).1 };
                    checksum = checksum.wrapping_add(match o {
                        Ordering::Less => 1,
                        _ => 2,
                    });
                }
                let t = start.elapsed().as_nanos() as f64 / rounds as f64;
                if t < best {
                    best = t;
                }
            }
            print!(" {:>12.2}", best / 1000.0);
        }
        println!();
    }
    println!("checksum {}", if checksum == 0 { 0 } else { 1 });
}
