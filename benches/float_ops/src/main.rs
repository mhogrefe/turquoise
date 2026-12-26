// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `Float` addition, multiplication, squaring and division side by side, ns to the nearest,
//! best of five. Only the exponent and one limb of each result are read while timing; every
//! result is hashed beforehand, off the clock.

use base::rounding::RoundingMode;
use core::cmp::Ordering;
use float::Float;
use natural::Natural;
use std::time::Instant;

fn from_limbs(xs: Vec<u64>) -> Natural {
    Natural::from_owned_limbs_asc(xs)
}

fn from_natural_round(n: Natural, prec: u64) -> (Float, Ordering) {
    if prec == 0 {
        panic!("precision 0");
    }
    Float::from_natural_prec_round(n, prec, RoundingMode::Nearest)
}

fn nan() -> Float {
    Float::nan()
}

fn infinity() -> Float {
    Float::infinity()
}

fn negative_infinity() -> Float {
    Float::negative_infinity()
}

fn zero() -> Float {
    Float::zero()
}

fn negative_zero() -> Float {
    Float::negative_zero()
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
            let limbs = significand.to_limbs_asc();
            for &l in limbs.iter() {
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

// `n` random limbs with the top bit set.
fn random_limbs(state: &mut u64, n: usize) -> Vec<u64> {
    let mut xs = Vec::with_capacity(n);
    for _ in 0..n {
        xs.push(next(state));
    }
    xs[n - 1] |= 1u64 << 63;
    xs
}

// The float nearest the limbs' value at `prec` bits, times `2^shift`, negated if asked.
fn build(limbs: &Vec<u64>, prec: u64, shift: i64, negative: bool) -> Float {
    let (x, _) = from_natural_round(from_limbs(limbs.clone()), prec);
    let x = x << shift;
    if negative { -x } else { x }
}

fn order_code(o: Ordering) -> u64 {
    match o {
        Ordering::Less => 1,
        Ordering::Equal => 2,
        Ordering::Greater => 3,
    }
}

fn mix(h: u64, x: u64) -> u64 {
    h.wrapping_mul(0x100000001b3).wrapping_add(x)
}

// A cheap reading of a result: its exponent and lowest limb.
fn light_code(h: u64, x: &Float) -> u64 {
    match x {
        Float::Finite { exponent, significand, .. } => {
            let l = match significand {
                Natural::Small(x) => *x,
                Natural::Large { limbs, .. } => limbs[0],
            };
            mix(mix(h, *exponent as u64), l)
        }
        _ => mix(h, 1),
    }
}

// Operation `which` of the table, to the nearest. `add`, `sub`: two floats of one exponent; `gap`: the
// second smaller by half the width; `mul`, `square`, `div`: to the operands' precision, `half` to
// half of it and `double` to twice it; `word`: by a float of one limb.
fn apply(which: usize, a: &Float, b: &Float, c: &Float, g: &Float, w: &Float, prec: u64) -> (Float, Ordering) {
    if prec < 2 {
        panic!("precision too small");
    }
    let m = RoundingMode::Nearest;
    match which {
        0 => a.add_prec_round_ref_ref(b, prec, m),
        1 => a.add_prec_round_ref_ref(c, prec, m),
        2 => a.add_prec_round_ref_ref(g, prec, m),
        3 => a.mul_prec_round_ref_ref(b, prec, m),
        4 => a.mul_prec_round_ref_ref(b, prec / 2, m),
        5 => a.mul_prec_round_ref_ref(w, prec, m),
        6 => a.square_prec_round_ref(prec, m),
        7 => a.square_prec_round_ref(prec / 2, m),
        8 => a.div_prec_round_ref_ref(b, prec, m),
        9 => a.div_prec_round_ref_ref(b, prec / 2, m),
        10 => a.div_prec_round_ref_ref(w, prec, m),
        _ => a.div_prec_round_ref_ref(b, 2 * prec, m),
    }
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let lengths: Vec<usize> = vec![1, 2, 4, 8, 16, 32, 64, 256];
    let mut checksum: u64 = 0;
    println!("limbs, then ns: add sub gap | mul mhalf mword | square sqhalf | div dhalf dword ddouble");
    for &n in lengths.iter() {
        let count = 64;
        let prec = 64 * n as u64;
        let mut a: Vec<Float> = Vec::with_capacity(count);
        let mut b: Vec<Float> = Vec::with_capacity(count);
        let mut c: Vec<Float> = Vec::with_capacity(count);
        let mut g: Vec<Float> = Vec::with_capacity(count);
        let mut w: Vec<Float> = Vec::with_capacity(count);
        for _ in 0..count {
            let x = random_limbs(&mut state, n);
            let y = random_limbs(&mut state, n);
            let z = random_limbs(&mut state, 1);
            a.push(build(&x, prec, 0, false));
            b.push(build(&y, prec, 0, false));
            c.push(build(&y, prec, 0, true));
            g.push(build(&y, prec, -(32 * n as i64), false));
            w.push(build(&z, 64, 0, false));
        }
        let mut hash: u64 = 0;
        for which in 0..12 {
            for i in 0..count {
                let (r, o) = apply(which, &a[i], &b[i], &c[i], &g[i], &w[i], prec);
                hash = float_code(hash, &r);
                hash = mix(hash, order_code(o));
            }
        }
        let rounds = core::cmp::max(1024, (1usize << 23) / (n * n + 16));
        let mut best = [f64::MAX; 12];
        for _ in 0..5 {
            for which in 0..12 {
                let start = Instant::now();
                for round in 0..rounds {
                    let i = round % count;
                    let (r, _) = apply(which, &a[i], &b[i], &c[i], &g[i], &w[i], prec);
                    checksum = light_code(checksum, &r);
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best[which] {
                    best[which] = ns;
                }
            }
        }
        println!("turq {:>4} {:>9.1} {:>9.1} {:>9.1} {:>9.1} {:>9.1} {:>9.1} {:>9.1} {:>9.1} {:>9.1} {:>9.1} {:>9.1} {:>9.1}", n,
            best[0], best[1], best[2], best[3], best[4], best[5], best[6], best[7], best[8], best[9], best[10], best[11]);
        println!("turq {:>4} hash {:016x}", n, hash);
    }
    println!("checksum {:016x}", checksum);
}
