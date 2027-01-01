// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! The arithmetic-geometric mean of floats: hashes `agm_prec_round_ref_ref` in five rounding modes, for comparison with other
//! libraries: special values, mixed random numbers, equal and nearly equal ones, numbers far apart, and long results. With the
//! argument `time` it times `agm_prec_ref_ref` too, in microseconds, best of three: on numbers in `[1/2, 1)` of the result's
//! precision, on 53-bit ones, and with the second smaller by `2^-1000`.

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

fn rounded(x: &Float, y: &Float, prec: u64, mode: u64) -> (Float, Ordering) {
    let prec = if prec == 0 { 1 } else { prec };
    match mode {
        0 => x.agm_prec_round_ref_ref(y, prec, RoundingMode::Floor),
        1 => x.agm_prec_round_ref_ref(y, prec, RoundingMode::Ceiling),
        2 => x.agm_prec_round_ref_ref(y, prec, RoundingMode::Down),
        3 => x.agm_prec_round_ref_ref(y, prec, RoundingMode::Up),
        _ => x.agm_prec_ref_ref(y, prec),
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

// Adds the AGM in five modes to a hash.
fn hash_of(h: u64, x: &Float, y: &Float, prec: u64) -> u64 {
    let mut h = h;
    for m in 0..5u64 {
        let (z, o) = rounded(x, y, prec, m);
        h = mix(h, match o {
            Ordering::Less => 1,
            Ordering::Equal => 2,
            Ordering::Greater => 3,
        });
        h = float_code(h, &z);
    }
    h
}

// A random positive float with an exponent from `e - spread + 1` to `e`.
fn some_float(state: &mut u64, max_bits: u64, e: i64, spread: u64) -> Float {
    let bits = 1 + next(state) % max_bits;
    let e = e - (next(state) % spread) as i64;
    random(state, bits, e - bits as i64, false)
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut h: u64 = 0;
    let mut all = specials();
    all.push(build(vec![3], 2, -1, false));
    all.push(build(vec![3], 2, -1, true));
    for x in all.iter() {
        for y in all.iter() {
            h = hash_of(h, x, y, 1);
            h = hash_of(h, x, y, 100);
        }
    }
    println!("specials {:016x}", h);
    // Positive numbers whose exponents differ by up to 100, and now and then negative ones.
    h = 0;
    for _ in 0..20000 {
        let x = some_float(&mut state, 300, 40, 200);
        let mut y = some_float(&mut state, 300, 40, 200);
        if next(&mut state) % 50 == 0 {
            y = -y;
        }
        h = hash_of(h, &x, &y, 1 + next(&mut state) % 300);
    }
    println!("mixed {:016x}", h);
    // Equal values, of the same or of other precisions, and neighbors.
    h = 0;
    for i in 0..3000u64 {
        let x = some_float(&mut state, 200, 10, 20);
        let p = x.get_prec().unwrap();
        let y = if i % 3 == 0 {
            x.clone()
        } else if i % 3 == 1 {
            Float::from_float_prec_round_ref(&x, p + 1 + next(&mut state) % 100, RoundingMode::Nearest).0
        } else {
            Float::from_float_prec_round_ref(&x, p + 1 + next(&mut state) % 100, RoundingMode::Nearest).0 + build(vec![1], 1, -(400 + (next(&mut state) % 100) as i64), false)
        };
        h = hash_of(h, &x, &y, 1 + next(&mut state) % 300);
    }
    println!("equal {:016x}", h);
    // Far apart: exponents that differ by up to 2^31, and by up to 5000.
    h = 0;
    for i in 0..3000u64 {
        let x = some_float(&mut state, 200, if i % 2 == 0 { 1073741823 } else { 100 }, 10);
        let gap = if i % 3 == 0 { next(&mut state) % 2147483640 } else { next(&mut state) % 5000 };
        let top = if i % 2 == 0 { 1073741823 } else { 100 };
        let low = core::cmp::max(top - gap as i64, -1073741823);
        let y = some_float(&mut state, 200, low, 1);
        h = hash_of(h, &x, &y, 1 + next(&mut state) % 300);
    }
    println!("far {:016x}", h);
    // Longer results.
    h = 0;
    for i in 0..300u64 {
        let prec = 300 + next(&mut state) % if i % 3 == 0 { 30000 } else { 8000 };
        let x = some_float(&mut state, if i % 2 == 0 { 64 } else { prec + 500 }, 5, 20);
        let y = some_float(&mut state, if i % 2 == 0 { 64 } else { prec + 500 }, 5, if i % 5 == 0 { 3000 } else { 20 });
        h = hash_of(h, &x, &y, prec);
    }
    println!("long {:016x}", h);
    if std::env::args().count() > 1 {
        times();
    }
}

// A number in `[1/2, 1)` with `q` pseudorandom bits, times `2^-far`.
fn sample(q: u64, seed: u64, far: i64) -> Float {
    let n = ((q + 63) / 64) as usize;
    let mut state = seed;
    let mut v: Vec<u64> = Vec::with_capacity(n);
    for _ in 0..n {
        v.push(next(&mut state));
    }
    v[n - 1] |= 1 << 63;
    let cut = n as u64 * 64 - q;
    v[0] = v[0] >> cut << cut;
    build(v, q, -(64 * n as i64) - far, false)
}

fn times() {
    println!("{:>8} {:>12} {:>12} {:>12}", "bits", "long", "short", "far");
    let all: Vec<u64> = vec![53, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 65536, 262144];
    let mut checksum: u64 = 0;
    for &w in all.iter() {
        let mut best = [f64::MAX; 3];
        for which in 0..3 {
            let q = if which == 1 { 53 } else { w };
            let far = if which == 2 { 1000 } else { 0 };
            let x = sample(q, 0x9e37_79b9_7f4a_7c15, 0);
            let y = sample(q, 0x1234_5678_9abc_def1, far);
            let rounds = core::cmp::max(1, 300000 / (w * 40 + 4000));
            for _ in 0..3 {
                let start = Instant::now();
                for _ in 0..rounds {
                    checksum = checksum.wrapping_add(match rounded(&x, &y, w, 4).1 {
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
        println!("{:>8} {:>12.2} {:>12.2} {:>12.2}", w, best[0] / 1000.0, best[1] / 1000.0, best[2] / 1000.0);
    }
    println!("checksum {}", checksum);
}
