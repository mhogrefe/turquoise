// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Takes the fractional parts of `Float`s, and both parts: hashes the results over every number of few
//! bits, random ones and the ends of the range, then times some of them on floats of `n` limbs.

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

// In hexadecimal, with the precision.
fn show(x: &Float) -> String { format!("{:#x}", x) }

// By mode `w`: Floor, Ceiling, Down, Up, Nearest.
fn frac(x: &Float, prec: u64, w: usize) -> (Float, Ordering) {
    if prec == 0 {
        panic!("precision 0");
    }
    match w {
        0 => x.fractional_part_prec_round_ref(prec, RoundingMode::Floor),
        1 => x.fractional_part_prec_round_ref(prec, RoundingMode::Ceiling),
        2 => x.fractional_part_prec_round_ref(prec, RoundingMode::Down),
        3 => x.fractional_part_prec_round_ref(prec, RoundingMode::Up),
        _ => x.fractional_part_prec_round_ref(prec, RoundingMode::Nearest),
    }
}

fn frac_owned(x: Float, prec: u64, w: usize) -> (Float, Ordering) {
    if prec == 0 {
        panic!("precision 0");
    }
    match w {
        0 => x.fractional_part_prec_round(prec, RoundingMode::Floor),
        1 => x.fractional_part_prec_round(prec, RoundingMode::Ceiling),
        2 => x.fractional_part_prec_round(prec, RoundingMode::Down),
        3 => x.fractional_part_prec_round(prec, RoundingMode::Up),
        _ => x.fractional_part_prec_round(prec, RoundingMode::Nearest),
    }
}

fn both(x: &Float, p: u64, q: u64, w: usize) -> ((Float, Ordering), (Float, Ordering)) {
    if p == 0 || q == 0 {
        panic!("precision 0");
    }
    match w {
        0 => x.integer_and_fractional_parts_prec_round_ref(p, q, RoundingMode::Floor),
        1 => x.integer_and_fractional_parts_prec_round_ref(p, q, RoundingMode::Ceiling),
        2 => x.integer_and_fractional_parts_prec_round_ref(p, q, RoundingMode::Down),
        3 => x.clone().integer_and_fractional_parts_prec_round(p, q, RoundingMode::Up),
        _ => x.clone().integer_and_fractional_parts_prec_round(p, q, RoundingMode::Nearest),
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

fn less(o: Ordering) -> u64 { (o == Ordering::Less) as u64 }

// A result at an end of the range, without its text.
fn end(hash: &mut u64, x: &Float, r: &(Float, Ordering)) {
    mix(hash, (r.0 == zero()) as u64 + 2 * ((r.0 == *x) as u64) + 4 * ((r.0 < *x) as u64) + 8 * less(r.1) + 16 * ((r.1 == Ordering::Equal) as u64));
}

fn add2(hash: &mut u64, r: &((Float, Ordering), (Float, Ordering))) {
    add(hash, &r.0);
    add(hash, &r.1);
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut xs: Vec<Float> = vec![nan(), infinity(), negative_infinity(), zero(), negative_zero()];
    // Every number of up to 5 bits over a power of 2 up to 2^7.
    for m in 1..32u64 {
        for k in 0..8u64 {
            for negative in [false, true] {
                xs.push(build(Natural::from(m), 5 + 60 * (k % 3), k, negative));
            }
        }
    }
    for i in 0..6000u64 {
        let bits = 1 + next(&mut state) % (if i % 3 == 0 { 400 } else { 130 });
        let mut limbs = random_bits(&mut state, bits);
        let k = next(&mut state) % (bits + 4);
        // A run of zeros or of ones just below the point.
        if i % 4 == 1 {
            let run = next(&mut state) % (k + 1);
            for j in k - run..k {
                if j < bits - 1 {
                    let bit = 1u64 << (j % 64);
                    if i % 8 == 1 { limbs[(j / 64) as usize] &= !bit; } else { limbs[(j / 64) as usize] |= bit; }
                }
            }
        }
        let negative = next(&mut state) % 2 == 1;
        let prec = if i % 2 == 0 { bits + next(&mut state) % 100 } else { 1 + next(&mut state) % bits };
        xs.push(build(from_limbs(limbs), prec, k, negative));
    }
    // The ends of the range.
    for bits in [1u64, 2, 53, 64, 65, 130] {
        for negative in [false, true] {
            xs.push(high(bits, negative));
            xs.push(build((Natural::from(1u64) << bits) - Natural::from(1u64), bits + 1, 0, negative) >> ((1u64 << 30) - 1 + bits));
        }
    }
    let mut h = [0u64; 5];
    let mut parts = 0u64;
    for (i, x) in xs.iter().enumerate() {
        // The ends of the range are too long to print: only the parts below 1 are.
        let shown = i + 24 < xs.len();
        for prec in [1, 2, 3, 53, 64, 65, 128, 1 + next(&mut state) % 400] {
            for w in 0..5usize {
                let r = frac(x, prec, w);
                let s = frac_owned(x.clone(), prec, w);
                if shown {
                    add(&mut h[w], &r);
                    add(&mut h[w], &s);
                } else {
                    end(&mut h[w], x, &r);
                    end(&mut h[w], x, &s);
                }
            }
        }
        if !shown {
            continue;
        }
        let p = 1 + next(&mut state) % 150;
        for w in 0..5usize {
            add2(&mut parts, &both(x, p, 1 + (7 * p) % 190, w));
        }
        add(&mut h[4], &x.fractional_part_ref());
        add(&mut h[4], &x.clone().fractional_part());
        add(&mut h[4], &x.fractional_part_prec_ref(p));
        add(&mut h[4], &x.clone().fractional_part_prec(p));
        add(&mut h[3], &x.fractional_part_round_ref(RoundingMode::Up));
        add(&mut h[0], &x.clone().fractional_part_round(RoundingMode::Floor));
        add2(&mut parts, &x.integer_and_fractional_parts_ref());
        add2(&mut parts, &x.clone().integer_and_fractional_parts());
        add2(&mut parts, &x.integer_and_fractional_parts_prec_ref(p, 1 + (3 * p) % 70));
        add2(&mut parts, &x.clone().integer_and_fractional_parts_prec(p, 1 + (3 * p) % 70));
        add2(&mut parts, &x.integer_and_fractional_parts_round_ref(RoundingMode::Ceiling));
        add2(&mut parts, &x.clone().integer_and_fractional_parts_round(RoundingMode::Down));
    }
    println!("numbers {}", xs.len());
    let names = ["floor", "ceiling", "down", "up", "nearest"];
    for w in 0..5 {
        println!("{:>8} hash {:016x}", names[w], h[w]);
    }
    println!("parts {:016x}", parts);

    println!("ns: own precision, half its bits below the point; to 53 bits; the same with 3 bits above the point; below 1 to 53 bits; own precision by value; both parts; both parts to 53 bits");
    let mut checksum = 0u64;
    for n in [1usize, 2, 4, 8, 16, 64, 256, 1024] {
        let count = 64;
        let bits = 64 * n as u64;
        let mut a: Vec<Float> = Vec::with_capacity(count);
        let mut top: Vec<Float> = Vec::with_capacity(count);
        let mut small: Vec<Float> = Vec::with_capacity(count);
        for _ in 0..count {
            let v = from_limbs(random_bits(&mut state, bits));
            a.push(build(v.clone(), bits, bits / 2 - 3, false));
            top.push(build(v.clone(), bits, bits - 3, false));
            small.push(build(v, bits, bits, false));
        }
        let rounds = (1usize << 21) / (n + 7);
        let mut best = [f64::MAX; 7];
        for _ in 0..5 {
            for which in 0..7 {
                let mut fresh: Vec<Float> = Vec::new();
                let done = if which == 4 { rounds.min(4096) } else { rounds };
                if which == 4 {
                    for r in 0..done {
                        fresh.push(a[r % count].clone());
                    }
                }
                let start = Instant::now();
                for r in 0..done {
                    let i = r % count;
                    let c = match which {
                        0 => less(a[i].fractional_part_ref().1),
                        1 => less(frac(&a[i], 53, 4).1),
                        2 => less(frac(&top[i], 53, 4).1),
                        3 => less(frac(&small[i], 53, 4).1),
                        5 => less(a[i].integer_and_fractional_parts_ref().1.1),
                        6 => less(a[i].integer_and_fractional_parts_prec_ref(53, 53).1.1),
                        _ => match fresh.pop() {
                            Some(x) => less(x.fractional_part().1),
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
        println!("{:>6} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2}", n, best[0], best[1], best[2], best[3], best[4], best[5], best[6]);
    }
    println!("checksum {}", checksum);
}
