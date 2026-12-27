// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Compares `Float`s with naturals, integers, rationals and primitive numbers, by absolute value,
//! and in the total order: hashes the results over sets that hold equal and neighboring values, then
//! times some of them on floats of `n` limbs.

use base::rounding::RoundingMode;
use core::cmp::Ordering;
use float::Float;
use integer::Integer;
use natural::Natural;
use rational::Rational;
use std::time::Instant;

fn from_limbs(xs: Vec<u64>) -> Natural {
    Natural::from_owned_limbs_asc(xs)
}

fn nan() -> Float { Float::nan() }
fn infinity() -> Float { Float::infinity() }
fn negative_infinity() -> Float { Float::negative_infinity() }
fn zero() -> Float { Float::zero() }
fn negative_zero() -> Float { Float::negative_zero() }

// `±n / 2^k`, with `n` rounded to `prec` bits.
fn build(n: Natural, prec: u64, k: u64, negative: bool) -> Float {
    if prec == 0 {
        panic!("precision 0");
    }
    let x = Float::from_natural_prec_round(n, prec, RoundingMode::Nearest).0 >> k;
    if negative { -x } else { x }
}

fn double(x: f64) -> Float { Float::from_f64(x) }

fn whole(negative: bool, n: Natural) -> Integer { Integer::from_sign_and_abs(!negative, n) }

fn ratio(negative: bool, n: Natural, d: Natural) -> Rational {
    if d == Natural::from(0u64) {
        panic!("denominator 0");
    }
    let q = Rational::from_naturals(n, d);
    if negative { -q } else { q }
}

fn cmp_abs(x: &Float, y: &Float) -> Option<Ordering> { x.partial_cmp_abs(y) }
fn total(x: &Float, y: &Float) -> Ordering { x.total_cmp(y) }
fn cmp_natural(x: &Float, y: &Natural) -> Option<Ordering> { x.partial_cmp_natural(y) }
fn cmp_integer(x: &Float, y: &Integer) -> Option<Ordering> { x.partial_cmp_integer(y) }
fn cmp_rational(x: &Float, y: &Rational) -> Option<Ordering> { x.partial_cmp_rational(y) }
fn cmp_u64(x: &Float, y: u64) -> Option<Ordering> { x.partial_cmp_u64(y) }
fn cmp_i64(x: &Float, y: i64) -> Option<Ordering> { x.partial_cmp_i64(y) }
fn cmp_u128(x: &Float, y: u128) -> Option<Ordering> { x.partial_cmp_u128(y) }
fn cmp_i128(x: &Float, y: i128) -> Option<Ordering> { x.partial_cmp_i128(y) }
fn cmp_f64(x: &Float, y: f64) -> Option<Ordering> { x.partial_cmp_f64(y) }
fn cmp_f32(x: &Float, y: f32) -> Option<Ordering> { x.partial_cmp_f32(y) }

fn next(state: &mut u64) -> u64 {
    // xorshift64
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

fn random_bits(state: &mut u64, bits: u64) -> Vec<u64> {
    let n = ((bits + 63) / 64) as usize;
    let mut xs = Vec::with_capacity(n);
    for _ in 0..n {
        xs.push(next(state));
    }
    let r = bits % 64;
    if r != 0 {
        xs[n - 1] &= (1u64 << r) - 1;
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
    xs
}

fn code(o: Option<Ordering>) -> u64 {
    match o {
        None => 0,
        Some(Ordering::Less) => 1,
        Some(Ordering::Equal) => 2,
        Some(Ordering::Greater) => 3,
    }
}

fn mix(hash: &mut u64, c: u64) {
    *hash = hash.wrapping_mul(0x100000001b3).wrapping_add(c);
}

fn plain(o: Ordering) -> u64 {
    code(Some(o))
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut xs: Vec<Float> = vec![nan(), infinity(), negative_infinity(), zero(), negative_zero()];
    let mut naturals: Vec<Natural> = vec![Natural::from(0u64), Natural::from(1u64)];
    let mut integers: Vec<Integer> = vec![Integer::from(0u64)];
    let mut rationals: Vec<Rational> = vec![ratio(false, Natural::from(0u64), Natural::from(1u64))];
    let mut words: Vec<u128> = vec![0, 1, u64::MAX as u128, 1u128 << 64, u128::MAX, 1u128 << 127, (1u128 << 127) - 1, 1u128 << 63];
    let mut doubles: Vec<f64> = vec![0.0, -0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.0, -1.0, 5e-324, f64::MAX];
    for i in 0..300u64 {
        let bits = 1 + next(&mut state) % (if i % 3 == 0 { 300 } else { 130 });
        let limbs = random_bits(&mut state, bits);
        let k = if i % 2 == 0 { 0 } else { next(&mut state) % (bits + 8) };
        let negative = next(&mut state) % 2 == 1;
        let n = from_limbs(limbs.clone());
        let d = Natural::from(1u64) << k;
        // `±n / 2^k`, exactly and rounded; its neighbors, some a `1 / (3 · 2^k)` away.
        xs.push(build(n.clone(), bits + next(&mut state) % 100, k, negative));
        xs.push(build(n.clone(), 1 + next(&mut state) % bits, k, negative));
        let three = Natural::from(3u64);
        rationals.push(ratio(negative, n.clone(), d.clone()));
        rationals.push(ratio(negative, &n * &three + Natural::from(1u64), &d * &three));
        integers.push(whole(negative, n.clone()));
        naturals.push(n.clone() + Natural::from(1u64));
        naturals.push(n);
        let mut x = limbs[0] as u128;
        if limbs.len() == 2 {
            x |= (limbs[1] as u128) << 64;
        }
        if limbs.len() <= 2 {
            words.push(x);
            words.push(x.wrapping_neg());
            let y = (limbs[limbs.len() - 1] >> 11) as f64 / (1u64 << (k % 60)) as f64;
            doubles.push(if negative { -y } else { y });
            xs.push(double(y));
            xs.push(build(Natural::from(limbs[0]), 64, 0, negative));
        }
    }
    let mut h = [0u64; 11];
    let mut equal = [0u64; 11];
    for x in xs.iter() {
        for y in xs.iter() {
            let c = code(cmp_abs(x, y));
            mix(&mut h[0], c);
            equal[0] += (c == 2) as u64;
            let c = plain(total(x, y));
            mix(&mut h[1], c);
            equal[1] += (c == 2) as u64;
        }
        for y in naturals.iter() {
            let c = code(cmp_natural(x, y));
            mix(&mut h[2], c);
            equal[2] += (c == 2) as u64;
        }
        for y in integers.iter() {
            let c = code(cmp_integer(x, y));
            mix(&mut h[3], c);
            equal[3] += (c == 2) as u64;
        }
        for y in rationals.iter() {
            let c = code(cmp_rational(x, y));
            mix(&mut h[4], c);
            equal[4] += (c == 2) as u64;
        }
        for &y in words.iter() {
            let cs = [code(cmp_u64(x, y as u64)), code(cmp_i64(x, y as i64)), code(cmp_u128(x, y)), code(cmp_i128(x, y as i128))];
            for j in 0..4 {
                mix(&mut h[5 + j], cs[j]);
                equal[5 + j] += (cs[j] == 2) as u64;
            }
        }
        for &y in doubles.iter() {
            let cs = [code(cmp_f64(x, y)), code(cmp_f32(x, y as f32))];
            for j in 0..2 {
                mix(&mut h[9 + j], cs[j]);
                equal[9 + j] += (cs[j] == 2) as u64;
            }
        }
    }
    println!("sizes {} {} {} {} {} {}", xs.len(), naturals.len(), integers.len(), rationals.len(), words.len(), doubles.len());
    let names = ["abs", "total", "natural", "integer", "rational", "u64", "i64", "u128", "i128", "f64", "f32"];
    for j in 0..11 {
        println!("{:>9} equal {:>7} hash {:016x}", names[j], equal[j], h[j]);
    }
    // Timings, ns per comparison, best of three: with an equal natural, a fraction whose value has
    // the float's leading bits, a fraction of another size, an equal `u64` and an equal `f64`. Each length has two
    // lines: numbers that fill their top limb, then ones 17 bits shorter.
    let mut checksum: u64 = 0;
    println!("{:>6} {:>9} {:>9} {:>9} {:>9} {:>9} {:>9}", "limbs", "natural", "near", "far", "u64", "f64", "total");
    let lengths: Vec<usize> = vec![1, 2, 4, 16, 64, 256];
    for &n in lengths.iter() {
      for odd in [0u64, 17] {
        let count = 64;
        let bits = 64 * n as u64;
        let mut a: Vec<Float> = Vec::with_capacity(count);
        let mut ns: Vec<Natural> = Vec::with_capacity(count);
        let mut near: Vec<Rational> = Vec::with_capacity(count);
        let mut far: Vec<Rational> = Vec::with_capacity(count);
        let mut ws: Vec<u64> = Vec::with_capacity(count);
        let mut small: Vec<Float> = Vec::with_capacity(count);
        let mut ds: Vec<f64> = Vec::with_capacity(count);
        for _ in 0..count {
            let v = from_limbs(random_bits(&mut state, bits - odd));
            let d = from_limbs(random_bits(&mut state, bits)) + Natural::from(1u64);
            a.push(build(v.clone(), bits - odd, 0, false));
            near.push(ratio(false, &v * &d + Natural::from(1u64), d.clone()));
            far.push(ratio(false, Natural::from(1u64), d));
            ns.push(v);
            let w = next(&mut state) >> 11;
            small.push(build(Natural::from(w), bits, 0, false));
            ws.push(w);
            ds.push(w as f64);
        }
        let rounds = (1usize << 21) / (n + 7);
        let mut best = [f64::MAX; 6];
        for _ in 0..3 {
            for which in 0..6 {
                let start = Instant::now();
                for round in 0..rounds {
                    let i = round % count;
                    let c = match which {
                        0 => code(cmp_natural(&a[i], &ns[i])),
                        1 => code(cmp_rational(&a[i], &near[i])),
                        2 => code(cmp_rational(&a[i], &far[i])),
                        3 => code(cmp_u64(&small[i], ws[i])),
                        4 => code(cmp_f64(&small[i], ds[i])),
                        _ => plain(total(&a[i], &small[i])),
                    };
                    checksum = checksum.wrapping_add(c);
                }
                let t = start.elapsed().as_nanos() as f64 / rounds as f64;
                if t < best[which] {
                    best[which] = t;
                }
            }
        }
        println!("{:>6} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2}", n, best[0], best[1], best[2], best[3], best[4], best[5]);
      }
    }
    println!("checksum {}", checksum);
}
