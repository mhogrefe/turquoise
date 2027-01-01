// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Rounds `Float`s to integers: hashes the results over every number of few bits, random ones and
//! the top of the range, then times some of them on floats of `n` limbs.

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

fn is_integer(x: &Float) -> bool { x.is_integer() }

// In hexadecimal, with the precision.
fn show(x: &Float) -> String { format!("{:#x}", x) }

// By mode `w`: Floor, Ceiling, Down, Up, Nearest.
fn round(x: &Float, prec: u64, w: usize) -> (Float, Ordering, bool) {
    if prec == 0 {
        panic!("precision 0");
    }
    match w {
        0 => x.round_to_integer_prec_round_ref(prec, RoundingMode::Floor),
        1 => x.round_to_integer_prec_round_ref(prec, RoundingMode::Ceiling),
        2 => x.round_to_integer_prec_round_ref(prec, RoundingMode::Down),
        3 => x.round_to_integer_prec_round_ref(prec, RoundingMode::Up),
        _ => x.round_to_integer_prec_round_ref(prec, RoundingMode::Nearest),
    }
}

fn own(x: &Float, w: usize) -> (Float, Ordering, bool) {
    match w {
        0 => x.round_to_integer_round_ref(RoundingMode::Floor),
        1 => x.round_to_integer_round_ref(RoundingMode::Ceiling),
        2 => x.round_to_integer_round_ref(RoundingMode::Down),
        3 => x.round_to_integer_round_ref(RoundingMode::Up),
        _ => x.round_to_integer_round_ref(RoundingMode::Nearest),
    }
}

fn nearest(x: &Float, prec: u64) -> (Float, Ordering, bool) {
    if prec == 0 {
        panic!("precision 0");
    }
    x.round_to_integer_prec_ref(prec)
}

fn away(x: &Float, prec: u64) -> (Float, Ordering, bool) {
    if prec == 0 {
        panic!("precision 0");
    }
    x.round_to_integer_ties_away_prec_ref(prec)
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

fn add(hash: &mut u64, r: &(Float, Ordering, bool)) {
    for b in show(&r.0).bytes() {
        mix(hash, b as u64);
    }
    mix(hash, match r.1 {
        Ordering::Less => 1,
        Ordering::Equal => 2,
        Ordering::Greater => 3,
    });
    mix(hash, r.2 as u64);
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut xs: Vec<Float> = vec![nan(), infinity(), negative_infinity(), zero(), negative_zero()];
    // Every number of up to 5 bits over a power of 2 up to 2^7, with ties and neighbors of them.
    for m in 1..32u64 {
        for k in 0..8u64 {
            for negative in [false, true] {
                xs.push(build(Natural::from(m), 5 + 60 * (k % 3), k, negative));
            }
        }
    }
    for i in 0..6000u64 {
        let bits = 1 + next(&mut state) % (if i % 3 == 0 { 300 } else { 130 });
        let limbs = random_bits(&mut state, bits);
        let k = next(&mut state) % (bits + 4);
        let negative = next(&mut state) % 2 == 1;
        let prec = if i % 2 == 0 { bits + next(&mut state) % 100 } else { 1 + next(&mut state) % bits };
        xs.push(build(from_limbs(limbs), prec, k, negative));
    }
    let mut h = [0u64; 6];
    let mut whole = 0u64;
    for (i, x) in xs.iter().enumerate() {
        for prec in [1, 2, 3, 53, 64, 65, 1 + next(&mut state) % 300] {
            for w in 0..5usize {
                add(&mut h[w], &round(x, prec, w));
            }
            add(&mut h[4], &nearest(x, prec));
            add(&mut h[5], &away(x, prec));
        }
        for w in 0..5usize {
            add(&mut h[w], &own(x, w));
        }
        add(&mut h[4], &x.round_to_integer_ref());
        // By value, which reuses the limbs when the result has as many.
        let own_prec = 1 + (i as u64 * 7) % 260;
        add(&mut h[4], &x.clone().round_to_integer());
        add(&mut h[5], &x.round_to_integer_ties_away_ref());
        add(&mut h[5], &x.clone().round_to_integer_ties_away());
        add(&mut h[5], &x.clone().round_to_integer_ties_away_prec(own_prec));
        add(&mut h[4], &x.clone().round_to_integer_prec(own_prec));
        add(&mut h[3], &x.clone().round_to_integer_round(RoundingMode::Up));
        add(&mut h[3], &x.clone().round_to_integer_prec_round(own_prec, RoundingMode::Up));
        add(&mut h[0], &x.clone().round_to_integer_prec_round(own_prec, RoundingMode::Floor));
        whole = whole.wrapping_mul(3).wrapping_add(is_integer(x) as u64);
    }
    // The top of the range, where rounding away from 0 overflows.
    let mut top = 0u64;
    for bits in [1u64, 2, 53, 64, 65, 130] {
        for negative in [false, true] {
            let x = high(bits, negative);
            for prec in [1u64, 2, 53, 64, 65, 200] {
                for w in 0..6usize {
                    let r = if w == 5 { away(&x, prec) } else { round(&x, prec, w) };
                    mix(&mut top, (r.0 == infinity()) as u64 + 2 * ((r.0 == negative_infinity()) as u64) + 4 * ((r.0 == x) as u64));
                    mix(&mut top, (r.1 == Ordering::Less) as u64 + 2 * ((r.1 == Ordering::Equal) as u64) + 4 * (r.2 as u64));
                }
            }
        }
    }
    println!("numbers {}", xs.len());
    let names = ["floor", "ceiling", "down", "up", "nearest", "away"];
    for w in 0..6 {
        println!("{:>8} hash {:016x}", names[w], h[w]);
    }
    println!("integers {:016x} top {:016x}", whole, top);

    println!("ns: own precision, half its bits below the point; to 53 bits; to twice the bits; below 1; is_integer; own precision by value; ties away: own precision, to 53 bits");
    let mut checksum = 0u64;
    for n in [1usize, 2, 4, 8, 16, 64, 256, 1024] {
        let count = 64;
        let bits = 64 * n as u64;
        let mut a: Vec<Float> = Vec::with_capacity(count);
        let mut small: Vec<Float> = Vec::with_capacity(count);
        for _ in 0..count {
            let v = from_limbs(random_bits(&mut state, bits));
            a.push(build(v.clone(), bits, bits / 2 - 3, false));
            small.push(build(v, bits, bits, false));
        }
        let rounds = (1usize << 21) / (n + 7);
        let mut best = [f64::MAX; 8];
        for _ in 0..3 {
            for which in 0..8 {
                let mut fresh: Vec<Float> = Vec::new();
                if which == 5 {
                    for r in 0..rounds.min(4096) {
                        fresh.push(a[r % count].clone());
                    }
                }
                let done = if which == 5 { rounds.min(4096) } else { rounds };
                let start = Instant::now();
                for r in 0..done {
                    let i = r % count;
                    let c = match which {
                        0 => a[i].round_to_integer_ref().2 as u64,
                        1 => nearest(&a[i], 53).2 as u64,
                        2 => nearest(&a[i], 2 * bits).2 as u64,
                        3 => small[i].round_to_integer_ref().2 as u64,
                        4 => is_integer(&a[i]) as u64,
                        6 => a[i].round_to_integer_ties_away_ref().2 as u64,
                        7 => away(&a[i], 53).2 as u64,
                        _ => match fresh.pop() {
                            Some(x) => x.round_to_integer().2 as u64,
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
        println!("{:>6} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2}", n, best[0], best[1], best[2], best[3], best[4], best[5], best[6], best[7]);
    }
    println!("checksum {}", checksum);
}
