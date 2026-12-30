// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Logarithms and powers with base 2 and 10 of floats: hashes the `prec_round_ref` forms in five rounding modes, for comparison with other
//! libraries: special values, short numbers, numbers of all sizes, powers of 10 and their neighbours, numbers next to whole ones, tiny and
//! huge ones, and long results. Arguments name the functions to run. After the argument `time` it times them instead, in microseconds,
//! best of three.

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

const NAMES: [&str; 4] = ["log_base_2", "log_base_10", "power_of_2", "power_of_10"];

fn rounded(which: usize, x: &Float, prec: u64, mode: u64) -> (Float, Ordering) {
    let prec = if prec == 0 { 1 } else { prec };
    let mode = match mode {
        0 => RoundingMode::Floor,
        1 => RoundingMode::Ceiling,
        2 => RoundingMode::Down,
        3 => RoundingMode::Up,
        _ => RoundingMode::Nearest,
    };
    match which {
        0 => x.log_base_2_prec_round_ref(prec, mode),
        1 => x.log_base_10_prec_round_ref(prec, mode),
        2 => Float::power_of_2_of_float_prec_round_ref(x, prec, mode),
        _ => Float::power_of_10_of_float_prec_round_ref(x, prec, mode),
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

// Adds a function's results in five modes to its hash.
fn hash_of(h: u64, which: usize, x: &Float, prec: u64) -> u64 {
    let mut h = h;
    for m in 0..5u64 {
        let (y, o) = rounded(which, x, prec, m);
        h = mix(h, match o {
            Ordering::Less => 1,
            Ordering::Equal => 2,
            Ordering::Greater => 3,
        });
        h = float_code(h, &y);
    }
    h
}


/// `10^k`, or a number next to it, and `2^e` times it.
fn power_of_ten(k: u64, off: u64, shift: i64) -> Float {
    let mut n = Natural::Small(1);
    for _ in 0..k {
        n = n * Natural::Small(10);
    }
    let n = if off == 1 { n + Natural::Small(1) } else { n };
    let bits = n.significant_bits() as u64;
    Float::from_natural_prec_round(n, bits + 1, RoundingMode::Nearest).0 << shift
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let time = args.len() > 1 && args[1] == "time";
    for which in 0..NAMES.len() {
        let first = if time { 2 } else { 1 };
        let mut wanted = args.len() <= first;
        for i in first..args.len() {
            if args[i] == NAMES[which] {
                wanted = true;
            }
        }
        if wanted {
            println!("{}", NAMES[which]);
            if time { times(which); } else { hashes(which); }
        }
    }
}

fn hashes(which: usize) {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut h: u64 = 0;
    for x in specials().iter() {
        h = hash_of(h, which, x, 1);
        h = hash_of(h, which, x, 100);
    }
    println!("specials {:016x}", h);
    // Powers of 2 and short numbers, 1 and -1 among them.
    h = 0;
    for m in 1..40u64 {
        for e in 0..40i64 {
            for s in 0..2u64 {
                let x = build(vec![m], 6, e - 20, s == 1);
                h = hash_of(h, which, &x, 1 + next(&mut state) % 100);
            }
        }
    }
    println!("short {:016x}", h);
    // Of all sizes.
    h = 0;
    for i in 0..16000 {
        let bits = 1 + next(&mut state) % 300;
        let e = match i % 3 { 0 => 3 - (next(&mut state) % 10) as i64, 1 => 5 - (next(&mut state) % 400) as i64, _ => (next(&mut state) % 35) as i64 };
        let negative = if which < 2 { i % 50 == 0 } else { next(&mut state) % 2 == 0 };
        let x = random(&mut state, bits, e - bits as i64, negative);
        h = hash_of(h, which, &x, 1 + next(&mut state) % 300);
    }
    println!("mixed {:016x}", h);
    // Powers of 10, numbers next to them, and both times powers of 2.
    h = 0;
    for k in 0..300u64 {
        for off in 0..2u64 {
            let shift = if k % 3 == 0 { next(&mut state) as i64 >> 40 } else { 0 };
            let x = power_of_ten(k, off, shift);
            h = hash_of(h, which, &x, 1 + next(&mut state) % 12);
            h = hash_of(h, which, &x, 1 + next(&mut state) % 200);
        }
    }
    println!("tens {:016x}", h);
    // Next to 1 and next to other whole numbers.
    h = 0;
    for i in 0..6000u64 {
        let j = 1 + next(&mut state) % if i % 3 == 0 { 20 } else { 400 };
        let m = next(&mut state) >> (next(&mut state) % 64);
        let long = j + 64;
        let one = Natural::Small(if i % 4 == 3 { 1 + next(&mut state) % 1000 } else { 1 }) << long;
        let m = if i % 5 == 0 { Natural::Small(1 << 63) } else { Natural::Small(m) };
        let x = if i % 2 == 0 { one + m } else { one - m };
        let x = Float::from_natural_prec_round(x, long + 11, RoundingMode::Nearest).0 << (-(long as i64));
        let x = if which >= 2 && i % 7 < 3 { -x } else { x };
        h = hash_of(h, which, &x, 1 + next(&mut state) % 300);
    }
    println!("near {:016x}", h);
    // Tiny and huge numbers, and the ends of the range.
    h = 0;
    for i in 0..3000u64 {
        let bits = 1 + next(&mut state) % 200;
        let e = match i % 6 {
            0 => 1073741823 - (i / 1000) as i64,
            1 => (i / 1000) as i64 - 1073741822,
            2 | 3 => (next(&mut state) % 1000000000) as i64,
            _ => 5 - (next(&mut state) % if i % 2 == 0 { 1000000000 } else { 600 }) as i64,
        };
        let negative = which >= 2 && next(&mut state) % 2 == 0;
        let x = random(&mut state, bits, e - bits as i64, negative);
        h = hash_of(h, which, &x, 1 + next(&mut state) % 200);
    }
    println!("far {:016x}", h);
    // Whole numbers, and where results leave the range.
    h = 0;
    for i in 0..600u64 {
        let k = if i < 300 { i } else if which == 3 { 323228400 + i % 100 } else { 1073741760 + i % 100 };
        let x = build(vec![2 * k + if i % 4 == 0 { 1 } else { 0 }], 40, -1, i % 3 == 0);
        if i < 300 || i % 10 == 0 {
            h = hash_of(h, which, &x, 1 + next(&mut state) % if i < 300 { 700 } else { 60 });
        }
    }
    println!("whole {:016x}", h);
    // Longer whole powers, some of them computed and some approximated.
    h = 0;
    for i in 0..3000u64 {
        let k = 200 + next(&mut state) % if i % 2 == 0 { 2000 } else { 30000 };
        let x = build(vec![k], 40, 0, i % 3 == 0);
        h = hash_of(h, which, &x, 1 + next(&mut state) % 700);
    }
    println!("powers {:016x}", h);
    // Longer results, of long and of short numbers.
    h = 0;
    for i in 0..120u64 {
        let prec = 300 + next(&mut state) % if i % 3 == 0 { 36000 } else { 12000 };
        let bits = 1 + next(&mut state) % if i % 2 == 0 { 64 } else { prec + 500 };
        let e = 12 - (next(&mut state) % if i % 5 == 0 { 9000 } else { 24 }) as i64;
        let negative = which >= 2 && next(&mut state) % 2 == 0;
        let x = random(&mut state, bits, e - bits as i64, negative);
        h = hash_of(h, which, &x, prec);
    }
    println!("long {:016x}", h);
}

/// Microseconds for numbers in `[1/2, 1)` of the result's precision and of 53 bits, and for a 53-bit number near `2^100` (the logarithms)
/// or `2^9` (the powers).
fn times(which: usize) {
    println!("{:>8} {:>12} {:>12} {:>12}", "bits", "long", "short", "large");
    let all: Vec<u64> = vec![53, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768, 65536, 262144];
    let mut checksum: u64 = 0;
    for &w in all.iter() {
        print!("{:>8}", w);
        for shape in 0..3u64 {
            let q = if shape == 0 { w } else { 53 };
            let n = ((q + 63) / 64) as usize;
            let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
            let mut v: Vec<u64> = Vec::with_capacity(n);
            for _ in 0..n {
                v.push(next(&mut state));
            }
            v[n - 1] |= 1 << 63;
            let cut = n as u64 * 64 - q;
            v[0] = v[0] >> cut << cut;
            let x = build(v, q, -(64 * n as i64) + if shape == 2 { if which < 2 { 100 } else { 9 } } else { 0 }, false);
            let rounds = core::cmp::max(1, 5000000 / (w * 40 + 4000));
            let mut best = f64::MAX;
            for _ in 0..3 {
                let start = Instant::now();
                for _ in 0..rounds {
                    checksum = checksum.wrapping_add(match rounded(which, &x, w, 4).1 {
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
    if which >= 2 {
        println!("whole exponents");
        println!("{:>8} {:>12} {:>12} {:>12} {:>12}", "exponent", "53 bits", "1024 bits", "4096 bits", "16384 bits");
        let exponents: Vec<u64> = vec![22, 100, 250, 260, 500, 1000, 3000, 10000, 30000, 100000, 1000000];
        for &k in exponents.iter() {
            print!("{:>8}", k);
            for &w in [53u64, 1024, 4096, 16384].iter() {
                let x = build(vec![k], 40, 0, false);
                let rounds = core::cmp::max(1, 5000000 / (w * 40 + 4000));
                let mut best = f64::MAX;
                for _ in 0..3 {
                    let start = Instant::now();
                    for _ in 0..rounds {
                        checksum = checksum.wrapping_add(match rounded(which, &x, w, 4).1 {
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
    }
}
