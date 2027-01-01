// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! The exponential of floats: hashes `exp_prec_round_ref` in five rounding modes, for comparison with other libraries: special
//! values, mixed random numbers, numbers at the ends of the range and beyond, short numbers next to 0, and long results. With the
//! argument `time` it times `exp_prec_ref` too, in microseconds, best of three, for numbers in `[1/2, 1)` of the result's
//! precision and of 53 bits.

use base::rounding::RoundingMode;
use core::cmp::Ordering;
use float::Float;
use natural::Natural;
use std::time::Instant;

fn build(limbs: Vec<u64>, prec: u64, shift: i64, negative: bool) -> Float {
    let prec = if prec == 0 { 1 } else { prec };
    let x = Float::from_natural_prec_round(Natural::from_owned_limbs_asc(limbs), prec, RoundingMode::Nearest).0 << shift;
    if negative { -x } else { x }
}

fn specials() -> Vec<Float> {
    vec![Float::nan(), Float::infinity(), Float::negative_infinity(), Float::zero(), Float::negative_zero()]
}

fn rounded(x: &Float, prec: u64, mode: u64) -> (Float, Ordering) {
    let prec = if prec == 0 { 1 } else { prec };
    match mode {
        0 => x.exp_prec_round_ref(prec, RoundingMode::Floor),
        1 => x.exp_prec_round_ref(prec, RoundingMode::Ceiling),
        2 => x.exp_prec_round_ref(prec, RoundingMode::Down),
        3 => x.exp_prec_round_ref(prec, RoundingMode::Up),
        _ => x.exp_prec_ref(prec),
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

// The first 64 bits after the point of `(2^30 − 1) ln 2`, whose integer part is 744261117, and of `ln 2`.
const END_FRACTION: u64 = 4828358473289397050;
const LN_2_FRACTION: u64 = 12786308645202655659;

fn next(state: &mut u64) -> u64 {
    // xorshift64
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

// `±m · 2^shift`, for a random `m` of `bits` bits, half of the time with zeros at the end.
fn random(state: &mut u64, bits: u64, shift: i64, negative: bool) -> Float {
    let n = ((bits + 63) / 64) as usize;
    let mut xs = Vec::with_capacity(n);
    for _ in 0..n {
        xs.push(next(state));
    }
    if bits % 64 != 0 {
        xs[n - 1] &= (1u64 << (bits % 64)) - 1;
    }
    xs[n - 1] |= 1u64 << ((bits + 63) % 64);
    if next(state) % 2 == 0 {
        let zeros = (next(state) % bits) as usize;
        for i in 0..zeros / 64 {
            xs[i] = 0;
        }
        if zeros % 64 != 0 && zeros / 64 < n - 1 {
            xs[zeros / 64] &= !((1u64 << (zeros % 64)) - 1);
        }
    }
    build(xs, bits, shift, negative)
}

fn mix(h: u64, x: u64) -> u64 {
    h.wrapping_mul(0x100000001b3).wrapping_add(x)
}

// Adds the exponential in five modes to a hash.
fn hash_of(h: u64, x: &Float, prec: u64) -> u64 {
    let mut h = h;
    for m in 0..5u64 {
        let (y, o) = rounded(x, prec, m);
        h = mix(h, match o {
            Ordering::Less => 1,
            Ordering::Equal => 2,
            Ordering::Greater => 3,
        });
        h = float_code(h, &y);
    }
    h
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut h: u64 = 0;
    for x in specials().iter() {
        h = hash_of(h, x, 1);
        h = hash_of(h, x, 100);
    }
    println!("specials {:016x}", h);
    // `|x|` from 2^-400 to 2^30.
    h = 0;
    for _ in 0..20000 {
        let bits = 1 + next(&mut state) % 300;
        let e = 30 - (next(&mut state) % if next(&mut state) % 4 == 0 { 430 } else { 60 }) as i64;
        let negative = next(&mut state) % 2 == 0;
        let x = random(&mut state, bits, e - bits as i64, negative);
        h = hash_of(h, &x, 1 + next(&mut state) % 300);
    }
    println!("mixed {:016x}", h);
    // Close to the ends of the range, `(2^30 − 1) ln 2`, `−2^30 ln 2` and `−(2^30 + 1) ln 2`: within 2, and within 2^-40.
    h = 0;
    for i in 0..6000u64 {
        let far = i % 2 == 0;
        let turns = (i / 2) % 3;
        let mut part = END_FRACTION;
        for _ in 0..turns {
            part = part.wrapping_add(LN_2_FRACTION);
        }
        let near = next(&mut state) >> if far { 1 } else { 42 };
        let part = if (i / 6) % 2 == 0 { part.wrapping_add(near) } else { part.wrapping_sub(near) };
        let whole = if far { 744261116 + next(&mut state) % 3 } else if turns == 2 { 744261118 } else { 744261117 };
        let x = build(vec![part, whole], 94, -64, i % 12 >= 6 || turns > 0);
        h = hash_of(h, &x, 1 + next(&mut state) % 200);
    }
    println!("ends {:016x}", h);
    // Beyond the range, and the exponents of floats that are farthest from 0.
    h = 0;
    for i in 0..400u64 {
        let bits = 1 + next(&mut state) % 100;
        let e = if i < 100 { 29 + (i / 25) as i64 } else if i < 200 { 1073741823 - (i / 50) as i64 } else { (i / 50) as i64 - 1073741827 + 8 };
        let x = random(&mut state, bits, e - bits as i64, i % 2 == 0);
        h = hash_of(h, &x, 1 + next(&mut state) % 200);
    }
    println!("beyond {:016x}", h);
    // Short numbers next to 0, at precisions where the result is next to a float or a tie.
    h = 0;
    for j in 1..200u64 {
        for d in 0..9u64 {
            for k in 0..4u64 {
                let x = build(vec![1 + 2 * (k / 2)], 2, -(j as i64), k % 2 == 1);
                if j + d >= 5 {
                    h = hash_of(h, &x, j + d - 4);
                }
                if 2 * j + d >= 5 {
                    h = hash_of(h, &x, 2 * j + d - 4);
                }
            }
        }
    }
    println!("tiny {:016x}", h);
    // Longer results, of long and of short numbers.
    h = 0;
    for i in 0..300u64 {
        let prec = 300 + next(&mut state) % if i % 3 == 0 { 40000 } else { 12000 };
        let bits = 1 + next(&mut state) % if i % 2 == 0 { 64 } else { prec + 500 };
        let e = 12 - (next(&mut state) % 40) as i64;
        let x = random(&mut state, bits, e - bits as i64, i % 4 >= 2);
        h = hash_of(h, &x, prec);
    }
    println!("long {:016x}", h);
    if std::env::args().count() > 1 {
        times();
    }
}

fn times() {
    println!("{:>8} {:>12} {:>12}", "bits", "long", "short");
    let all: Vec<u64> = vec![53, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 65536, 262144, 1048576];
    let mut checksum: u64 = 0;
    for &w in all.iter() {
        let mut best = [f64::MAX; 2];
        for which in 0..2 {
            let q = if which == 0 { w } else { 53 };
            let n = ((q + 63) / 64) as usize;
            let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
            let mut v: Vec<u64> = Vec::with_capacity(n);
            for _ in 0..n {
                v.push(next(&mut state));
            }
            v[n - 1] |= 1 << 63;
            let cut = n as u64 * 64 - q;
            v[0] = v[0] >> cut << cut;
            let x = build(v, q, -(64 * n as i64), false);
            let rounds = core::cmp::max(1, 40000000 / (w * 40 + 4000));
            for _ in 0..3 {
                let start = Instant::now();
                for _ in 0..rounds {
                    checksum = checksum.wrapping_add(match rounded(&x, w, 4).1 {
                        Ordering::Less => 1,
                        _ => 2,
                    });
                }
                let t = start.elapsed().as_nanos() as f64 / rounds as f64;
                if t < best[which] {
                    best[which] = t;
                }
            }
        }
        println!("{:>8} {:>12.2} {:>12.2}", w, best[0] / 1000.0, best[1] / 1000.0);
    }
    println!("checksum {}", checksum);
}
