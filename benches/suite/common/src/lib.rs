// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! What the programs of the benchmark suite share: the operands, the timing loop, and a hash of each result, which has to be the
//! same in all libraries. `benches/README.md` says how to run them.

use base::rounding::RoundingMode;
use big_exponent_float::BigExponentFloat;
use core::cmp::Ordering;
use core::hint::black_box;
use float::Float;
use integer::Integer;
use natural::Natural;
use rational::Rational;
use std::time::Instant;

pub fn next(state: &mut u64) -> u64 {
    // xorshift64
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

/// `bits` random bits, the highest 1.
pub fn digits(state: &mut u64, bits: u64) -> Natural {
    let bits = if bits == 0 { 1 } else { bits };
    let n = ((bits - 1) / 64 + 1) as usize;
    let mut xs: Vec<u64> = Vec::with_capacity(n);
    for _ in 0..n {
        xs.push(next(state));
    }
    if bits % 64 != 0 {
        xs[n - 1] &= (1u64 << (bits % 64)) - 1;
    }
    xs[n - 1] |= 1u64 << ((bits - 1) % 64);
    Natural::from_owned_limbs_asc(xs)
}

/// `n · 2^e` with as many bits as `n` has.
pub fn float_of(n: &Natural, e: i64) -> Float {
    let bits = n.significant_bits() as u64;
    Float::from_natural_prec_round(n.clone(), if bits == 0 { 1 } else { bits }, RoundingMode::Nearest).0 << e
}

/// The operands of one size: `count` of each.
#[derive(Drop)]
pub struct Pool {
    /// The size in bits, and the precision of the floats.
    pub s: u64,
    pub count: usize,
    /// Naturals of `s` bits, one of `2s` bits, and one of `s / 2`; `m` is odd, and `u` and `v` are below it.
    pub a: Vec<Natural>,
    pub b: Vec<Natural>,
    pub c: Vec<Natural>,
    pub d: Vec<Natural>,
    pub m: Vec<Natural>,
    pub u: Vec<Natural>,
    pub v: Vec<Natural>,
    /// Products `a · b` and squares `a²`.
    pub ab: Vec<Natural>,
    pub aa: Vec<Natural>,
    /// The greater and the lesser of `a` and `b`, and a copy of `a`.
    pub hi: Vec<Natural>,
    pub lo: Vec<Natural>,
    pub a2: Vec<Natural>,
    /// Integers: `-a`, `b`, `-c`, `-a · b`.
    pub i: Vec<Integer>,
    pub j: Vec<Integer>,
    pub k: Vec<Integer>,
    pub ij: Vec<Integer>,
    /// `a`, a copy of `-a`, and a number of 10 bits.
    pub ia: Vec<Integer>,
    pub i2: Vec<Integer>,
    pub l: Vec<Integer>,
    /// Fractions of `s`-bit numbers: any two, one above 1 and one below 1.
    pub p: Vec<Rational>,
    pub q: Vec<Rational>,
    pub g: Vec<Rational>,
    pub h: Vec<Rational>,
    /// A copy of the first, and the value of `x`.
    pub p2: Vec<Rational>,
    pub px: Vec<Rational>,
    /// Floats from 1 to 2, one from 1/2 to 1, one with half its bits after the point, and a whole one.
    pub x: Vec<Float>,
    pub y: Vec<Float>,
    pub z: Vec<Float>,
    pub w: Vec<Float>,
    pub f: Vec<Float>,
    pub t: Vec<Float>,
    pub n: Vec<Float>,
    /// A copy of `x`.
    pub x2: Vec<Float>,
    /// `x`, `t` and the rest with any exponent.
    pub e: Vec<BigExponentFloat>,
    /// A copy of `e`.
    pub e2: Vec<BigExponentFloat>,
    pub en: Vec<BigExponentFloat>,
    pub et: Vec<BigExponentFloat>,
    pub ey: Vec<BigExponentFloat>,
    pub ez: Vec<BigExponentFloat>,
    pub ew: Vec<BigExponentFloat>,
    pub ef: Vec<BigExponentFloat>,
    /// `a` in decimal, its digits, and `x` in decimal and in hexadecimal.
    pub sa: Vec<String>,
    pub si: Vec<String>,
    pub da: Vec<Vec<u64>>,
    pub sx: Vec<String>,
    pub hx: Vec<String>,
    /// Numbers with the leading digits of `x`.
    pub fd: Vec<f64>,
    pub ff: Vec<f32>,
    /// The limbs of `hi`, `lo`, `c`, `d`, `m` and `ab`.
    pub la: Vec<Vec<u64>>,
    pub lb: Vec<Vec<u64>>,
    pub lc: Vec<Vec<u64>>,
    pub ld: Vec<Vec<u64>>,
    pub lm: Vec<Vec<u64>>,
    pub lab: Vec<Vec<u64>>,
    /// As many zeros as `a` has limbs.
    pub lz: Vec<Vec<u64>>,
}

/// With `light`, only the naturals without `u` and `v`, and the limbs.
pub fn pool(s: u64, count: usize, light: bool) -> Pool {
    let s = if s < 2 { 2 } else if s > 1 << 40 { 1 << 40 } else { s };
    let e = 1 - s as i64;
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut r = Pool {
        s, count,
        a: Vec::new(), b: Vec::new(), c: Vec::new(), d: Vec::new(), m: Vec::new(), u: Vec::new(), v: Vec::new(),
        ab: Vec::new(), aa: Vec::new(),
        i: Vec::new(), j: Vec::new(), k: Vec::new(), ij: Vec::new(), ia: Vec::new(), i2: Vec::new(), l: Vec::new(), hi: Vec::new(), lo: Vec::new(), a2: Vec::new(),
        p: Vec::new(), q: Vec::new(), g: Vec::new(), h: Vec::new(), p2: Vec::new(), px: Vec::new(),
        x: Vec::new(), y: Vec::new(), z: Vec::new(), w: Vec::new(), f: Vec::new(), t: Vec::new(), n: Vec::new(), x2: Vec::new(),
        e: Vec::new(), e2: Vec::new(), en: Vec::new(), et: Vec::new(), ey: Vec::new(), ez: Vec::new(), ew: Vec::new(), ef: Vec::new(),
        sa: Vec::new(), si: Vec::new(), da: Vec::new(), sx: Vec::new(), hx: Vec::new(), fd: Vec::new(), ff: Vec::new(),
        la: Vec::new(), lb: Vec::new(), lc: Vec::new(), ld: Vec::new(), lm: Vec::new(), lab: Vec::new(), lz: Vec::new(),
    };
    for _ in 0..count {
        let a = digits(&mut state, s);
        let b = digits(&mut state, s);
        let c = digits(&mut state, 2 * s);
        let d = digits(&mut state, s / 2);
        let mut m = digits(&mut state, s);
        base::bits::BitAccess::set_bit(&mut m, 0);
        let ab = &a * &b;
        r.a2.push(a.clone());
        r.hi.push(if a < b { b.clone() } else { a.clone() });
        r.lo.push(if a < b { a.clone() } else { b.clone() });
        r.la.push(if a < b { b.to_limbs_asc() } else { a.to_limbs_asc() });
        r.lb.push(if a < b { a.to_limbs_asc() } else { b.to_limbs_asc() });
        r.lc.push(c.to_limbs_asc());
        r.ld.push(d.to_limbs_asc());
        r.lm.push(m.to_limbs_asc());
        r.lab.push(ab.to_limbs_asc());
        r.lz.push(vec![0; a.limb_count() as usize]);
        if light {
            r.aa.push(&a * &a);
            r.ab.push(ab);
            r.a.push(a);
            r.b.push(b);
            r.c.push(c);
            r.d.push(d);
            r.m.push(m);
            continue;
        }
        r.ia.push(Integer::from_sign_and_abs(true, a.clone()));
        r.i2.push(Integer::from_sign_and_abs(false, a.clone()));
        r.l.push(Integer::from_sign_and_abs(true, digits(&mut state, 10)));
        r.p2.push(Rational::from_naturals(a.clone(), b.clone()));
        r.px.push(Rational::from_naturals(a.clone(), Natural::from_owned_limbs_asc(vec![1]) << (s - 1)));
        r.x2.push(float_of(&a, e));
        r.sa.push(a.to_string());
        r.si.push(Integer::from_sign_and_abs(false, a.clone()).to_string());
        r.da.push(base::digits::Digits::to_digits_asc(&a, &10));
        let sx = float_of(&a, e).to_decimal_string();
        r.sx.push(sx);
        r.hx.push(float_of(&a, e).to_hex_string());
        r.fd.push(float_of(&a, e).to_f64_round(RoundingMode::Nearest).0);
        r.ff.push(float_of(&a, e).to_f32_round(RoundingMode::Nearest).0);
        r.u.push(&a % &m);
        r.v.push(&b % &m);
        r.i.push(Integer::from_sign_and_abs(false, a.clone()));
        r.j.push(Integer::from_sign_and_abs(true, b.clone()));
        r.k.push(Integer::from_sign_and_abs(false, c.clone()));
        r.ij.push(Integer::from_sign_and_abs(false, ab.clone()));
        r.p.push(Rational::from_naturals(a.clone(), b.clone()));
        r.q.push(Rational::from_naturals(m.clone(), &c >> s));
        if a < b {
            r.g.push(Rational::from_naturals(b.clone(), a.clone()));
            r.h.push(Rational::from_naturals(a.clone(), b.clone()));
        } else {
            r.g.push(Rational::from_naturals(a.clone(), b.clone()));
            r.h.push(Rational::from_naturals(b.clone(), a.clone()));
        }
        r.x.push(float_of(&a, e));
        r.y.push(float_of(&b, e));
        r.z.push(float_of(&m, e));
        r.w.push(float_of(&digits(&mut state, s), e));
        r.f.push(float_of(&a, e - 1));
        let t = float_of(&a, e + (s / 2) as i64);
        r.n.push(float_of(&a, 0));
        r.e.push(BigExponentFloat::from_float(float_of(&a, e)));
        r.e2.push(BigExponentFloat::from_float(float_of(&a, e)));
        r.en.push(BigExponentFloat::from_float(float_of(&a, 0)));
        r.et.push(BigExponentFloat::from_float(t.clone()));
        r.ey.push(BigExponentFloat::from_float(r.y[r.y.len() - 1].clone()));
        r.ez.push(BigExponentFloat::from_float(r.z[r.z.len() - 1].clone()));
        r.ew.push(BigExponentFloat::from_float(r.w[r.w.len() - 1].clone()));
        r.ef.push(BigExponentFloat::from_float(r.f[r.f.len() - 1].clone()));
        r.t.push(t);
        r.aa.push(&a * &a);
        r.ab.push(ab);
        r.a.push(a);
        r.b.push(b);
        r.c.push(c);
        r.d.push(d);
        r.m.push(m);
    }
    r
}

pub fn mix(h: u64, x: u64) -> u64 {
    h.wrapping_mul(0x100000001b3).wrapping_add(x)
}

/// A result that can be hashed.
pub trait Code: Drop {
    fn code(&self, h: u64) -> u64;
}

impl Code for () {
    fn code(&self, h: u64) -> u64 { h }
}
impl Code for bool {
    fn code(&self, h: u64) -> u64 { mix(h, if *self { 1 } else { 0 }) }
}
impl Code for u64 {
    fn code(&self, h: u64) -> u64 { mix(h, *self) }
}
impl Code for u128 {
    fn code(&self, h: u64) -> u64 { mix(mix(h, *self as u64), (*self >> 64) as u64) }
}
impl Code for i64 {
    fn code(&self, h: u64) -> u64 { mix(h, *self as u64) }
}
impl Code for f64 {
    fn code(&self, h: u64) -> u64 { mix(h, self.to_bits()) }
}
impl Code for f32 {
    fn code(&self, h: u64) -> u64 { mix(h, self.to_bits() as u64) }
}
impl Code for Ordering {
    fn code(&self, h: u64) -> u64 {
        mix(h, match *self { Ordering::Less => 1, Ordering::Equal => 2, Ordering::Greater => 3 })
    }
}
impl Code for Natural {
    fn code(&self, h: u64) -> u64 {
        let mut h = h;
        for &l in self.to_limbs_asc().iter() {
            h = mix(h, l);
        }
        h
    }
}
impl Code for Integer {
    fn code(&self, h: u64) -> u64 { self.unsigned_abs().code(mix(h, if self.is_negative() { 1 } else { 0 })) }
}
impl Code for Rational {
    fn code(&self, h: u64) -> u64 { self.denominator().code(self.numerator().code(h)) }
}
impl Code for Float {
    fn code(&self, h: u64) -> u64 {
        match self {
            Float::NaN => mix(h, 1),
            Float::Infinity(s) => mix(h, if *s { 2 } else { 3 }),
            Float::Zero(s) => mix(h, if *s { 4 } else { 5 }),
            Float::Finite { sign, exponent, significand, .. } => {
                significand.code(mix(mix(h, if *sign { 6 } else { 7 }), *exponent as u64))
            }
        }
    }
}
impl Code for BigExponentFloat {
    fn code(&self, h: u64) -> u64 {
        match self {
            BigExponentFloat::Small { float, .. } => float.code(h),
            BigExponentFloat::Large { sign, exponent, significand, .. } => {
                let (low, _) = exponent.unsigned_abs().low_u128();
                let low = if exponent.is_negative() { (low as u64).wrapping_neg() } else { low as u64 };
                significand.code(mix(mix(h, if *sign { 6 } else { 7 }), low))
            }
        }
    }
}
impl Code for String {
    fn code(&self, h: u64) -> u64 {
        let mut h = h;
        for &b in self.as_bytes().iter() {
            h = mix(h, b as u64);
        }
        h
    }
}
impl Code for Vec<u64> {
    fn code(&self, h: u64) -> u64 {
        let mut h = h;
        for &l in self.iter() {
            h = mix(h, l);
        }
        h
    }
}
impl Code for Vec<u8> {
    fn code(&self, h: u64) -> u64 { h }
}
impl<T: Code> Code for Result<T, ()> {
    fn code(&self, h: u64) -> u64 {
        match self { Err(_) => mix(h, 0), Ok(x) => x.code(h) }
    }
}
impl<T: Code> Code for Option<T> {
    fn code(&self, h: u64) -> u64 {
        match self { None => mix(h, 0), Some(x) => x.code(h) }
    }
}
impl<A: Code, B: Code> Code for (A, B) {
    fn code(&self, h: u64) -> u64 { self.1.code(self.0.code(h)) }
}
impl<A: Code, B: Code, C: Code> Code for (A, B, C) {
    fn code(&self, h: u64) -> u64 { self.2.code(self.1.code(self.0.code(h))) }
}
impl<A: Code, B: Code, C: Code, D: Code> Code for (A, B, C, D) {
    fn code(&self, h: u64) -> u64 { self.3.code(self.2.code(self.1.code(self.0.code(h)))) }
}

/// What to do: only hash, or time with samples of at least `sample` nanoseconds.
#[derive(Clone, Copy)]
pub struct Plan<'a> {
    pub sample: u64,
    pub samples: usize,
    /// What the names have to start with.
    pub only: &'a str,
}

/// How many operands of `s` bits to take.
pub fn count_of(s: u64) -> usize {
    let few = if s <= 1024 { 16 } else if s <= 16384 { 4 } else { 2 };
    let many = match std::env::var("LIMBS") { Ok(t) => t.parse::<usize>().unwrap(), Err(_) => 0 } / (s as usize / 64 + 1);
    if many > few { many } else { few }
}

/// Reads `SAMPLE_NS SAMPLES ONLY SIZE...` from the command line and hands each size's operands to `run`. `-` for `ONLY` is everything.
pub fn main_with(light: bool, run: fn(Plan<'_>, &Pool)) {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        println!("usage: SAMPLE_NS SAMPLES ONLY SIZE...");
        return;
    }
    let sample = args[1].parse::<u64>().unwrap();
    let samples = args[2].parse::<u64>().unwrap() as usize;
    let only = if args[3] == "-" { "" } else { args[3].as_str() };
    for i in 4..args.len() {
        let s = args[i].parse::<u64>().unwrap();
        let p = pool(s, count_of(s), light);
        run(Plan { sample, samples, only }, &p);
    }
}

/// Runs `f` on every operand and prints `id size hash best median`, in nanoseconds for each call.
pub fn time<T: Code, F: Fn(usize) -> T + Drop>(plan: Plan<'_>, id: &str, p: &Pool, f: F) {
    if !id.starts_with(plan.only) {
        return;
    }
    let count = if p.count == 0 { 1 } else { p.count };
    let mut h: u64 = 0;
    for i in 0..count {
        h = f(i).code(h);
    }
    if plan.samples == 0 {
        println!("{} {} {:016x} 0 0", id, p.s, h);
        return;
    }
    // Enough rounds over the operands for one sample.
    let mut rounds: u64 = 1;
    loop {
        let start = Instant::now();
        for _ in 0..rounds {
            for i in 0..count {
                black_box(f(black_box(i)));
            }
        }
        let ns = start.elapsed().as_nanos() as u64;
        if ns >= plan.sample || rounds >= 1 << 30 {
            break;
        }
        rounds = if ns * 8 < plan.sample { rounds * 8 } else { rounds * 2 };
    }
    let mut all: Vec<f64> = Vec::new();
    for _ in 0..plan.samples {
        let start = Instant::now();
        for _ in 0..rounds {
            for i in 0..count {
                black_box(f(black_box(i)));
            }
        }
        let ns = start.elapsed().as_nanos() as f64 / (rounds as f64 * count as f64);
        // In order.
        let mut k = all.len();
        all.push(ns);
        while k > 0 && all[k - 1] > ns {
            all[k] = all[k - 1];
            k -= 1;
        }
        all[k] = ns;
    }
    println!("{} {} {:016x} {:.2} {:.2}", id, p.s, h, all[0], all[all.len() / 2]);
}

/// Times for loops that the caller writes, one operand after the other: `print` gives the averages over the operands.
#[derive(Drop)]
pub struct Tally {
    pub h: u64,
    /// Calls for each sample, right for the first operand.
    pub rounds: u64,
    sample: u64,
    samples: usize,
    ready: bool,
    all: Vec<f64>,
    best: f64,
    median: f64,
    operands: u64,
}

impl Tally {
    pub fn new(plan: Plan<'_>) -> Tally {
        Tally { h: 0, rounds: 1, sample: plan.sample, samples: plan.samples, ready: false, all: Vec::new(), best: 0.0, median: 0.0, operands: 0 }
    }

    pub fn hash(&mut self, h: u64) {
        self.h = h;
        self.operands += 1;
    }

    /// Whether the current operand needs another sample.
    pub fn more(&mut self) -> bool {
        if self.all.len() < self.samples {
            return true;
        }
        if self.samples > 0 {
            self.best += self.all[0];
            self.median += self.all[self.all.len() / 2];
        }
        self.all = Vec::new();
        false
    }

    pub fn add(&mut self, ns: u64) {
        if !self.ready {
            if ns < self.sample && self.rounds < 1 << 30 {
                self.rounds = if ns < self.sample / 8 { self.rounds * 8 } else { self.rounds * 2 };
                return;
            }
            self.ready = true;
        }
        let ns = ns as f64 / self.rounds as f64;
        let mut k = self.all.len();
        self.all.push(ns);
        while k > 0 && self.all[k - 1] > ns {
            self.all[k] = self.all[k - 1];
            k -= 1;
        }
        self.all[k] = ns;
    }

    pub fn print(&self, id: &str, p: &Pool) {
        let n = if self.operands == 0 { 1.0 } else { self.operands as f64 };
        println!("{} {} {:016x} {:.2} {:.2}", id, p.s, self.h, self.best / n, self.median / n);
    }
}
