// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! The inverse trigonometric functions of floats and rational numbers, in radians, in parts of a turn and in multiples of π: hashes the
//! `prec_round` forms in five rounding modes, for comparison with other libraries: special values, short operands, operands of all sizes,
//! tiny and huge ones, ones next to numbers with a special angle, and long results. Arguments name the functions to run. `time` before
//! them times them instead (for a turn of 360), in microseconds, best of three, and `each` prints a hash for each operand.

use base::arithmetic::FloorSqrt;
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

const NAMES: [&str; 42] = [
    "atan", "acot", "asin", "acos", "asec", "acsc", "atan2",
    "atan_rational", "acot_rational", "asin_rational", "acos_rational", "asec_rational", "acsc_rational", "atan2_rational",
    "atan_with_period", "acot_with_period", "asin_with_period", "acos_with_period", "asec_with_period", "acsc_with_period", "atan2_with_period",
    "atan_with_period_rational", "acot_with_period_rational", "asin_with_period_rational", "acos_with_period_rational", "asec_with_period_rational", "acsc_with_period_rational", "atan2_with_period_rational",
    "atan_pi", "acot_pi", "asin_pi", "acos_pi", "asec_pi", "acsc_pi", "atan2_pi",
    "atan_pi_rational", "acot_pi_rational", "asin_pi_rational", "acos_pi_rational", "asec_pi_rational", "acsc_pi_rational", "atan2_pi_rational",
];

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

/// The operands: `x`, and for `atan2` also `y`, as floats and as rational numbers.
#[derive(Drop)]
struct Point {
    x: Float,
    q: Rational,
    y: Float,
    r: Rational,
}

fn hash_of(h: u64, which: usize, a: &Point, u: u64, prec: u64) -> u64 {
    let mut h = h;
    for m in 0..5u64 {
        let (z, o) = rounded(which, a, u, prec, m);
        h = code(h, &z, o);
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

fn rounded(which: usize, a: &Point, u: u64, prec: u64, mode: u64) -> (Float, Ordering) {
    let prec = if prec == 0 { 1 } else { prec };
    let mode = match mode {
        0 => RoundingMode::Floor,
        1 => RoundingMode::Ceiling,
        2 => RoundingMode::Down,
        3 => RoundingMode::Up,
        _ => RoundingMode::Nearest,
    };
    match which {
        0 => a.x.atan_prec_round_ref(prec, mode),
        1 => a.x.acot_prec_round_ref(prec, mode),
        2 => a.x.asin_prec_round_ref(prec, mode),
        3 => a.x.acos_prec_round_ref(prec, mode),
        4 => a.x.asec_prec_round_ref(prec, mode),
        5 => a.x.acsc_prec_round_ref(prec, mode),
        6 => a.y.atan2_prec_round_ref_ref(&a.x, prec, mode),
        7 => Float::atan_rational_prec_round_ref(&a.q, prec, mode),
        8 => Float::acot_rational_prec_round_ref(&a.q, prec, mode),
        9 => Float::asin_rational_prec_round_ref(&a.q, prec, mode),
        10 => Float::acos_rational_prec_round_ref(&a.q, prec, mode),
        11 => Float::asec_rational_prec_round_ref(&a.q, prec, mode),
        12 => Float::acsc_rational_prec_round_ref(&a.q, prec, mode),
        13 => Float::atan2_rational_prec_round_ref(&a.r, &a.q, prec, mode),
        14 => a.x.atan_with_period_prec_round_ref(u, prec, mode),
        15 => a.x.acot_with_period_prec_round_ref(u, prec, mode),
        16 => a.x.asin_with_period_prec_round_ref(u, prec, mode),
        17 => a.x.acos_with_period_prec_round_ref(u, prec, mode),
        18 => a.x.asec_with_period_prec_round_ref(u, prec, mode),
        19 => a.x.acsc_with_period_prec_round_ref(u, prec, mode),
        20 => a.y.atan2_with_period_prec_round_ref_ref(&a.x, u, prec, mode),
        21 => Float::atan_with_period_rational_prec_round_ref(&a.q, u, prec, mode),
        22 => Float::acot_with_period_rational_prec_round_ref(&a.q, u, prec, mode),
        23 => Float::asin_with_period_rational_prec_round_ref(&a.q, u, prec, mode),
        24 => Float::acos_with_period_rational_prec_round_ref(&a.q, u, prec, mode),
        25 => Float::asec_with_period_rational_prec_round_ref(&a.q, u, prec, mode),
        26 => Float::acsc_with_period_rational_prec_round_ref(&a.q, u, prec, mode),
        27 => Float::atan2_with_period_rational_prec_round_ref(&a.r, &a.q, u, prec, mode),
        28 => a.x.atan_pi_prec_round_ref(prec, mode),
        29 => a.x.acot_pi_prec_round_ref(prec, mode),
        30 => a.x.asin_pi_prec_round_ref(prec, mode),
        31 => a.x.acos_pi_prec_round_ref(prec, mode),
        32 => a.x.asec_pi_prec_round_ref(prec, mode),
        33 => a.x.acsc_pi_prec_round_ref(prec, mode),
        34 => a.y.atan2_pi_prec_round_ref_ref(&a.x, prec, mode),
        35 => Float::atan_pi_rational_prec_round_ref(&a.q, prec, mode),
        36 => Float::acot_pi_rational_prec_round_ref(&a.q, prec, mode),
        37 => Float::asin_pi_rational_prec_round_ref(&a.q, prec, mode),
        38 => Float::acos_pi_rational_prec_round_ref(&a.q, prec, mode),
        39 => Float::asec_pi_rational_prec_round_ref(&a.q, prec, mode),
        40 => Float::acsc_pi_rational_prec_round_ref(&a.q, prec, mode),
        _ => Float::atan2_pi_rational_prec_round_ref(&a.r, &a.q, prec, mode),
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

/// `±n/d · 2^e`, and a second number of the same kind for `atan2`: `c · 2^f` times the first.
fn point(n: &Natural, d: &Natural, e: i64, negative: bool, c: &Natural, f: i64, other: bool) -> Point {
    Point {
        x: float_of(n, e, negative),
        q: rational_of(n, d, e, negative),
        y: float_of(&(n * c), e + f, other),
        r: rational_of(&(n * c), d, e + f, other),
    }
}

/// An exponent for a number of `b` bits from the domain of the function, or about as often on either side of 1.
fn place(which: usize, b: u64, r: u64, wide: u64) -> i64 {
    let r = r % wide;
    let b = b as i64;
    match which % 7 {
        2 | 3 => -(r as i64) - b,
        4 | 5 => 1 + r as i64 - b,
        _ => if r % 2 == 0 { (r / 2) as i64 - b } else { -((r / 2) as i64) - b },
    }
}

fn hashes(which: usize, each: bool, seed: u64) {
    let mut state: u64 = seed;
    let one = small(1);
    let mut h: u64 = 0;
    for i in 0..5u64 {
        for j in 0..7u64 {
            for prec in [1u64, 2, 53, 100].iter() {
                for u in [0u64, 1, 2, 7, 360].iter() {
                    let x = if i < 5 { special(i) } else { special(0) };
                    let y = match j { 5 => float_of(&small(3), -1, false), 6 => float_of(&small(3), -1, true), _ => special(j) };
                    let q = rational_of(&small(if i == 0 { 0 } else { 1 }), &one, 0, i % 2 == 1);
                    let r = rational_of(&small(if j == 0 { 0 } else { 1 }), &one, 0, j % 2 == 1);
                    h = hash_of(h, which, &Point { x, q, y, r }, *u, *prec);
                    if which % 7 == 6 && j >= 5 {
                        // the finite number first
                        let x = float_of(&small(3), -1, j == 5);
                        let q = rational_of(&small(3), &one, 0, j == 5);
                        let r = rational_of(&small(0), &one, 0, false);
                        h = hash_of(h, which, &Point { x, q, y: special(i), r }, *u, *prec);
                    }
                }
            }
        }
    }
    h = hash_of(h, which, &point(&one, &one, 3, false, &one, 0, false), 0, 10);
    h = hash_of(h, which, &point(&one, &one, -3, true, &one, 0, false), 0, 10);
    done("specials", h);
    // Small fractions, all with a special angle among them.
    h = 0;
    for m in 1..100u64 {
        for i in 0..24u64 {
            let r = next(&mut state);
            let e = (r % 12) as i64 - 8;
            let u = turn(&mut state, i);
            let c = if i % 3 == 0 { 1 } else { 1 + r / 512 % 9 };
            let a = point(&small(m), &small(1 + r / 1024 % 12), e, i % 2 == 1, &small(c), if i % 3 == 0 { 0 } else { (i % 5) as i64 - 2 }, i % 4 < 2);
            h = hash_of(h, which, &a, u, 1 + next(&mut state) % 120);
            if each {
                println!("short {} {} {:016x}", m, i, h);
            }
        }
    }
    done("short", h);
    h = 0;
    for i in 0..4000u64 {
        let b = 1 + next(&mut state) % 300;
        let e = place(which, b, next(&mut state), 24);
        let n = digits(&mut state, b);
        let bd = if i % 4 == 0 { 1 } else { 1 + i % 70 };
        let d = digits(&mut state, bd);
        let u = turn(&mut state, i);
        let bc = 1 + next(&mut state) % 100;
        let c = digits(&mut state, bc);
        let f = (next(&mut state) % 40) as i64 - 20 - bc as i64;
        let a = point(&n, &d, e + bd as i64, i % 2 == 0, &c, f, i % 4 < 2);
        h = hash_of(h, which, &a, u, 1 + next(&mut state) % 400);
        if each {
            println!("mixed {} {:016x}", i, h);
        }
    }
    done("mixed", h);
    // Close to 0 and far from it, down to the least exponents, and powers of 2 among them.
    h = 0;
    for i in 0..2000u64 {
        let b = 1 + next(&mut state) % if i % 4 == 0 { 1 } else { 150 };
        let r = next(&mut state);
        let rational = which % 14 >= 7;
        let e = if i % 100 == 0 && !rational { place(which, b, 1073741700 + r % 100, 1073741800) } else { place(which, b, r, if i % 5 == 0 { 30000 } else { 600 }) };
        let n = digits(&mut state, b);
        let d = if i % 3 == 0 { small(1) } else { small(1 + 2 * (i % 9)) };
        let u = turn(&mut state, i);
        let c = small(1 + next(&mut state) % 5);
        let f = if i % 100 == 0 { 0 } else { (next(&mut state) % 1200) as i64 - 600 };
        let a = point(&n, &d, e, i % 2 == 0, &c, f, i % 4 < 2);
        h = hash_of(h, which, &a, u, 1 + next(&mut state) % 150);
        if each {
            println!("tiny {} {:016x}", i, h);
        }
    }
    done("tiny", h);
    // Next to numbers with a special angle: `k 2^s ± 1`, and next to those where the way changes, `√½`, `√2`, `√3` and `√⅓`.
    h = 0;
    for i in 0..3000u64 {
        let s = 1 + next(&mut state) % 400;
        let k = 1 + next(&mut state) % 4;
        let root = i % 5 == 4;
        let n = if root { (small(k) << (2 * s)).floor_sqrt() } else { small(k) << s };
        let n = if i % 3 == 0 { n + small(1) } else if i % 3 == 1 || root { n } else { n - small(1) };
        let e = -(s as i64) + place(which, 1, next(&mut state), 3);
        let u = turn(&mut state, i);
        // for `atan2`: `y` next to `x`
        let y = (&n << 70u64) + small(next(&mut state) % 3);
        let mut a = point(&n, &small(1), e, i % 4 < 2, &one, 0, i % 8 < 4);
        a.y = float_of(&y, e - 70, i % 8 < 4);
        a.r = rational_of(&y, &small(1), e - 70, i % 8 < 4);
        h = hash_of(h, which, &a, u, 1 + next(&mut state) % 250);
        if each {
            println!("near {} {:016x}", i, h);
        }
    }
    done("near", h);
    // Long results.
    h = 0;
    for i in 0..48u64 {
        let prec = 400 + next(&mut state) % if i % 6 == 0 { 20000 } else { 4000 };
        let b = if i % 3 == 0 { 53 } else { prec };
        let e = place(which, b, next(&mut state), 12);
        let n = digits(&mut state, b);
        let d = digits(&mut state, 1 + i);
        let u = turn(&mut state, i);
        let c = digits(&mut state, b);
        let a = point(&n, &d, e + 1 + i as i64, i % 2 == 0, &c, -(b as i64), i % 4 < 2);
        h = hash_of(h, which, &a, u, prec);
        if each {
            println!("long {} {:016x}", i, h);
        }
    }
    // The special angles, at a high precision.
    for k in 0..12u64 {
        let a = point(&one, &one, k as i64 / 4 - 1, k % 2 == 0, &one, 0, k % 4 < 2);
        h = hash_of(h, which, &a, 7 + k, 3000 + k);
        if each {
            println!("long {} {:016x}", 48 + k, h);
        }
    }
    done("long", h);
}

fn times(which: usize) {
    let mut checksum: u64 = 0;
    println!("{:>8} {:>12} {:>12} {:>12} {:>12} {:>12}", "bits", "long", "short", "small", "steep", "special");
    let all: [u64; 14] = [53, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768, 65536, 262144, 1048576];
    let few = std::env::args().any(|a| a == "few");
    for &w in all.iter() {
        if few && w > 70000 {
            continue;
        }
        print!("{:>8}", w);
        for shape in 0..5u64 {
            let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
            let b = if shape == 0 { w } else { 53 };
            let n = digits(&mut state, b);
            let d = digits(&mut state, b);
            // about 0.36 (or 2.8), the same, close to 0 (or large), close to 1, and 1/2 (or 1, or 2)
            let up = which % 7 == 4 || which % 7 == 5;
            let e = match shape { 2 => -20, 3 => 0, _ => -1 };
            let n = if shape == 3 { (small(1) << b) - small(12345) } else if shape == 4 { small(1) << (b - if which % 7 < 2 { 0 } else { 1 }) } else { n };
            let e = if shape == 4 && which % 7 < 2 { 0 } else if shape == 4 { 0 } else { e };
            let x = float_of(&n, e - b as i64, false);
            let q = rational_of(&n, &(&d << 0u64), e, false);
            let x = if up { float_of(&n, if shape == 4 { 2 } else { 2 - e } - b as i64, false) } else { x };
            let q = if up { rational_of(&d, &n, 1 - e, false) } else { q };
            let y = float_of(&d, -(b as i64), false);
            let r = rational_of(&d, &small(3), -(b as i64), false);
            let a = Point { x, q, y, r };
            let rounds = core::cmp::max(1, 5000000 / (w * 40 + 1000));
            let mut best = f64::MAX;
            for _ in 0..if w > 200000 { 1 } else { 3 } {
                let start = Instant::now();
                for _ in 0..rounds {
                    let o = rounded(which, &a, 360, w, 4).1;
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
