// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Rounds `Float`s to integers and then to a precision, by every pair of modes: hashes the results over
//! every number of few bits, random ones and the top of the range, then times some of them on floats of
//! `n` limbs.

use base::rounding::RoundingMode;
use core::cmp::Ordering;
use float::Float;
use natural::Natural;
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

// `±(2^bits - 1)`, moved up to the largest exponent, `2^30 - 1`.
fn high(bits: u64, negative: bool) -> Float {
    let n = (Natural::from(1u64) << bits) - Natural::from(1u64);
    let x = build(n, if bits == 0 { 1 } else { bits }, 0, negative);
    x << (((1u64 << 30) - 1).saturating_sub(bits))
}

fn show(x: &Float) -> String { format!("{:#x}", x) }

// By the first and the second mode: Floor, Ceiling, Down, Up, Nearest.
fn then(x: &Float, v: usize, prec: u64, w: usize) -> (Float, Ordering) {
    if prec == 0 {
        panic!("precision 0");
    }
    match (v, w) {
        (0, 0) => x.round_to_integer_then_prec_round_ref(RoundingMode::Floor, prec, RoundingMode::Floor),
        (0, 1) => x.round_to_integer_then_prec_round_ref(RoundingMode::Floor, prec, RoundingMode::Ceiling),
        (0, 2) => x.round_to_integer_then_prec_round_ref(RoundingMode::Floor, prec, RoundingMode::Down),
        (0, 3) => x.round_to_integer_then_prec_round_ref(RoundingMode::Floor, prec, RoundingMode::Up),
        (0, _) => x.round_to_integer_then_prec_round_ref(RoundingMode::Floor, prec, RoundingMode::Nearest),
        (1, 0) => x.round_to_integer_then_prec_round_ref(RoundingMode::Ceiling, prec, RoundingMode::Floor),
        (1, 1) => x.round_to_integer_then_prec_round_ref(RoundingMode::Ceiling, prec, RoundingMode::Ceiling),
        (1, 2) => x.round_to_integer_then_prec_round_ref(RoundingMode::Ceiling, prec, RoundingMode::Down),
        (1, 3) => x.round_to_integer_then_prec_round_ref(RoundingMode::Ceiling, prec, RoundingMode::Up),
        (1, _) => x.round_to_integer_then_prec_round_ref(RoundingMode::Ceiling, prec, RoundingMode::Nearest),
        (2, 0) => x.round_to_integer_then_prec_round_ref(RoundingMode::Down, prec, RoundingMode::Floor),
        (2, 1) => x.round_to_integer_then_prec_round_ref(RoundingMode::Down, prec, RoundingMode::Ceiling),
        (2, 2) => x.round_to_integer_then_prec_round_ref(RoundingMode::Down, prec, RoundingMode::Down),
        (2, 3) => x.round_to_integer_then_prec_round_ref(RoundingMode::Down, prec, RoundingMode::Up),
        (2, _) => x.round_to_integer_then_prec_round_ref(RoundingMode::Down, prec, RoundingMode::Nearest),
        (3, 0) => x.round_to_integer_then_prec_round_ref(RoundingMode::Up, prec, RoundingMode::Floor),
        (3, 1) => x.round_to_integer_then_prec_round_ref(RoundingMode::Up, prec, RoundingMode::Ceiling),
        (3, 2) => x.round_to_integer_then_prec_round_ref(RoundingMode::Up, prec, RoundingMode::Down),
        (3, 3) => x.round_to_integer_then_prec_round_ref(RoundingMode::Up, prec, RoundingMode::Up),
        (3, _) => x.round_to_integer_then_prec_round_ref(RoundingMode::Up, prec, RoundingMode::Nearest),
        (_, 0) => x.round_to_integer_then_prec_round_ref(RoundingMode::Nearest, prec, RoundingMode::Floor),
        (_, 1) => x.round_to_integer_then_prec_round_ref(RoundingMode::Nearest, prec, RoundingMode::Ceiling),
        (_, 2) => x.round_to_integer_then_prec_round_ref(RoundingMode::Nearest, prec, RoundingMode::Down),
        (_, 3) => x.round_to_integer_then_prec_round_ref(RoundingMode::Nearest, prec, RoundingMode::Up),
        (_, _) => x.round_to_integer_then_prec_round_ref(RoundingMode::Nearest, prec, RoundingMode::Nearest),
    }
}

fn owned(x: Float, v: usize, prec: u64, w: usize) -> (Float, Ordering) {
    if prec == 0 {
        panic!("precision 0");
    }
    match (v, w) {
        (0, 0) => x.round_to_integer_then_prec_round(RoundingMode::Floor, prec, RoundingMode::Floor),
        (0, 1) => x.round_to_integer_then_prec_round(RoundingMode::Floor, prec, RoundingMode::Ceiling),
        (0, 2) => x.round_to_integer_then_prec_round(RoundingMode::Floor, prec, RoundingMode::Down),
        (0, 3) => x.round_to_integer_then_prec_round(RoundingMode::Floor, prec, RoundingMode::Up),
        (0, _) => x.round_to_integer_then_prec_round(RoundingMode::Floor, prec, RoundingMode::Nearest),
        (1, 0) => x.round_to_integer_then_prec_round(RoundingMode::Ceiling, prec, RoundingMode::Floor),
        (1, 1) => x.round_to_integer_then_prec_round(RoundingMode::Ceiling, prec, RoundingMode::Ceiling),
        (1, 2) => x.round_to_integer_then_prec_round(RoundingMode::Ceiling, prec, RoundingMode::Down),
        (1, 3) => x.round_to_integer_then_prec_round(RoundingMode::Ceiling, prec, RoundingMode::Up),
        (1, _) => x.round_to_integer_then_prec_round(RoundingMode::Ceiling, prec, RoundingMode::Nearest),
        (2, 0) => x.round_to_integer_then_prec_round(RoundingMode::Down, prec, RoundingMode::Floor),
        (2, 1) => x.round_to_integer_then_prec_round(RoundingMode::Down, prec, RoundingMode::Ceiling),
        (2, 2) => x.round_to_integer_then_prec_round(RoundingMode::Down, prec, RoundingMode::Down),
        (2, 3) => x.round_to_integer_then_prec_round(RoundingMode::Down, prec, RoundingMode::Up),
        (2, _) => x.round_to_integer_then_prec_round(RoundingMode::Down, prec, RoundingMode::Nearest),
        (3, 0) => x.round_to_integer_then_prec_round(RoundingMode::Up, prec, RoundingMode::Floor),
        (3, 1) => x.round_to_integer_then_prec_round(RoundingMode::Up, prec, RoundingMode::Ceiling),
        (3, 2) => x.round_to_integer_then_prec_round(RoundingMode::Up, prec, RoundingMode::Down),
        (3, 3) => x.round_to_integer_then_prec_round(RoundingMode::Up, prec, RoundingMode::Up),
        (3, _) => x.round_to_integer_then_prec_round(RoundingMode::Up, prec, RoundingMode::Nearest),
        (_, 0) => x.round_to_integer_then_prec_round(RoundingMode::Nearest, prec, RoundingMode::Floor),
        (_, 1) => x.round_to_integer_then_prec_round(RoundingMode::Nearest, prec, RoundingMode::Ceiling),
        (_, 2) => x.round_to_integer_then_prec_round(RoundingMode::Nearest, prec, RoundingMode::Down),
        (_, 3) => x.round_to_integer_then_prec_round(RoundingMode::Nearest, prec, RoundingMode::Up),
        (_, _) => x.round_to_integer_then_prec_round(RoundingMode::Nearest, prec, RoundingMode::Nearest),
    }
}

fn away(x: &Float, prec: u64, w: usize) -> (Float, Ordering) {
    if prec == 0 {
        panic!("precision 0");
    }
    match w {
        0 => x.round_to_integer_ties_away_then_prec_round_ref(prec, RoundingMode::Floor),
        1 => x.round_to_integer_ties_away_then_prec_round_ref(prec, RoundingMode::Ceiling),
        2 => x.round_to_integer_ties_away_then_prec_round_ref(prec, RoundingMode::Down),
        3 => x.round_to_integer_ties_away_then_prec_round_ref(prec, RoundingMode::Up),
        _ => x.round_to_integer_ties_away_then_prec_round_ref(prec, RoundingMode::Nearest),
    }
}

fn away_owned(x: Float, prec: u64, w: usize) -> (Float, Ordering) {
    if prec == 0 {
        panic!("precision 0");
    }
    match w {
        0 => x.round_to_integer_ties_away_then_prec_round(prec, RoundingMode::Floor),
        1 => x.round_to_integer_ties_away_then_prec_round(prec, RoundingMode::Ceiling),
        2 => x.round_to_integer_ties_away_then_prec_round(prec, RoundingMode::Down),
        3 => x.round_to_integer_ties_away_then_prec_round(prec, RoundingMode::Up),
        _ => x.round_to_integer_ties_away_then_prec_round(prec, RoundingMode::Nearest),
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

fn mix(hash: &mut u64, c: u64) {
    *hash = hash.wrapping_mul(0x100000001b3).wrapping_add(c);
}

fn add(hash: &mut u64, r: &(Float, Ordering)) {
    for b in show(&r.0).bytes() {
        mix(hash, b as u64);
    }
    mix(hash, match r.1 {
        Ordering::Less => 1,
        Ordering::Equal => 2,
        Ordering::Greater => 3,
    });
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut xs: Vec<Float> = vec![nan(), infinity(), negative_infinity(), zero(), negative_zero()];
    // Every number of up to 7 bits over a power of 2 up to 2^7: ties, and runs of equal bits.
    for m in 1..128u64 {
        for k in 0..8u64 {
            xs.push(build(Natural::from(m), 7 + 60 * (k % 3), k, m % 2 == 0));
        }
    }
    for i in 0..3000u64 {
        let bits = 1 + next(&mut state) % (if i % 3 == 0 { 400 } else { 130 });
        let mut limbs = random_bits(&mut state, bits);
        // Half with long runs of ones or zeros, for the bits between the two roundings.
        if i % 2 == 0 {
            let fill = if i % 4 == 0 { u64::MAX } else { 0 };
            for j in 0..limbs.len() {
                if next(&mut state) % 4 != 0 {
                    limbs[j] = if j + 1 == limbs.len() { limbs[j] } else { fill };
                }
            }
        }
        let k = next(&mut state) % (bits + 4);
        let negative = next(&mut state) % 2 == 1;
        let prec = if i % 4 < 2 { bits + next(&mut state) % 100 } else { 1 + next(&mut state) % bits };
        let x = build(from_limbs(limbs), prec, k, negative);
        // Some with their lowest bits far above the point, or all far below it.
        xs.push(match i % 7 {
            0 => x << (next(&mut state) % 300),
            1 => x >> (next(&mut state) % 300),
            _ => x,
        });
    }
    // Halves, of up to 200 bits, and their neighbors: ties for the first rounding.
    for i in 0..600u64 {
        let bits = 2 + next(&mut state) % 199;
        let mut limbs = random_bits(&mut state, bits);
        limbs[0] = if i % 3 == 0 { limbs[0] | 1 } else if i % 3 == 1 { limbs[0] & !1 | 2 } else { limbs[0] | 3 };
        xs.push(build(from_limbs(limbs), bits + i % 70, if i % 3 == 0 { 1 } else { 2 }, i % 2 == 0));
    }
    // The largest exponent, where a carry overflows.
    for bits in 1..140u64 {
        xs.push(high(bits, bits % 2 == 0));
    }
    let mut h = [0u64; 5];
    let mut shorter = 0u64;
    for (i, x) in xs.iter().enumerate() {
        for v in 0..5 {
            for w in 0..5 {
                for prec in [1u64, 2, 5, 53, 64, 65, 130, 1 + (i as u64 * 7 + v as u64) % 260] {
                    let r = then(x, v, prec, w);
                    shorter += (r.1 != Ordering::Equal) as u64;
                    add(&mut h[v], &r);
                    if prec > 5 {
                        add(&mut h[v], &owned(x.clone(), v, prec, w));
                    }
                }
            }
        }
    }
    let mut a = 0u64;
    for (i, x) in xs.iter().enumerate() {
        for w in 0..5 {
            for prec in [1u64, 2, 5, 53, 64, 65, 130, 1 + (i as u64 * 7) % 260] {
                add(&mut a, &away(x, prec, w));
                add(&mut a, &away_owned(x.clone(), prec, w));
            }
        }
    }
    println!("numbers {} inexact {}", xs.len(), shorter);
    let names = ["floor", "ceiling", "down", "up", "nearest"];
    for w in 0..5 {
        println!("{:>8} hash {:016x}", names[w], h[w]);
    }
    println!("ties away hash {:016x}", a);

    println!("ns, Nearest twice, half the bits below the point: to 53 bits; to a quarter of the bits; the same by value; to all of them; below 1; an integer to 53 bits; a run of ones to 53; ties away to 53; the same by value");
    let mut checksum = 0u64;
    for n in [1usize, 2, 4, 8, 16, 64, 256, 1024] {
        let count = 64;
        let bits = 64 * n as u64;
        let mut a: Vec<Float> = Vec::with_capacity(count);
        let mut small: Vec<Float> = Vec::with_capacity(count);
        let mut whole: Vec<Float> = Vec::with_capacity(count);
        let mut run: Vec<Float> = Vec::with_capacity(count);
        for _ in 0..count {
            let v = from_limbs(random_bits(&mut state, bits));
            a.push(build(v.clone(), bits, bits / 2 - 3, false));
            small.push(build(v.clone(), bits, bits, false));
            whole.push(build(v, bits, 0, false) << 77u64);
            let mut ones = random_bits(&mut state, bits);
            for j in 0..n - 1 {
                ones[j] = u64::MAX;
            }
            run.push(build(from_limbs(ones), bits, bits / 2 - 3, false));
        }
        let quarter = if n == 1 { 20 } else { bits / 4 };
        let rounds = (1usize << 21) / (n + 7);
        let mut best = [f64::MAX; 9];
        for _ in 0..5 {
            for which in 0..9 {
                let done = if which == 2 || which == 8 || which == 8 { rounds.min(4096) } else { rounds };
                let mut fresh: Vec<Float> = Vec::new();
                if which == 2 || which == 8 {
                    for r in 0..done {
                        fresh.push(a[r % count].clone());
                    }
                }
                let start = Instant::now();
                for r in 0..done {
                    let i = r % count;
                    let c = match which {
                        0 => (then(&a[i], 4, 53, 4).1 == Ordering::Less) as u64,
                        1 => (then(&a[i], 4, quarter, 4).1 == Ordering::Less) as u64,
                        2 => match fresh.pop() {
                            Some(x) => (owned(x, 4, quarter, 4).1 == Ordering::Less) as u64,
                            None => 0,
                        },
                        3 => (then(&a[i], 4, bits, 4).1 == Ordering::Less) as u64,
                        4 => (then(&small[i], 4, 53, 4).1 == Ordering::Less) as u64,
                        5 => (then(&whole[i], 4, 53, 4).1 == Ordering::Less) as u64,
                        6 => (then(&run[i], 4, 53, 4).1 == Ordering::Less) as u64,
                        7 => (away(&a[i], 53, 4).1 == Ordering::Less) as u64,
                        _ => match fresh.pop() {
                            Some(x) => (away_owned(x, 53, 4).1 == Ordering::Less) as u64,
                            None => 0,
                        },
                    };
                    checksum = checksum.wrapping_add(c);
                }
                let t = start.elapsed().as_nanos() as f64 / done as f64;
                if t < best[which] {
                    best[which] = t;
                }
            }
        }
        println!("{:>6} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2}", n, best[0], best[1], best[2], best[3], best[4], best[5], best[6], best[7], best[8]);
    }
    println!("checksum {}", checksum);
}
