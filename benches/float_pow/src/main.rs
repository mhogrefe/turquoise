// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Powers `x^y` of floats, rationals and words, with exponents of each of those kinds and whole ones: hashes the `prec_round`
//! forms in five rounding modes, for comparison with other libraries: special values, short operands, powers that are exact or next to
//! exact ones, bases next to 1, results next to 1, results out of the range, and long results. Arguments name the functions to run.
//! `time` before them times them instead, in microseconds, best of three, and `each` prints a hash for each pair of operands.

use base::rounding::RoundingMode;
use core::cmp::Ordering;
use float::Float;
use integer::Integer;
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

const NAMES: [&str; 11] = ["pow", "powr", "pow_integer", "pow_rational", "pow_u", "pow_s", "unsigned_pow_unsigned", "unsigned_pow", "unsigned_pow_rational", "rational_pow_rational", "rational_pow"];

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

/// The low digits of `n · 2^e`, at most `most` bits of them.
fn word_of(n: &Natural, e: i64, most: u64) -> u64 {
    let xs = n.to_limbs_asc();
    let low = if xs.len() == 0 { 0 } else { xs[0] };
    let low = if e > 0 && e < 64 { low << (e as u64) } else { low };
    if most < 64 { low % (1u64 << most) } else { low }
}

/// Which functions take a float, a rational and a word as the base.
fn base_kind(which: usize) -> u64 {
    if which < 6 || which > 10 { 0 } else if which < 9 { 1 } else { 2 }
}

/// 0 for a float as the exponent, 1 for a whole number, 2 for a rational, 3 for a word and 4 for a word with a sign.
fn exponent_kind(which: usize) -> u64 {
    match which {
        0 | 1 | 7 | 10 => 0,
        2 => 1,
        3 | 8 | 9 => 2,
        4 | 6 => 3,
        _ => 4,
    }
}

/// `(±xn/xd · 2^xe)^(±yn/yd · 2^ye)` in five modes. The denominators are only for rationals; whole exponents and words leave out what
/// they can't hold.
fn hash_pair(h: u64, which: usize, xn: &Natural, xd: &Natural, xe: i64, xs: bool, yn: &Natural, yd: &Natural, ye: i64, ys: bool, prec: u64) -> u64 {
    let x = float_of(xn, xe, xs);
    let y = float_of(yn, ye, ys);
    let xq = rational_of(xn, xd, xe, xs);
    let yq = rational_of(yn, yd, ye, ys);
    let yz = if ye > 0 && ye < 3000 { yn.clone() << (ye as u64) } else { yn.clone() };
    let yz = if ys { -Integer::from(yz) } else { Integer::from(yz) };
    let u = word_of(xn, xe, 64);
    let v = word_of(yn, ye, 63);
    hash_of(h, which, &x, &xq, u, &y, &yq, &yz, v, ys, prec)
}

fn hash_of(h: u64, which: usize, x: &Float, xq: &Rational, u: u64, y: &Float, yq: &Rational, yz: &Integer, v: u64, ys: bool, prec: u64) -> u64 {
    let mut h = h;
    for m in 0..5u64 {
        let (z, o) = rounded(which, x, xq, u, y, yq, yz, v, ys, prec, m);
        h = mix(h, match o {
            Ordering::Less => 1,
            Ordering::Equal => 2,
            Ordering::Greater => 3,
        });
        h = float_code(h, &z);
    }
    h
}

fn rounded(which: usize, x: &Float, xq: &Rational, u: u64, y: &Float, yq: &Rational, yz: &Integer, v: u64, ys: bool, prec: u64, mode: u64) -> (Float, Ordering) {
    let prec = if prec == 0 { 1 } else { prec };
    let mode = match mode {
        0 => RoundingMode::Floor,
        1 => RoundingMode::Ceiling,
        2 => RoundingMode::Down,
        3 => RoundingMode::Up,
        _ => RoundingMode::Nearest,
    };
    let v = v % (1u64 << 63);
    match which {
        0 => x.pow_prec_round_ref_ref(y, prec, mode),
        1 => x.powr_prec_round_ref_ref(y, prec, mode),
        2 => x.pow_integer_prec_round_ref_ref(yz, prec, mode),
        3 => x.pow_rational_prec_round_ref_ref(yq, prec, mode),
        4 => x.pow_u_prec_round_ref(v, prec, mode),
        5 => x.pow_s_prec_round_ref(if ys { -(v as i64) } else { v as i64 }, prec, mode),
        6 => Float::unsigned_pow_unsigned_prec_round(u, v, prec, mode),
        7 => Float::unsigned_pow_prec_round_ref(u, y, prec, mode),
        8 => Float::unsigned_pow_rational_prec_round_ref(u, yq, prec, mode),
        9 => Float::rational_pow_rational_prec_round_ref(xq, yq, prec, mode),
        _ => Float::rational_pow_prec_round_ref_ref(xq, y, prec, mode),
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

fn hashes(which: usize, each: bool, seed: u64) {
    let mut state: u64 = seed;
    let one = small(1);
    // Special values with special ones and with short ones; and 0 of the kinds that have no special values.
    let mut h: u64 = 0;
    let short: [u64; 9] = [0, 1, 2, 3, 4, 5, 6, 12, 1000003];
    for i in 0..41u64 {
        for j in 0..41u64 {
            let (x, xq, u) = if i < 5 {
                (special(i), Rational::from_naturals(small(0), small(1)), 0)
            } else {
                let n = small(short[((i - 5) / 4) as usize]);
                let e = if i % 2 == 0 { -1 } else { 0 };
                (float_of(&n, e, i % 4 < 2), rational_of(&n, &one, e, i % 4 < 2), short[((i - 5) / 4) as usize])
            };
            let k = if j < 5 { 0 } else { short[((j - 5) / 4) as usize] };
            let e = if j % 2 == 0 { -1 } else { 0 };
            let y = if j < 5 { special(j) } else { float_of(&small(k), e, j % 4 < 2) };
            let yq = rational_of(&small(k), &one, e, j % 4 < 2);
            let yz = if j % 4 < 2 { -Integer::from(small(k)) } else { Integer::from(small(k)) };
            if k < 1000 || i % 3 == 0 {
                for prec in [1u64, 2, 53].iter() {
                    h = hash_of(h, which, &x, &xq, u, &y, &yq, &yz, k, j % 4 < 2, *prec);
                }
                if each {
                    println!("specials {} {} {:016x}", i, j, h);
                }
            }
        }
    }
    done("specials", h);
    // Short bases and exponents.
    h = 0;
    for m in 1..18u64 {
        for i in 0..240u64 {
            let r = next(&mut state);
            let (xe, ye) = ((r % 9) as i64 - 6, (r / 16 % 8) as i64 - 5);
            let (xd, yd) = (small(1 + r / 1024 % 12), small(1 + r / 65536 % 6));
            h = hash_pair(h, which, &small(m), &xd, xe, i % 2 == 1, &small(1 + i % 20), &yd, ye, i % 4 > 1, 1 + next(&mut state) % 120);
            if each {
                println!("short {} {} {:016x}", m, i, h);
            }
        }
    }
    done("short", h);
    // Powers of short numbers to exponents that take their roots, and neighbours of those powers.
    h = 0;
    for i in 0..5000u64 {
        let root = 1 + next(&mut state) % if i % 2 == 0 { 40 } else { 100000 };
        let twos = next(&mut state) % 5;
        let k = 1u64 << twos;
        let k = if i % 3 == 0 { 1 + next(&mut state) % 9 } else { k };
        let mut n = small(1);
        let mut d = small(1);
        let under = 1 + next(&mut state) % 7;
        for _ in 0..k {
            n = n * small(root);
            d = d * small(under);
        }
        let n = if i % 5 == 0 { (n << 90) + small(1) } else { n };
        let e = (next(&mut state) % 7) as i64 - 3;
        let e = if i % 5 == 0 { -90 } else { e * k as i64 };
        let top = small(1 + next(&mut state) % 8);
        let (yd, ye) = if i % 3 == 0 { (small(k), 0) } else { (small(1), -(twos as i64)) };
        h = hash_pair(h, which, &n, &d, e, i % 11 == 0, &top, &yd, ye, i % 4 == 1, 1 + next(&mut state) % 150);
        if each {
            println!("roots {} {:016x}", i, h);
        }
    }
    done("roots", h);
    // Of all sizes.
    h = 0;
    for i in 0..6000u64 {
        let xb = 1 + next(&mut state) % 200;
        let yb = 1 + next(&mut state) % if exponent_kind(which) == 0 || exponent_kind(which) == 2 { 200 } else { 12 };
        let xe = (next(&mut state) % 40) as i64 - 20 - xb as i64;
        let ye = if i % 2 == 0 { 6 - (next(&mut state) % 12) as i64 } else { 10 - (next(&mut state) % 150) as i64 } - yb as i64;
        let (xn, xd) = (digits(&mut state, xb), digits(&mut state, 1 + i % 60));
        let (yn, yd) = (digits(&mut state, yb), digits(&mut state, 1 + i % 50));
        h = hash_pair(h, which, &xn, &xd, xe, i % 16 == 0, &yn, &yd, ye, i % 3 == 0, 1 + next(&mut state) % 300);
        if each {
            println!("mixed {} {:016x}", i, h);
        }
    }
    done("mixed", h);
    // Bases next to 1, with exponents of many sizes.
    h = 0;
    for i in 0..3000u64 {
        let j = 1 + next(&mut state) % if i % 3 == 0 { 20 } else { 300 };
        let m = next(&mut state) >> (next(&mut state) % 64);
        let long = j + 64;
        let n = if i % 2 == 0 { (small(1) << long) + small(m) } else { (small(1) << long) - small(m) };
        let yb = 1 + next(&mut state) % 62;
        let ye = if i % 4 < 2 { 0 } else { (next(&mut state) % (j + 40)) as i64 - 30 - yb as i64 };
        let (yn, yd) = (digits(&mut state, yb), small(1 + i % 5));
        h = hash_pair(h, which, &n, &small(1), -(long as i64), i % 7 == 0, &yn, &yd, ye, i % 5 < 2, 1 + next(&mut state) % 250);
        if each {
            println!("near {} {:016x}", i, h);
        }
    }
    done("near", h);
    // Bases of all exponents, and exponents that take results to the ends of the range and beyond, and next to 1.
    h = 0;
    for i in 0..3000u64 {
        let xb = 1 + next(&mut state) % 100;
        let yb = 1 + next(&mut state) % if i % 2 == 0 { 62 } else { 30 };
        let xe = match i % 5 {
            0 => 1073741823 - (i / 1000) as i64,
            1 => (i / 1000) as i64 - 1073741822,
            2 => (next(&mut state) % 2000000000) as i64 - 1000000000,
            _ => (next(&mut state) % 40) as i64 - 20,
        } - xb as i64;
        let ye = match i % 3 {
            0 => 0,
            1 => 30 - (next(&mut state) % 60) as i64 - yb as i64,
            _ => (next(&mut state) % if i % 2 == 0 { 1000000000 } else { 400 }) as i64 * -1 - yb as i64,
        };
        let (xn, yn) = (digits(&mut state, xb), digits(&mut state, yb));
        h = hash_pair(h, which, &xn, &small(1 + i % 9), xe, i % 6 == 0, &yn, &small(1 + i % 4), ye, i % 7 < 3, 1 + next(&mut state) % 120);
        if each {
            println!("far {} {:016x}", i, h);
        }
    }
    done("far", h);
    // Precisions at which a whole power starts to be a float, or to be next to one.
    h = 0;
    for k in 1..40u64 {
        for m in [3u64, 5, 7, 11, 255, 257].iter() {
            let bits = 64 - (*m).leading_zeros() as u64;
            for off in 0..8u64 {
                let prec = if k * bits + 3 > off { k * bits + 3 - off } else { 1 };
                h = hash_pair(h, which, &small(*m), &small(1), 0, off % 2 == 0, &small(k), &small(1), 0, off % 5 == 4, prec);
                h = hash_pair(h, which, &small(*m), &small(1), 0, off % 2 == 0, &small(k), &small(1), 0, off % 5 == 4, prec / 2 + 1);
            }
        }
        if each {
            println!("whole {} {:016x}", k, h);
        }
    }
    done("whole", h);
    // Huge exponents.
    h = 0;
    for i in 0..12u64 {
        let n = if i % 3 == 0 { small(1) } else { small(1 + next(&mut state) % 1000) };
        let e = if i % 3 == 1 { -60 } else { 0 };
        let n = if i % 3 == 1 { (small(1) << 60) + n } else { n };
        let ye = if i < 8 { 100 + (next(&mut state) % 3000000) as i64 } else { 1073741700 + i as i64 };
        h = hash_pair(h, which, &n, &small(1), e, i % 2 == 0, &small(1 + next(&mut state) % 1000), &small(1), ye, i % 4 > 1, 1 + next(&mut state) % 100);
        if each {
            println!("huge {} {:016x}", i, h);
        }
    }
    done("huge", h);
    // Longer results, of long and of short operands.
    h = 0;
    for i in 0..60u64 {
        let prec = 300 + next(&mut state) % if i % 3 == 0 { 16000 } else { 4000 };
        let xb = 1 + next(&mut state) % if i % 2 == 0 { 64 } else { prec + 300 };
        let yb = 1 + next(&mut state) % if i % 4 < 2 { 40 } else { prec + 300 };
        let whole = exponent_kind(which) == 1 || exponent_kind(which) > 2;
        let yb = if whole { yb % 30 + 1 } else { yb };
        let xe = (next(&mut state) % 20) as i64 - 10 - xb as i64;
        let ye = 8 - (next(&mut state) % 20) as i64 - yb as i64;
        let (xn, xd) = (digits(&mut state, xb), digits(&mut state, 1 + i % 60));
        let (yn, yd) = (digits(&mut state, yb), digits(&mut state, 1 + i % 50));
        h = hash_pair(h, which, &xn, &xd, xe, whole && i % 2 == 0, &yn, &yd, ye, i % 3 == 0, prec);
        if each {
            println!("long {} {:016x}", i, h);
        }
    }
    done("long", h);
}

/// `n / 2^bits` in `[1/2, 1)`.
fn unit_float(state: &mut u64, bits: u64) -> Float {
    let n = digits(state, bits);
    let n = if n.clone() % small(2) == small(0) { n + small(1) } else { n };
    float_of(&n, -(bits as i64), false)
}

/// Microseconds, to the nearest. Exponents that aren't whole: operands of the result's precision (`long`), and of 53 bits (`short`),
/// both about 1; a 53-bit base about `2^20` with an exponent about `2^9` (`large`); and the square root of a short number's
/// cube (`half`). Whole ones: of a 53-bit base about 1.
fn times(which: usize) {
    let mut checksum: u64 = 0;
    let kind = exponent_kind(which);
    let whole = kind == 1 || kind > 2;
    let exponents: [u64; 5] = [3, 17, 1000, 1000003, 1000000007];
    if whole {
        println!("{:>8} {:>12} {:>12} {:>12} {:>12} {:>12}", "bits", 3, 17, 1000, 1000003, 1000000007);
    } else {
        println!("{:>8} {:>12} {:>12} {:>12} {:>12}", "bits", "long", "short", "large", "half");
    }
    let all: [u64; 11] = [53, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 65536];
    for &w in all.iter() {
        print!("{:>8}", w);
        for shape in 0..if whole { 5usize } else { 4 } {
            let (x, xq, u, y, yq, yz, v) = time_operands(w, shape, whole, exponents[shape]);
            let rounds = core::cmp::max(1, 5000000 / (w * 40 + 4000));
            let mut best = f64::MAX;
            for _ in 0..3 {
                let start = Instant::now();
                for _ in 0..rounds {
                    checksum = checksum.wrapping_add(match rounded(which, &x, &xq, u, &y, &yq, &yz, v, false, w, 4).1 {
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
    others(which);
}

fn time_operands(w: u64, shape: usize, whole: bool, k: u64) -> (Float, Rational, u64, Float, Rational, Integer, u64) {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let bits = if shape == 0 && !whole { w } else { 53 };
    let x = unit_float(&mut state, bits);
    let y = unit_float(&mut state, bits);
    let (x, y) = if whole {
        (x, float_of(&small(k), 0, false))
    } else if shape == 2 {
        (x << 20, y << 9)
    } else if shape == 3 {
        (float_of(&small(5), 0, false), float_of(&small(3), -1, false))
    } else {
        (x, y)
    };
    let d = digits(&mut state, bits);
    let xq = Rational::from_naturals(if shape == 3 { small(5) } else { digits(&mut state, bits) }, if shape == 3 { small(1) } else { d });
    let d = digits(&mut state, bits);
    let yq = if shape == 3 { Rational::from_naturals(small(3), small(2)) } else { Rational::from_naturals(digits(&mut state, bits), d) };
    let yz = Integer::from(small(k));
    (x, xq, 10, y, yq, yz, k)
}

fn others(_which: usize) {
}
