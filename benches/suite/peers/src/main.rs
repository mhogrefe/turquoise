// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

// Written by benches/generate/gen.py.

//! The suite's operations as GMP and MPFR do them, on the same operands. Results go to variables that exist already, as is usual with
//! these libraries, so that no memory is allocated in most calls. No header of either library is needed.

#![allow(clippy::all, unused_unsafe, unused_mut, unused_variables, unused_must_use, dead_code)]
use std::hint::black_box;
use std::os::raw::{c_int, c_long, c_void};
use std::time::Instant;

type P = *mut c_void;
#[repr(C)]
#[derive(Clone, Copy)]
struct Mpfr { prec: c_long, sign: c_int, exp: c_long, d: *mut u64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct Mpz { alloc: c_int, size: c_int, d: *mut u64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct Mpq { num: Mpz, den: Mpz }

macro_rules! ptr { ($x:expr) => { &$x as *const _ as P } }

struct Out { r: Mpfr, s: Mpfr, rh: Mpfr, t0: Mpfr, tp: Mpfr, t1: Mpfr, t2: Mpfr, t3: Mpfr, rz: Mpz, sz: Mpz, rq: Mpq, buf: Vec<u8>, exp: i64, l0: Vec<u64>, l1: Vec<u64> }

fn next(state: &mut u64) -> u64 {
    // xorshift64
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

fn mpz() -> Mpz { unsafe { let z = std::mem::zeroed::<Mpz>(); mpz_init(ptr!(z)); z } }
fn mpfr(prec: u64) -> Mpfr { unsafe { let x = std::mem::zeroed::<Mpfr>(); mpfr_init2(ptr!(x), prec as i64); x } }
fn mpq() -> Mpq { unsafe { let q = std::mem::zeroed::<Mpq>(); mpq_init(ptr!(q)); q } }
fn of_limbs(xs: &[u64]) -> Mpz { unsafe { let z = mpz(); mpz_import(ptr!(z), xs.len() as i64, -1, 8, 0, 0, xs.as_ptr() as P); z } }
/// `n / 2^s`, rounded down.
fn high(n: &Mpz, s: u64) -> Mpz { unsafe { let z = mpz(); mpz_tdiv_q_2exp(ptr!(z), ptr!(*n), s as i64); z } }

fn digits(state: &mut u64, bits: u64) -> Mpz {
    let n = ((bits - 1) / 64 + 1) as usize;
    let mut xs: Vec<u64> = (0..n).map(|_| next(state)).collect();
    if bits % 64 != 0 { xs[n - 1] &= (1u64 << (bits % 64)) - 1; }
    xs[n - 1] |= 1u64 << ((bits - 1) % 64);
    of_limbs(&xs)
}
fn limbs(z: &Mpz) -> &[u64] { unsafe { if z.size == 0 { &[] } else { std::slice::from_raw_parts(z.d, z.size.unsigned_abs() as usize) } } }
fn copy(z: &Mpz) -> Mpz { of_limbs(limbs(z)) }
fn negative(z: &Mpz) -> Mpz { unsafe { let r = mpz(); mpz_neg(ptr!(r), ptr!(*z)); r } }
fn product(x: &Mpz, y: &Mpz) -> Mpz { unsafe { let r = mpz(); mpz_mul(ptr!(r), ptr!(*x), ptr!(*y)); r } }
fn less(x: &Mpz, y: &Mpz) -> bool { limbs(x).iter().rev().cmp(limbs(y).iter().rev()).is_lt() }
fn residue(x: &Mpz, m: &Mpz) -> Mpz { unsafe { let r = mpz(); mpz_fdiv_r(ptr!(r), ptr!(*x), ptr!(*m)); r } }
fn fraction(n: &Mpz, d: &Mpz) -> Mpq { unsafe { let q = mpq(); mpq_set_num(ptr!(q), ptr!(*n)); mpq_set_den(ptr!(q), ptr!(*d)); mpq_canonicalize(ptr!(q)); q } }
fn float_of(n: &Mpz, prec: u64, e: i64) -> Mpfr { unsafe { let x = mpfr(prec); mpfr_set_z_2exp(ptr!(x), ptr!(*n), e, 0); x } }
fn text(buf: &[u8]) -> Vec<u8> { let n = buf.iter().position(|&b| b == 0).unwrap(); buf[..n + 1].to_vec() }
fn decimal(z: &Mpz) -> Vec<u8> {
    let mut buf = vec![0u8; limbs(z).len() * 20 + 3];
    unsafe { mpz_get_str(buf.as_mut_ptr() as P, 10, ptr!(*z)); }
    text(&buf)
}
// `x`, from 1 to 2, in a base, to the last digit that matters.
fn numeral(x: &Mpfr, base: i64, prefix: &str, buf: &mut Vec<u8>) -> Vec<u8> {
    let mut e = 0i64;
    unsafe { mpfr_get_str(buf.as_mut_ptr() as P, ptr!(e), base, 0, ptr!(*x), 0); }
    let t = text(buf);
    let mut r = prefix.as_bytes().to_vec();
    r.push(t[0]);
    r.push(b'.');
    r.extend_from_slice(&t[1..]);
    r
}

#[derive(Default)]
struct Pool {
    s: u64, count: usize,
    a: Vec<Mpz>, b: Vec<Mpz>, c: Vec<Mpz>, d: Vec<Mpz>, m: Vec<Mpz>, u: Vec<Mpz>, v: Vec<Mpz>, ab: Vec<Mpz>, aa: Vec<Mpz>, hi: Vec<Mpz>, lo: Vec<Mpz>, a2: Vec<Mpz>,
    i: Vec<Mpz>, j: Vec<Mpz>, k: Vec<Mpz>, ij: Vec<Mpz>, ia: Vec<Mpz>, i2: Vec<Mpz>, l: Vec<Mpz>,
    p: Vec<Mpq>, q: Vec<Mpq>, g: Vec<Mpq>, h: Vec<Mpq>, p2: Vec<Mpq>, px: Vec<Mpq>,
    x: Vec<Mpfr>, y: Vec<Mpfr>, z: Vec<Mpfr>, w: Vec<Mpfr>, f: Vec<Mpfr>, t: Vec<Mpfr>, n: Vec<Mpfr>, x2: Vec<Mpfr>,
    sa: Vec<Vec<u8>>, si: Vec<Vec<u8>>, sx: Vec<Vec<u8>>, hx: Vec<Vec<u8>>, fd: Vec<f64>, ff: Vec<f32>, la: Vec<Vec<u64>>, lb: Vec<Vec<u64>>, lc: Vec<Vec<u64>>, lz: Vec<Vec<u64>>,
}

// The same operands as `common::pool` makes, drawn in the same order.
fn pool(s: u64, count: usize, light: bool, o: &mut Out) -> Pool {
    let e = 1 - s as i64;
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut r = Pool { s, count, ..Default::default() };
    for _ in 0..count {
        let a = digits(&mut state, s);
        let b = digits(&mut state, s);
        let c = digits(&mut state, 2 * s);
        let d = digits(&mut state, s / 2);
        let m = digits(&mut state, s);
        unsafe { mpz_setbit(ptr!(m), 0); }
        let (hi, lo) = if less(&a, &b) { (copy(&b), copy(&a)) } else { (copy(&a), copy(&b)) };
        r.la.push(limbs(&hi).to_vec());
        r.lb.push(limbs(&lo).to_vec());
        r.lc.push(limbs(&c).to_vec());
        r.lz.push(vec![0; limbs(&a).len()]);
        r.aa.push(product(&a, &a));
        r.ab.push(product(&a, &b));
        r.a2.push(copy(&a));
        if !light {
            r.ia.push(copy(&a));
            r.i2.push(negative(&a));
            r.l.push(digits(&mut state, 10));
            let one = of_limbs(&[1]);
            unsafe { mpz_mul_2exp(ptr!(one), ptr!(one), s as i64 - 1); }
            r.px.push(fraction(&a, &one));
            let x = float_of(&a, s, e);
            r.sa.push(decimal(&a));
            r.si.push(decimal(&negative(&a)));
            r.sx.push(numeral(&x, 10, "", &mut o.buf));
            r.hx.push(numeral(&x, 16, "0x", &mut o.buf));
            r.fd.push(unsafe { mpfr_get_d(ptr!(x), 0) });
            r.ff.push(unsafe { mpfr_get_flt(ptr!(x), 0) });
            r.x.push(x);
            r.x2.push(float_of(&a, s, e));
            r.u.push(residue(&a, &m));
            r.v.push(residue(&b, &m));
            r.i.push(negative(&a));
            r.j.push(copy(&b));
            r.k.push(negative(&c));
            r.ij.push(negative(&product(&a, &b)));
            r.p.push(fraction(&a, &b));
            r.p2.push(fraction(&a, &b));
            r.q.push(fraction(&m, &high(&c, s)));
            r.g.push(fraction(&hi, &lo));
            r.h.push(fraction(&lo, &hi));
            r.y.push(float_of(&b, s, e));
            r.z.push(float_of(&m, s, e));
            r.w.push(float_of(&digits(&mut state, s), s, e));
            r.f.push(float_of(&a, s, e - 1));
            r.t.push(float_of(&a, s, e + (s / 2) as i64));
            r.n.push(float_of(&a, s, 0));
        }
        r.hi.push(hi);
        r.lo.push(lo);
        r.a.push(a);
        r.b.push(b);
        r.c.push(c);
        r.d.push(d);
        r.m.push(m);
    }
    r
}

fn mix(h: u64, x: u64) -> u64 { h.wrapping_mul(0x100000001b3).wrapping_add(x) }
trait Code { fn code(&self, h: u64) -> u64; }
struct Fl(*const Mpfr);
struct Nat(*const Mpz);
struct Int(*const Mpz);
struct Rat(*const Mpq);
/// A result that isn't compared.
struct Any;
struct Ord3(i32);
fn ord(e: c_int) -> Ord3 { Ord3(e.signum()) }
// The two halves of what `mpfr_sin_cos` returns: 0 for exact, 1 for above, 2 for below.
fn two(e: c_int) -> Ord3 { Ord3(match e { 0 => 0, 1 => 1, _ => -1 }) }
impl Code for Ord3 { fn code(&self, h: u64) -> u64 { mix(h, (self.0 + 2) as u64) } }
impl Code for Any { fn code(&self, _h: u64) -> u64 { 0 } }
impl Code for bool { fn code(&self, h: u64) -> u64 { mix(h, *self as u64) } }
impl Code for f64 { fn code(&self, h: u64) -> u64 { mix(h, self.to_bits()) } }
impl Code for f32 { fn code(&self, h: u64) -> u64 { mix(h, self.to_bits() as u64) } }
impl Code for Nat { fn code(&self, h: u64) -> u64 { limbs(unsafe { &*self.0 }).iter().fold(h, |h, &l| mix(h, l)) } }
impl Code for Int { fn code(&self, h: u64) -> u64 { let z = unsafe { &*self.0 }; Nat(z).code(mix(h, (z.size < 0) as u64)) } }
impl Code for Rat { fn code(&self, h: u64) -> u64 { let q = unsafe { &*self.0 }; Nat(&q.den).code(Int(&q.num).code(h)) } }
impl Code for Fl {
    fn code(&self, h: u64) -> u64 {
        let x = unsafe { &*self.0 };
        // The exponents of zero, NaN and the infinities are the three least.
        match x.exp.wrapping_sub(i64::MIN) {
            1 => return mix(h, if x.sign > 0 { 4 } else { 5 }),
            2 => return mix(h, 1),
            3 => return mix(h, if x.sign > 0 { 2 } else { 3 }),
            _ => {}
        }
        let h = mix(mix(h, if x.sign > 0 { 6 } else { 7 }), x.exp as u64);
        let l = unsafe { std::slice::from_raw_parts(x.d, ((x.prec - 1) / 64 + 1) as usize) };
        l.iter().fold(h, |h, &l| mix(h, l))
    }
}
impl<A: Code, B: Code> Code for (A, B) { fn code(&self, h: u64) -> u64 { self.1.code(self.0.code(h)) } }
impl<A: Code, B: Code, C: Code, D: Code> Code for (A, B, C, D) { fn code(&self, h: u64) -> u64 { self.3.code(self.2.code(self.1.code(self.0.code(h)))) } }

struct Plan { sample: u64, samples: usize, only: String }

/// The same loop as `common::time`.
fn time<T: Code>(l: &Plan, id: &str, p: &Pool, mut f: impl FnMut(usize) -> T) {
    if !id.starts_with(&l.only) { return; }
    let mut h = 0;
    for i in 0..p.count { h = f(i).code(h); }
    if l.samples == 0 { println!("{} {} {:016x} 0 0", id, p.s, h); return; }
    let mut rounds = 1u64;
    let mut run = |rounds: u64| { let t = Instant::now(); for _ in 0..rounds { for i in 0..p.count { black_box(f(black_box(i))); } } t.elapsed().as_nanos() as u64 };
    loop {
        let ns = run(rounds);
        if ns >= l.sample || rounds >= 1 << 30 { break; }
        rounds *= if ns * 8 < l.sample { 8 } else { 2 };
    }
    let mut all: Vec<f64> = (0..l.samples).map(|_| run(rounds) as f64 / (rounds as f64 * p.count as f64)).collect();
    all.sort_by(|a, b| a.total_cmp(b));
    println!("{} {} {:016x} {:.2} {:.2}", id, p.s, h, all[0], all[all.len() / 2]);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 { println!("usage: SAMPLE_NS SAMPLES ONLY SIZE..."); return; }
    let l = Plan { sample: args[1].parse().unwrap(), samples: args[2].parse().unwrap(), only: if args[3] == "-" { String::new() } else { args[3].clone() } };
    for a in &args[4..] {
        let s: u64 = a.parse().unwrap();
        let w = s + 64;
        let mut o = Out { r: mpfr(s), s: mpfr(s), rh: mpfr(s / 2), t0: mpfr(s), tp: mpfr(s), t1: mpfr(w), t2: mpfr(w), t3: mpfr(w), rz: mpz(), sz: mpz(), rq: mpq(), buf: vec![0; s as usize + 64], exp: 0, l0: vec![0; s as usize / 16 + 8], l1: vec![0; s as usize / 16 + 8] };
        let few = if s <= 1024 { 16 } else if s <= 16384 { 4 } else { 2 };
        let many = std::env::var("LIMBS").map_or(0, |t| t.parse::<usize>().unwrap()) / (s as usize / 64 + 1);
        let p = pool(s, few.max(many), false, &mut o);
        run(&l, &p, &mut o);
    }
}

extern "C" {
    #[link_name = "mpfr_abs"] fn mpfr_abs(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_acos"] fn mpfr_acos(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_acosh"] fn mpfr_acosh(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_acospi"] fn mpfr_acospi(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_acosu"] fn mpfr_acosu(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_add"] fn mpfr_add(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_add_q"] fn mpfr_add_q(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_agm"] fn mpfr_agm(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_asin"] fn mpfr_asin(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_asinh"] fn mpfr_asinh(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_asinpi"] fn mpfr_asinpi(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_asinu"] fn mpfr_asinu(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_atan"] fn mpfr_atan(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_atan2"] fn mpfr_atan2(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_atan2pi"] fn mpfr_atan2pi(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_atan2u"] fn mpfr_atan2u(a0: P, a1: P, a2: P, a3: i64, a4: i64) -> c_int;
    #[link_name = "mpfr_atanh"] fn mpfr_atanh(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_atanpi"] fn mpfr_atanpi(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_atanu"] fn mpfr_atanu(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_cmp"] fn mpfr_cmp(a0: P, a1: P) -> c_int;
    #[link_name = "mpfr_cmp_d"] fn mpfr_cmp_d(a0: P, a1: f64) -> c_int;
    #[link_name = "mpfr_cmp_q"] fn mpfr_cmp_q(a0: P, a1: P) -> c_int;
    #[link_name = "mpfr_cmp_si"] fn mpfr_cmp_si(a0: P, a1: i64) -> c_int;
    #[link_name = "mpfr_cmp_ui"] fn mpfr_cmp_ui(a0: P, a1: i64) -> c_int;
    #[link_name = "mpfr_cmp_z"] fn mpfr_cmp_z(a0: P, a1: P) -> c_int;
    #[link_name = "mpfr_cmpabs"] fn mpfr_cmpabs(a0: P, a1: P) -> c_int;
    #[link_name = "mpfr_const_log2"] fn mpfr_const_log2(a0: P, a1: i64) -> c_int;
    #[link_name = "mpfr_const_pi"] fn mpfr_const_pi(a0: P, a1: i64) -> c_int;
    #[link_name = "mpfr_cos"] fn mpfr_cos(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_cosh"] fn mpfr_cosh(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_cospi"] fn mpfr_cospi(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_cosu"] fn mpfr_cosu(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_cot"] fn mpfr_cot(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_coth"] fn mpfr_coth(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_csc"] fn mpfr_csc(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_csch"] fn mpfr_csch(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_div"] fn mpfr_div(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_div_2si"] fn mpfr_div_2si(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_div_2ui"] fn mpfr_div_2ui(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_div_q"] fn mpfr_div_q(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_div_ui"] fn mpfr_div_ui(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_equal_p"] fn mpfr_equal_p(a0: P, a1: P) -> c_int;
    #[link_name = "mpfr_exp"] fn mpfr_exp(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_exp10"] fn mpfr_exp10(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_exp10m1"] fn mpfr_exp10m1(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_exp2"] fn mpfr_exp2(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_exp2m1"] fn mpfr_exp2m1(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_expm1"] fn mpfr_expm1(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_fma"] fn mpfr_fma(a0: P, a1: P, a2: P, a3: P, a4: i64) -> c_int;
    #[link_name = "mpfr_fmma"] fn mpfr_fmma(a0: P, a1: P, a2: P, a3: P, a4: P, a5: i64) -> c_int;
    #[link_name = "mpfr_fmms"] fn mpfr_fmms(a0: P, a1: P, a2: P, a3: P, a4: P, a5: i64) -> c_int;
    #[link_name = "mpfr_fms"] fn mpfr_fms(a0: P, a1: P, a2: P, a3: P, a4: i64) -> c_int;
    #[link_name = "mpfr_frac"] fn mpfr_frac(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_free_cache"] fn mpfr_free_cache();
    #[link_name = "mpfr_get_d"] fn mpfr_get_d(a0: P, a1: i64) -> f64;
    #[link_name = "mpfr_get_exp"] fn mpfr_get_exp(a0: P) -> i64;
    #[link_name = "mpfr_get_flt"] fn mpfr_get_flt(a0: P, a1: i64) -> f32;
    #[link_name = "mpfr_get_prec"] fn mpfr_get_prec(a0: P) -> i64;
    #[link_name = "mpfr_get_str"] fn mpfr_get_str(a0: P, a1: P, a2: i64, a3: i64, a4: P, a5: i64) -> i64;
    #[link_name = "mpfr_get_z"] fn mpfr_get_z(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_inf_p"] fn mpfr_inf_p(a0: P) -> c_int;
    #[link_name = "mpfr_init2"] fn mpfr_init2(a0: P, a1: i64);
    #[link_name = "mpfr_integer_p"] fn mpfr_integer_p(a0: P) -> c_int;
    #[link_name = "mpfr_log"] fn mpfr_log(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_log10"] fn mpfr_log10(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_log10p1"] fn mpfr_log10p1(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_log1p"] fn mpfr_log1p(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_log2"] fn mpfr_log2(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_log2p1"] fn mpfr_log2p1(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_log_ui"] fn mpfr_log_ui(a0: P, a1: i64, a2: i64) -> c_int;
    #[link_name = "mpfr_max"] fn mpfr_max(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_min"] fn mpfr_min(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_min_prec"] fn mpfr_min_prec(a0: P) -> i64;
    #[link_name = "mpfr_modf"] fn mpfr_modf(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_mul"] fn mpfr_mul(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_mul_2si"] fn mpfr_mul_2si(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_mul_2ui"] fn mpfr_mul_2ui(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_mul_q"] fn mpfr_mul_q(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_nan_p"] fn mpfr_nan_p(a0: P) -> c_int;
    #[link_name = "mpfr_neg"] fn mpfr_neg(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_nextabove"] fn mpfr_nextabove(a0: P);
    #[link_name = "mpfr_nextbelow"] fn mpfr_nextbelow(a0: P);
    #[link_name = "mpfr_number_p"] fn mpfr_number_p(a0: P) -> c_int;
    #[link_name = "mpfr_pow"] fn mpfr_pow(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_pow_si"] fn mpfr_pow_si(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_pow_ui"] fn mpfr_pow_ui(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_pow_z"] fn mpfr_pow_z(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_powr"] fn mpfr_powr(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_prec_round"] fn mpfr_prec_round(a0: P, a1: i64, a2: i64) -> c_int;
    #[link_name = "mpfr_rec_sqrt"] fn mpfr_rec_sqrt(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_regular_p"] fn mpfr_regular_p(a0: P) -> c_int;
    #[link_name = "mpfr_rint"] fn mpfr_rint(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_rint_round"] fn mpfr_rint_round(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_rint_roundeven"] fn mpfr_rint_roundeven(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_round"] fn mpfr_round(a0: P, a1: P) -> c_int;
    #[link_name = "mpfr_sec"] fn mpfr_sec(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_sech"] fn mpfr_sech(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_set"] fn mpfr_set(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_set_d"] fn mpfr_set_d(a0: P, a1: f64, a2: i64) -> c_int;
    #[link_name = "mpfr_set_flt"] fn mpfr_set_flt(a0: P, a1: f32, a2: i64) -> c_int;
    #[link_name = "mpfr_set_inf"] fn mpfr_set_inf(a0: P, a1: i64);
    #[link_name = "mpfr_set_nan"] fn mpfr_set_nan(a0: P);
    #[link_name = "mpfr_set_prec"] fn mpfr_set_prec(a0: P, a1: i64);
    #[link_name = "mpfr_set_q"] fn mpfr_set_q(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_set_si"] fn mpfr_set_si(a0: P, a1: i64, a2: i64) -> c_int;
    #[link_name = "mpfr_set_ui"] fn mpfr_set_ui(a0: P, a1: i64, a2: i64) -> c_int;
    #[link_name = "mpfr_set_ui_2exp"] fn mpfr_set_ui_2exp(a0: P, a1: i64, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_set_z"] fn mpfr_set_z(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_set_z_2exp"] fn mpfr_set_z_2exp(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_set_zero"] fn mpfr_set_zero(a0: P, a1: i64);
    #[link_name = "mpfr_signbit"] fn mpfr_signbit(a0: P) -> c_int;
    #[link_name = "mpfr_sin"] fn mpfr_sin(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_sin_cos"] fn mpfr_sin_cos(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_sinh"] fn mpfr_sinh(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_sinh_cosh"] fn mpfr_sinh_cosh(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_sinpi"] fn mpfr_sinpi(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_sinu"] fn mpfr_sinu(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_sqr"] fn mpfr_sqr(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_sqrt"] fn mpfr_sqrt(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_strtofr"] fn mpfr_strtofr(a0: P, a1: P, a2: P, a3: i64, a4: i64) -> c_int;
    #[link_name = "mpfr_sub"] fn mpfr_sub(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_sub_q"] fn mpfr_sub_q(a0: P, a1: P, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_tan"] fn mpfr_tan(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_tanh"] fn mpfr_tanh(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_tanpi"] fn mpfr_tanpi(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "mpfr_tanu"] fn mpfr_tanu(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_total_order_p"] fn mpfr_total_order_p(a0: P, a1: P) -> c_int;
    #[link_name = "mpfr_ui_div"] fn mpfr_ui_div(a0: P, a1: i64, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_ui_pow"] fn mpfr_ui_pow(a0: P, a1: i64, a2: P, a3: i64) -> c_int;
    #[link_name = "mpfr_ui_pow_ui"] fn mpfr_ui_pow_ui(a0: P, a1: i64, a2: i64, a3: i64) -> c_int;
    #[link_name = "mpfr_zero_p"] fn mpfr_zero_p(a0: P) -> c_int;
    #[link_name = "__gmpn_add_1"] fn mpn_add_1(a0: P, a1: P, a2: i64, a3: i64) -> i64;
    #[link_name = "__gmpn_add_n"] fn mpn_add_n(a0: P, a1: P, a2: P, a3: i64) -> i64;
    #[link_name = "__gmpn_addmul_1"] fn mpn_addmul_1(a0: P, a1: P, a2: i64, a3: i64) -> i64;
    #[link_name = "__gmpn_and_n"] fn mpn_and_n(a0: P, a1: P, a2: P, a3: i64);
    #[link_name = "__gmpn_cmp"] fn mpn_cmp(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "__gmpn_copyi"] fn mpn_copyi(a0: P, a1: P, a2: i64);
    #[link_name = "__gmpn_divrem_1"] fn mpn_divrem_1(a0: P, a1: i64, a2: P, a3: i64, a4: i64) -> i64;
    #[link_name = "__gmpn_ior_n"] fn mpn_ior_n(a0: P, a1: P, a2: P, a3: i64);
    #[link_name = "__gmpn_lshift"] fn mpn_lshift(a0: P, a1: P, a2: i64, a3: i64) -> i64;
    #[link_name = "__gmpn_mul_1"] fn mpn_mul_1(a0: P, a1: P, a2: i64, a3: i64) -> i64;
    #[link_name = "__gmpn_mul_n"] fn mpn_mul_n(a0: P, a1: P, a2: P, a3: i64);
    #[link_name = "__gmpn_rshift"] fn mpn_rshift(a0: P, a1: P, a2: i64, a3: i64) -> c_int;
    #[link_name = "__gmpn_sqr"] fn mpn_sqr(a0: P, a1: P, a2: i64);
    #[link_name = "__gmpn_sqrtrem"] fn mpn_sqrtrem(a0: P, a1: P, a2: P, a3: i64);
    #[link_name = "__gmpn_submul_1"] fn mpn_submul_1(a0: P, a1: P, a2: i64, a3: i64) -> i64;
    #[link_name = "__gmpn_tdiv_qr"] fn mpn_tdiv_qr(a0: P, a1: P, a2: i64, a3: P, a4: i64, a5: P, a6: i64);
    #[link_name = "__gmpn_xor_n"] fn mpn_xor_n(a0: P, a1: P, a2: P, a3: i64);
    #[link_name = "__gmpn_zero_p"] fn mpn_zero_p(a0: P, a1: i64) -> c_int;
    #[link_name = "__gmpq_abs"] fn mpq_abs(a0: P, a1: P);
    #[link_name = "__gmpq_add"] fn mpq_add(a0: P, a1: P, a2: P);
    #[link_name = "__gmpq_canonicalize"] fn mpq_canonicalize(a0: P);
    #[link_name = "__gmpq_cmp"] fn mpq_cmp(a0: P, a1: P) -> c_int;
    #[link_name = "__gmpq_div"] fn mpq_div(a0: P, a1: P, a2: P);
    #[link_name = "__gmpq_equal"] fn mpq_equal(a0: P, a1: P) -> c_int;
    #[link_name = "__gmpq_get_den"] fn mpq_get_den(a0: P, a1: P);
    #[link_name = "__gmpq_get_num"] fn mpq_get_num(a0: P, a1: P);
    #[link_name = "__gmpq_init"] fn mpq_init(a0: P);
    #[link_name = "__gmpq_inv"] fn mpq_inv(a0: P, a1: P);
    #[link_name = "__gmpq_mul"] fn mpq_mul(a0: P, a1: P, a2: P);
    #[link_name = "__gmpq_neg"] fn mpq_neg(a0: P, a1: P);
    #[link_name = "__gmpq_set"] fn mpq_set(a0: P, a1: P);
    #[link_name = "__gmpq_set_den"] fn mpq_set_den(a0: P, a1: P);
    #[link_name = "__gmpq_set_num"] fn mpq_set_num(a0: P, a1: P);
    #[link_name = "__gmpq_set_ui"] fn mpq_set_ui(a0: P, a1: i64, a2: i64);
    #[link_name = "__gmpq_set_z"] fn mpq_set_z(a0: P, a1: P);
    #[link_name = "__gmpq_sub"] fn mpq_sub(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_abs"] fn mpz_abs(a0: P, a1: P);
    #[link_name = "__gmpz_add"] fn mpz_add(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_add_ui"] fn mpz_add_ui(a0: P, a1: P, a2: i64);
    #[link_name = "__gmpz_and"] fn mpz_and(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_cdiv_qr"] fn mpz_cdiv_qr(a0: P, a1: P, a2: P, a3: P);
    #[link_name = "__gmpz_cdiv_r"] fn mpz_cdiv_r(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_clrbit"] fn mpz_clrbit(a0: P, a1: i64);
    #[link_name = "__gmpz_cmp"] fn mpz_cmp(a0: P, a1: P) -> c_int;
    #[link_name = "__gmpz_cmpabs"] fn mpz_cmpabs(a0: P, a1: P) -> c_int;
    #[link_name = "__gmpz_com"] fn mpz_com(a0: P, a1: P);
    #[link_name = "__gmpz_combit"] fn mpz_combit(a0: P, a1: i64);
    #[link_name = "__gmpz_divexact"] fn mpz_divexact(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_divisible_2exp_p"] fn mpz_divisible_2exp_p(a0: P, a1: i64) -> c_int;
    #[link_name = "__gmpz_export"] fn mpz_export(a0: P, a1: P, a2: i64, a3: i64, a4: i64, a5: i64, a6: P) -> i64;
    #[link_name = "__gmpz_fdiv_q_2exp"] fn mpz_fdiv_q_2exp(a0: P, a1: P, a2: i64);
    #[link_name = "__gmpz_fdiv_qr"] fn mpz_fdiv_qr(a0: P, a1: P, a2: P, a3: P);
    #[link_name = "__gmpz_fdiv_r"] fn mpz_fdiv_r(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_fits_slong_p"] fn mpz_fits_slong_p(a0: P) -> c_int;
    #[link_name = "__gmpz_fits_ulong_p"] fn mpz_fits_ulong_p(a0: P) -> c_int;
    #[link_name = "__gmpz_gcd"] fn mpz_gcd(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_get_si"] fn mpz_get_si(a0: P) -> i64;
    #[link_name = "__gmpz_get_str"] fn mpz_get_str(a0: P, a1: i64, a2: P) -> i64;
    #[link_name = "__gmpz_get_ui"] fn mpz_get_ui(a0: P) -> i64;
    #[link_name = "__gmpz_import"] fn mpz_import(a0: P, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: P);
    #[link_name = "__gmpz_init"] fn mpz_init(a0: P);
    #[link_name = "__gmpz_invert"] fn mpz_invert(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_ior"] fn mpz_ior(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_lcm"] fn mpz_lcm(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_mod"] fn mpz_mod(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_mul"] fn mpz_mul(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_mul_2exp"] fn mpz_mul_2exp(a0: P, a1: P, a2: i64);
    #[link_name = "__gmpz_neg"] fn mpz_neg(a0: P, a1: P);
    #[link_name = "__gmpz_pow_ui"] fn mpz_pow_ui(a0: P, a1: P, a2: i64);
    #[link_name = "__gmpz_powm"] fn mpz_powm(a0: P, a1: P, a2: P, a3: P);
    #[link_name = "__gmpz_scan1"] fn mpz_scan1(a0: P, a1: i64) -> i64;
    #[link_name = "__gmpz_set"] fn mpz_set(a0: P, a1: P);
    #[link_name = "__gmpz_set_si"] fn mpz_set_si(a0: P, a1: i64);
    #[link_name = "__gmpz_set_str"] fn mpz_set_str(a0: P, a1: P, a2: i64) -> c_int;
    #[link_name = "__gmpz_set_ui"] fn mpz_set_ui(a0: P, a1: i64);
    #[link_name = "__gmpz_setbit"] fn mpz_setbit(a0: P, a1: i64);
    #[link_name = "__gmpz_size"] fn mpz_size(a0: P) -> i64;
    #[link_name = "__gmpz_sizeinbase"] fn mpz_sizeinbase(a0: P, a1: i64) -> i64;
    #[link_name = "__gmpz_sqrt"] fn mpz_sqrt(a0: P, a1: P);
    #[link_name = "__gmpz_sqrtrem"] fn mpz_sqrtrem(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_sub"] fn mpz_sub(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_sub_ui"] fn mpz_sub_ui(a0: P, a1: P, a2: i64);
    #[link_name = "__gmpz_tdiv_q"] fn mpz_tdiv_q(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_tdiv_q_2exp"] fn mpz_tdiv_q_2exp(a0: P, a1: P, a2: i64);
    #[link_name = "__gmpz_tdiv_qr"] fn mpz_tdiv_qr(a0: P, a1: P, a2: P, a3: P);
    #[link_name = "__gmpz_tdiv_r"] fn mpz_tdiv_r(a0: P, a1: P, a2: P);
    #[link_name = "__gmpz_tdiv_r_2exp"] fn mpz_tdiv_r_2exp(a0: P, a1: P, a2: i64);
    #[link_name = "__gmpz_tstbit"] fn mpz_tstbit(a0: P, a1: i64) -> c_int;
    #[link_name = "__gmpz_xor"] fn mpz_xor(a0: P, a1: P, a2: P);
}

fn run_0(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.add", p, |i| unsafe { black_box(mpz_add(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, &p.b[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_1(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.increment", p, |i| unsafe { black_box(mpz_add_ui(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, 1)); Nat(&o.rz) });
}
fn run_2(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.decrement", p, |i| unsafe { black_box(mpz_sub_ui(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, 1)); Nat(&o.rz) });
}
fn run_3(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.sub", p, |i| unsafe { black_box(mpz_sub(&mut o.rz as *mut _ as P, &p.hi[i] as *const _ as P, &p.lo[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_4(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.checked_sub", p, |i| unsafe { black_box(mpz_sub(&mut o.rz as *mut _ as P, &p.hi[i] as *const _ as P, &p.lo[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_5(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.saturating_sub", p, |i| unsafe { black_box(mpz_sub(&mut o.rz as *mut _ as P, &p.hi[i] as *const _ as P, &p.lo[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_6(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.shl", p, |i| unsafe { black_box(mpz_mul_2exp(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, 37)); Nat(&o.rz) });
}
fn run_7(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.shr", p, |i| unsafe { black_box(mpz_tdiv_q_2exp(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, 37)); Nat(&o.rz) });
}
fn run_8(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.shl_i128", p, |i| unsafe { black_box(mpz_mul_2exp(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, 37)); Nat(&o.rz) });
}
fn run_9(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.shr_i128", p, |i| unsafe { black_box(mpz_tdiv_q_2exp(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, 37)); Nat(&o.rz) });
}
fn run_10(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.get_bit", p, |i| unsafe { let e = mpz_tstbit(&p.a[i] as *const _ as P, p.s as i64 / 2); e != 0 });
}
fn run_11(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.set_bit", p, |i| unsafe { mpz_set(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P); black_box(mpz_setbit(&mut o.rz as *mut _ as P, p.s as i64 / 2)); Nat(&o.rz) });
}
fn run_12(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.clear_bit", p, |i| unsafe { mpz_set(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P); black_box(mpz_clrbit(&mut o.rz as *mut _ as P, p.s as i64 / 2)); Nat(&o.rz) });
}
fn run_13(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.assign_bit", p, |i| unsafe { mpz_set(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P); black_box(mpz_setbit(&mut o.rz as *mut _ as P, p.s as i64 / 2)); Nat(&o.rz) });
}
fn run_14(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.flip_bit", p, |i| unsafe { mpz_set(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P); black_box(mpz_combit(&mut o.rz as *mut _ as P, p.s as i64 / 2)); Nat(&o.rz) });
}
fn run_15(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.trailing_zeros", p, |i| unsafe { black_box(mpz_scan1(&p.a[i] as *const _ as P, 0)); Any });
}
fn run_16(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.to_digits_asc", p, |i| unsafe { black_box(mpz_get_str(o.buf.as_mut_ptr() as P, 10, &p.a[i] as *const _ as P)); Any });
}
fn run_17(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.to_digits_desc", p, |i| unsafe { black_box(mpz_get_str(o.buf.as_mut_ptr() as P, 10, &p.a[i] as *const _ as P)); Any });
}
fn run_18(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.from_digits_asc", p, |i| unsafe { black_box(mpz_set_str(&mut o.rz as *mut _ as P, p.sa[i].as_ptr() as P, 10)); Any });
}
fn run_19(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.from_digits_desc", p, |i| unsafe { black_box(mpz_set_str(&mut o.rz as *mut _ as P, p.sa[i].as_ptr() as P, 10)); Any });
}
fn run_20(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.div", p, |i| unsafe { black_box(mpz_tdiv_q(&mut o.rz as *mut _ as P, &p.c[i] as *const _ as P, &p.a[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_21(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.rem", p, |i| unsafe { black_box(mpz_tdiv_r(&mut o.rz as *mut _ as P, &p.c[i] as *const _ as P, &p.a[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_22(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.div_rem", p, |i| unsafe { black_box(mpz_tdiv_qr(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.c[i] as *const _ as P, &p.a[i] as *const _ as P)); (Nat(&o.rz), Nat(&o.sz)) });
}
fn run_23(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.mod_op", p, |i| unsafe { black_box(mpz_mod(&mut o.rz as *mut _ as P, &p.c[i] as *const _ as P, &p.a[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_24(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.div_mod", p, |i| unsafe { black_box(mpz_fdiv_qr(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.c[i] as *const _ as P, &p.a[i] as *const _ as P)); (Nat(&o.rz), Nat(&o.sz)) });
}
fn run_25(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.div_round", p, |i| unsafe { mpz_tdiv_qr(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.c[i] as *const _ as P, &p.a[i] as *const _ as P); mpz_mul_2exp(&mut o.sz as *mut _ as P, &mut o.sz as *mut _ as P, 1); black_box(mpz_cmp(&mut o.sz as *mut _ as P, &p.a[i] as *const _ as P)); Any });
}
fn run_26(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.gcd", p, |i| unsafe { black_box(mpz_gcd(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, &p.b[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_27(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.lcm", p, |i| unsafe { black_box(mpz_lcm(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, &p.b[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_28(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.to_limbs_asc", p, |i| unsafe { black_box(mpz_export(o.buf.as_mut_ptr() as P, &mut o.exp as *mut _ as P, -1, 8, 0, 0, &p.a[i] as *const _ as P)); Any });
}
fn run_29(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.limb_count", p, |i| unsafe { black_box(mpz_size(&p.a[i] as *const _ as P)); Any });
}
fn run_30(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.significant_bits", p, |i| unsafe { black_box(mpz_sizeinbase(&p.a[i] as *const _ as P, 2)); Any });
}
fn run_31(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.from_owned_limbs_asc", p, |i| unsafe { black_box(mpz_import(&mut o.rz as *mut _ as P, p.la[i].len() as i64, -1, 8, 0, 0, p.la[i].as_ptr() as P)); Any });
}
fn run_32(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.clone", p, |i| unsafe { black_box(mpz_set(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_33(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.eq", p, |i| unsafe { black_box(mpz_cmp(&p.a[i] as *const _ as P, &p.a2[i] as *const _ as P)); Any });
}
fn run_34(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.partial_cmp", p, |i| unsafe { let e = mpz_cmp(&p.a[i] as *const _ as P, &p.a2[i] as *const _ as P); ord(e) });
}
fn run_35(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.cmp", p, |i| unsafe { let e = mpz_cmp(&p.a[i] as *const _ as P, &p.a2[i] as *const _ as P); ord(e) });
}
fn run_36(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.mul", p, |i| unsafe { black_box(mpz_mul(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, &p.b[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_37(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.square", p, |i| unsafe { black_box(mpz_mul(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, &p.a[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_38(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.pow", p, |i| unsafe { black_box(mpz_pow_ui(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, 10)); Nat(&o.rz) });
}
fn run_39(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.mod_power_of_two", p, |i| unsafe { black_box(mpz_tdiv_r_2exp(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, p.s as i64 / 2)); Nat(&o.rz) });
}
fn run_40(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.divisible_by_power_of_two", p, |i| unsafe { let e = mpz_divisible_2exp_p(&p.a[i] as *const _ as P, p.s as i64 / 2); e != 0 });
}
fn run_41(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.floor_sqrt", p, |i| unsafe { black_box(mpz_sqrt(&mut o.rz as *mut _ as P, &p.c[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_42(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.ceiling_sqrt", p, |i| unsafe { black_box(mpz_sqrtrem(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.c[i] as *const _ as P)); Any });
}
fn run_43(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.checked_sqrt", p, |i| unsafe { black_box(mpz_sqrtrem(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.aa[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_44(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.sqrt_rem", p, |i| unsafe { black_box(mpz_sqrtrem(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.c[i] as *const _ as P)); (Nat(&o.rz), Nat(&o.sz)) });
}
fn run_45(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.decimal_string", p, |i| unsafe { black_box(mpz_get_str(o.buf.as_mut_ptr() as P, 10, &p.a[i] as *const _ as P)); Any });
}
fn run_46(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.to_string_base", p, |i| unsafe { black_box(mpz_get_str(o.buf.as_mut_ptr() as P, 10, &p.a[i] as *const _ as P)); Any });
}
fn run_47(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.from_string_base", p, |i| unsafe { black_box(mpz_set_str(&mut o.rz as *mut _ as P, p.sa[i].as_ptr() as P, 10)); Nat(&o.rz) });
}
fn run_48(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.fmt", p, |i| unsafe { black_box(mpz_get_str(o.buf.as_mut_ptr() as P, 10, &p.a[i] as *const _ as P)); Any });
}
fn run_49(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.from_str", p, |i| unsafe { black_box(mpz_set_str(&mut o.rz as *mut _ as P, p.sa[i].as_ptr() as P, 10)); Nat(&o.rz) });
}
fn run_50(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.bitand", p, |i| unsafe { black_box(mpz_and(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, &p.b[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_51(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.bitor", p, |i| unsafe { black_box(mpz_ior(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, &p.b[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_52(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.bitxor", p, |i| unsafe { black_box(mpz_xor(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P, &p.b[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_53(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.from_u64", p, |i| unsafe { black_box(mpz_set_ui(&mut o.rz as *mut _ as P, 12345678901)); Nat(&o.rz) });
}
fn run_54(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.checked_from_i64", p, |i| unsafe { black_box(mpz_set_si(&mut o.rz as *mut _ as P, 12345678901)); Nat(&o.rz) });
}
fn run_55(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "u64.convertible_from_natural", p, |i| unsafe { let e = mpz_fits_ulong_p(&p.a[i] as *const _ as P); e != 0 });
}
fn run_56(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "u64.checked_from_natural", p, |i| unsafe { mpz_fits_ulong_p(&p.a[i] as *const _ as P); black_box(mpz_get_ui(&p.a[i] as *const _ as P)); Any });
}
fn run_57(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "u64.wrapping_from_natural", p, |i| unsafe { black_box(mpz_get_ui(&p.a[i] as *const _ as P)); Any });
}
fn run_58(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "u64.overflowing_from_natural", p, |i| unsafe { mpz_fits_ulong_p(&p.a[i] as *const _ as P); black_box(mpz_get_ui(&p.a[i] as *const _ as P)); Any });
}
fn run_59(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "u64.saturating_from_natural", p, |i| unsafe { mpz_fits_ulong_p(&p.a[i] as *const _ as P); black_box(mpz_get_ui(&p.a[i] as *const _ as P)); Any });
}
fn run_60(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.div_exact", p, |i| unsafe { black_box(mpz_divexact(&mut o.rz as *mut _ as P, &p.ab[i] as *const _ as P, &p.b[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_61(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.div_exact", p, |i| unsafe { black_box(mpz_divexact(&mut o.rz as *mut _ as P, &p.ij[i] as *const _ as P, &p.j[i] as *const _ as P)); Int(&o.rz) });
}
fn run_62(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.add", p, |i| unsafe { black_box(mpz_add(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P, &p.j[i] as *const _ as P)); Int(&o.rz) });
}
fn run_63(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.sub", p, |i| unsafe { black_box(mpz_sub(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P, &p.j[i] as *const _ as P)); Int(&o.rz) });
}
fn run_64(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.mul", p, |i| unsafe { black_box(mpz_mul(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P, &p.j[i] as *const _ as P)); Int(&o.rz) });
}
fn run_65(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.shl", p, |i| unsafe { black_box(mpz_mul_2exp(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P, 37)); Int(&o.rz) });
}
fn run_66(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.shr", p, |i| unsafe { black_box(mpz_fdiv_q_2exp(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P, 37)); Int(&o.rz) });
}
fn run_67(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.checked_from", p, |i| unsafe { black_box(mpz_set(&mut o.rz as *mut _ as P, &p.j[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_68(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Natural.saturating_from", p, |i| unsafe { black_box(mpz_set(&mut o.rz as *mut _ as P, &p.j[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_69(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.div", p, |i| unsafe { black_box(mpz_tdiv_q(&mut o.rz as *mut _ as P, &p.k[i] as *const _ as P, &p.j[i] as *const _ as P)); Int(&o.rz) });
}
fn run_70(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.rem", p, |i| unsafe { black_box(mpz_tdiv_r(&mut o.rz as *mut _ as P, &p.k[i] as *const _ as P, &p.j[i] as *const _ as P)); Int(&o.rz) });
}
fn run_71(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.div_rem", p, |i| unsafe { black_box(mpz_tdiv_qr(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.k[i] as *const _ as P, &p.j[i] as *const _ as P)); (Int(&o.rz), Int(&o.sz)) });
}
fn run_72(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.div_round", p, |i| unsafe { mpz_tdiv_qr(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.k[i] as *const _ as P, &p.j[i] as *const _ as P); mpz_mul_2exp(&mut o.sz as *mut _ as P, &mut o.sz as *mut _ as P, 1); black_box(mpz_cmpabs(&mut o.sz as *mut _ as P, &p.j[i] as *const _ as P)); Any });
}
fn run_73(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.mod_op", p, |i| unsafe { black_box(mpz_fdiv_r(&mut o.rz as *mut _ as P, &p.k[i] as *const _ as P, &p.j[i] as *const _ as P)); Int(&o.rz) });
}
fn run_74(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.div_mod", p, |i| unsafe { black_box(mpz_fdiv_qr(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.k[i] as *const _ as P, &p.j[i] as *const _ as P)); (Int(&o.rz), Int(&o.sz)) });
}
fn run_75(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.ceiling_mod", p, |i| unsafe { black_box(mpz_cdiv_r(&mut o.rz as *mut _ as P, &p.k[i] as *const _ as P, &p.j[i] as *const _ as P)); Int(&o.rz) });
}
fn run_76(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.ceiling_div_mod", p, |i| unsafe { black_box(mpz_cdiv_qr(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.k[i] as *const _ as P, &p.j[i] as *const _ as P)); (Int(&o.rz), Int(&o.sz)) });
}
fn run_77(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.from_sign_and_abs", p, |i| unsafe { black_box(mpz_neg(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P)); Int(&o.rz) });
}
fn run_78(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.abs", p, |i| unsafe { black_box(mpz_abs(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P)); Int(&o.rz) });
}
fn run_79(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.unsigned_abs", p, |i| unsafe { black_box(mpz_abs(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_80(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.into_unsigned_abs", p, |i| unsafe { black_box(mpz_abs(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_81(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.eq_natural", p, |i| unsafe { black_box(mpz_cmp(&p.ia[i] as *const _ as P, &p.a[i] as *const _ as P)); Any });
}
fn run_82(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.cmp_natural", p, |i| unsafe { let e = mpz_cmp(&p.ia[i] as *const _ as P, &p.a[i] as *const _ as P); ord(e) });
}
fn run_83(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.from", p, |i| unsafe { black_box(mpz_set(&mut o.rz as *mut _ as P, &p.a[i] as *const _ as P)); Int(&o.rz) });
}
fn run_84(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.clone", p, |i| unsafe { black_box(mpz_set(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P)); Int(&o.rz) });
}
fn run_85(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.eq", p, |i| unsafe { black_box(mpz_cmp(&p.i[i] as *const _ as P, &p.i2[i] as *const _ as P)); Any });
}
fn run_86(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.partial_cmp", p, |i| unsafe { let e = mpz_cmp(&p.i[i] as *const _ as P, &p.i2[i] as *const _ as P); ord(e) });
}
fn run_87(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.cmp", p, |i| unsafe { let e = mpz_cmp(&p.i[i] as *const _ as P, &p.i2[i] as *const _ as P); ord(e) });
}
fn run_88(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.neg", p, |i| unsafe { black_box(mpz_neg(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P)); Int(&o.rz) });
}
fn run_89(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.not", p, |i| unsafe { black_box(mpz_com(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P)); Int(&o.rz) });
}
fn run_90(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.pow", p, |i| unsafe { black_box(mpz_pow_ui(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P, 11)); Int(&o.rz) });
}
fn run_91(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.square", p, |i| unsafe { black_box(mpz_mul(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P, &p.i[i] as *const _ as P)); Int(&o.rz) });
}
fn run_92(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.fmt", p, |i| unsafe { black_box(mpz_get_str(o.buf.as_mut_ptr() as P, 10, &p.i[i] as *const _ as P)); Any });
}
fn run_93(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.from_str", p, |i| unsafe { black_box(mpz_set_str(&mut o.rz as *mut _ as P, p.si[i].as_ptr() as P, 10)); Int(&o.rz) });
}
fn run_94(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.zero", p, |i| unsafe { black_box(mpq_set_ui(&mut o.rq as *mut _ as P, 0, 1)); Any });
}
fn run_95(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.abs", p, |i| unsafe { black_box(mpq_abs(&mut o.rq as *mut _ as P, &p.p[i] as *const _ as P)); Rat(&o.rq) });
}
fn run_96(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.reciprocal", p, |i| unsafe { black_box(mpq_inv(&mut o.rq as *mut _ as P, &p.p[i] as *const _ as P)); Rat(&o.rq) });
}
fn run_97(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.add", p, |i| unsafe { black_box(mpq_add(&mut o.rq as *mut _ as P, &p.p[i] as *const _ as P, &p.q[i] as *const _ as P)); Rat(&o.rq) });
}
fn run_98(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.sub", p, |i| unsafe { black_box(mpq_sub(&mut o.rq as *mut _ as P, &p.p[i] as *const _ as P, &p.q[i] as *const _ as P)); Rat(&o.rq) });
}
fn run_99(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.neg", p, |i| unsafe { black_box(mpq_neg(&mut o.rq as *mut _ as P, &p.p[i] as *const _ as P)); Rat(&o.rq) });
}
fn run_100(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.mul", p, |i| unsafe { black_box(mpq_mul(&mut o.rq as *mut _ as P, &p.p[i] as *const _ as P, &p.q[i] as *const _ as P)); Rat(&o.rq) });
}
fn run_101(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.div", p, |i| unsafe { black_box(mpq_div(&mut o.rq as *mut _ as P, &p.p[i] as *const _ as P, &p.q[i] as *const _ as P)); Rat(&o.rq) });
}
fn run_102(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.numerator", p, |i| unsafe { black_box(mpq_get_num(&mut o.rz as *mut _ as P, &p.p[i] as *const _ as P)); Int(&o.rz) });
}
fn run_103(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.denominator", p, |i| unsafe { black_box(mpq_get_den(&mut o.rz as *mut _ as P, &p.p[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_104(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.from_naturals", p, |i| unsafe { mpq_set_num(&mut o.rq as *mut _ as P, &p.a[i] as *const _ as P); mpq_set_den(&mut o.rq as *mut _ as P, &p.b[i] as *const _ as P); black_box(mpq_canonicalize(&mut o.rq as *mut _ as P)); Rat(&o.rq) });
}
fn run_105(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.from_natural", p, |i| unsafe { black_box(mpq_set_z(&mut o.rq as *mut _ as P, &p.a[i] as *const _ as P)); Rat(&o.rq) });
}
fn run_106(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.from_integer", p, |i| unsafe { black_box(mpq_set_z(&mut o.rq as *mut _ as P, &p.i[i] as *const _ as P)); Rat(&o.rq) });
}
fn run_107(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.clone", p, |i| unsafe { black_box(mpq_set(&mut o.rq as *mut _ as P, &p.p[i] as *const _ as P)); Rat(&o.rq) });
}
fn run_108(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.eq", p, |i| unsafe { black_box(mpq_equal(&p.p[i] as *const _ as P, &p.p2[i] as *const _ as P)); Any });
}
fn run_109(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.partial_cmp", p, |i| unsafe { let e = mpq_cmp(&p.p[i] as *const _ as P, &p.p2[i] as *const _ as P); ord(e) });
}
fn run_110(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Rational.cmp", p, |i| unsafe { let e = mpq_cmp(&p.p[i] as *const _ as P, &p.p2[i] as *const _ as P); ord(e) });
}
fn run_111(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.bitand", p, |i| unsafe { black_box(mpz_and(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P, &p.j[i] as *const _ as P)); Int(&o.rz) });
}
fn run_112(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.bitor", p, |i| unsafe { black_box(mpz_ior(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P, &p.j[i] as *const _ as P)); Int(&o.rz) });
}
fn run_113(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.bitxor", p, |i| unsafe { black_box(mpz_xor(&mut o.rz as *mut _ as P, &p.i[i] as *const _ as P, &p.j[i] as *const _ as P)); Int(&o.rz) });
}
fn run_114(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Integer.from_i64", p, |i| unsafe { black_box(mpz_set_si(&mut o.rz as *mut _ as P, -12345678901)); Int(&o.rz) });
}
fn run_115(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "i64.convertible_from_integer", p, |i| unsafe { let e = mpz_fits_slong_p(&p.i[i] as *const _ as P); e != 0 });
}
fn run_116(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "i64.checked_from_integer", p, |i| unsafe { mpz_fits_slong_p(&p.i[i] as *const _ as P); black_box(mpz_get_si(&p.i[i] as *const _ as P)); Any });
}
fn run_117(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "i64.wrapping_from_integer", p, |i| unsafe { black_box(mpz_get_si(&p.i[i] as *const _ as P)); Any });
}
fn run_118(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "i64.overflowing_from_integer", p, |i| unsafe { mpz_fits_slong_p(&p.i[i] as *const _ as P); black_box(mpz_get_si(&p.i[i] as *const _ as P)); Any });
}
fn run_119(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "i64.saturating_from_integer", p, |i| unsafe { mpz_fits_slong_p(&p.i[i] as *const _ as P); black_box(mpz_get_si(&p.i[i] as *const _ as P)); Any });
}
fn run_120(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acos", p, |i| unsafe { let e = mpfr_acos(&mut o.r as *mut _ as P, &p.f[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_121(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acos_pi", p, |i| unsafe { let e = mpfr_acospi(&mut o.r as *mut _ as P, &p.f[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_122(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acos_with_period", p, |i| unsafe { let e = mpfr_acosu(&mut o.r as *mut _ as P, &p.f[i] as *const _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_123(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acosh", p, |i| unsafe { let e = mpfr_acosh(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_124(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acot", p, |i| unsafe { mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &p.x[i] as *const _ as P, 0); let e = mpfr_atan(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_125(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acot_pi", p, |i| unsafe { mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &p.x[i] as *const _ as P, 0); let e = mpfr_atanpi(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_126(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acot_with_period", p, |i| unsafe { mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &p.x[i] as *const _ as P, 0); let e = mpfr_atanu(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_127(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acoth", p, |i| unsafe { mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &p.x[i] as *const _ as P, 0); let e = mpfr_atanh(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_128(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acsc", p, |i| unsafe { mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &p.x[i] as *const _ as P, 0); let e = mpfr_asin(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_129(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acsc_pi", p, |i| unsafe { mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &p.x[i] as *const _ as P, 0); let e = mpfr_asinpi(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_130(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acsc_with_period", p, |i| unsafe { mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &p.x[i] as *const _ as P, 0); let e = mpfr_asinu(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_131(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acsch", p, |i| unsafe { mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &p.x[i] as *const _ as P, 0); let e = mpfr_asinh(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_132(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.add", p, |i| unsafe { let e = mpfr_add(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_133(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.add_mul", p, |i| unsafe { let e = mpfr_fma(&mut o.r as *mut _ as P, &p.y[i] as *const _ as P, &p.z[i] as *const _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_134(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.agm", p, |i| unsafe { let e = mpfr_agm(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_135(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asec", p, |i| unsafe { mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &p.x[i] as *const _ as P, 0); let e = mpfr_acos(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_136(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asec_pi", p, |i| unsafe { mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &p.x[i] as *const _ as P, 0); let e = mpfr_acospi(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_137(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asec_with_period", p, |i| unsafe { mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &p.x[i] as *const _ as P, 0); let e = mpfr_acosu(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_138(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asech", p, |i| unsafe { mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &p.f[i] as *const _ as P, 0); let e = mpfr_acosh(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_139(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asin", p, |i| unsafe { let e = mpfr_asin(&mut o.r as *mut _ as P, &p.f[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_140(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asin_pi", p, |i| unsafe { let e = mpfr_asinpi(&mut o.r as *mut _ as P, &p.f[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_141(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asin_with_period", p, |i| unsafe { let e = mpfr_asinu(&mut o.r as *mut _ as P, &p.f[i] as *const _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_142(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asinh", p, |i| unsafe { let e = mpfr_asinh(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_143(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atan", p, |i| unsafe { let e = mpfr_atan(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_144(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atan2", p, |i| unsafe { let e = mpfr_atan2(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_145(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atan2_pi", p, |i| unsafe { let e = mpfr_atan2pi(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_146(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atan2_with_period", p, |i| unsafe { let e = mpfr_atan2u(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_147(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atan_pi", p, |i| unsafe { let e = mpfr_atanpi(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_148(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atan_with_period", p, |i| unsafe { let e = mpfr_atanu(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_149(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atanh", p, |i| unsafe { let e = mpfr_atanh(&mut o.r as *mut _ as P, &p.f[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_150(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.eq", p, |i| unsafe { let e = mpfr_equal_p(&p.x[i] as *const _ as P, &p.x2[i] as *const _ as P); e != 0 });
}
fn run_151(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.eq_abs", p, |i| unsafe { black_box(mpfr_cmpabs(&p.x[i] as *const _ as P, &p.x2[i] as *const _ as P)); Any });
}
fn run_152(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.clone", p, |i| unsafe { black_box(mpfr_set(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0)); Fl(&o.r) });
}
fn run_153(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "ComparableFloat.eq", p, |i| unsafe { black_box(mpfr_total_order_p(&p.x[i] as *const _ as P, &p.x2[i] as *const _ as P)); Any });
}
fn run_154(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "ComparableFloat.cmp", p, |i| unsafe { black_box(mpfr_total_order_p(&p.x[i] as *const _ as P, &p.x2[i] as *const _ as P)); Any });
}
fn run_155(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cos", p, |i| unsafe { let e = mpfr_cos(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_156(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cos_pi", p, |i| unsafe { let e = mpfr_cospi(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_157(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cos_with_period", p, |i| unsafe { let e = mpfr_cosu(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_158(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cosh", p, |i| unsafe { let e = mpfr_cosh(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_159(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cot", p, |i| unsafe { let e = mpfr_cot(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_160(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cot_pi", p, |i| unsafe { mpfr_tanpi(&mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 0); let e = mpfr_ui_div(&mut o.r as *mut _ as P, 1, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_161(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cot_with_period", p, |i| unsafe { mpfr_tanu(&mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 360, 0); let e = mpfr_ui_div(&mut o.r as *mut _ as P, 1, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_162(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.coth", p, |i| unsafe { let e = mpfr_coth(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_163(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.csc", p, |i| unsafe { let e = mpfr_csc(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_164(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.csc_pi", p, |i| unsafe { mpfr_sinpi(&mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 0); let e = mpfr_ui_div(&mut o.r as *mut _ as P, 1, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_165(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.csc_with_period", p, |i| unsafe { mpfr_sinu(&mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 360, 0); let e = mpfr_ui_div(&mut o.r as *mut _ as P, 1, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_166(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.csch", p, |i| unsafe { let e = mpfr_csch(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_167(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.div", p, |i| unsafe { let e = mpfr_div(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_168(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.exp", p, |i| unsafe { let e = mpfr_exp(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_169(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.exp_x_minus_1", p, |i| unsafe { let e = mpfr_expm1(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_170(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.abs", p, |i| unsafe { black_box(mpfr_abs(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0)); Fl(&o.r) });
}
fn run_171(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.decrement", p, |i| unsafe { mpfr_set(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); black_box(mpfr_nextbelow(&mut o.r as *mut _ as P)); Any });
}
fn run_172(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acos_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.h[i] as *const _ as P, 0); let e = mpfr_acos(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_173(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acos_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.h[i] as *const _ as P, 0); let e = mpfr_acospi(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_174(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acos_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.h[i] as *const _ as P, 0); let e = mpfr_acosu(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_175(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acosh_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.g[i] as *const _ as P, 0); let e = mpfr_acosh(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_176(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acot_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &mut o.t3 as *mut _ as P, 0); let e = mpfr_atan(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_177(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acot_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &mut o.t3 as *mut _ as P, 0); let e = mpfr_atanpi(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_178(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acot_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &mut o.t3 as *mut _ as P, 0); let e = mpfr_atanu(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_179(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acoth_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.g[i] as *const _ as P, 0); mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &mut o.t3 as *mut _ as P, 0); let e = mpfr_atanh(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_180(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acsc_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.g[i] as *const _ as P, 0); mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &mut o.t3 as *mut _ as P, 0); let e = mpfr_asin(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_181(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acsc_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.g[i] as *const _ as P, 0); mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &mut o.t3 as *mut _ as P, 0); let e = mpfr_asinpi(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_182(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acsc_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.g[i] as *const _ as P, 0); mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &mut o.t3 as *mut _ as P, 0); let e = mpfr_asinu(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_183(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.acsch_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &mut o.t3 as *mut _ as P, 0); let e = mpfr_asinh(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_184(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.add_mul_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.q[i] as *const _ as P, 0); let e = mpfr_fma(&mut o.r as *mut _ as P, &p.y[i] as *const _ as P, &mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_185(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.add_rational", p, |i| unsafe { let e = mpfr_add_q(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.p[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_186(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.agm_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_set_q(&mut o.t2 as *mut _ as P, &p.q[i] as *const _ as P, 0); let e = mpfr_agm(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, &mut o.t2 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_187(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.agm_float_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_agm(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_188(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asec_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.g[i] as *const _ as P, 0); mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &mut o.t3 as *mut _ as P, 0); let e = mpfr_acos(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_189(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asec_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.g[i] as *const _ as P, 0); mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &mut o.t3 as *mut _ as P, 0); let e = mpfr_acospi(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_190(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asec_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.g[i] as *const _ as P, 0); mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &mut o.t3 as *mut _ as P, 0); let e = mpfr_acosu(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_191(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asech_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.h[i] as *const _ as P, 0); mpfr_ui_div(&mut o.t1 as *mut _ as P, 1, &mut o.t3 as *mut _ as P, 0); let e = mpfr_acosh(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_192(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asin_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.h[i] as *const _ as P, 0); let e = mpfr_asin(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_193(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asin_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.h[i] as *const _ as P, 0); let e = mpfr_asinpi(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_194(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asin_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.h[i] as *const _ as P, 0); let e = mpfr_asinu(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_195(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.asinh_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_asinh(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_196(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atan_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_atan(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_197(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atan2_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_set_q(&mut o.t2 as *mut _ as P, &p.q[i] as *const _ as P, 0); let e = mpfr_atan2(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, &mut o.t2 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_198(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atan2_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_set_q(&mut o.t2 as *mut _ as P, &p.q[i] as *const _ as P, 0); let e = mpfr_atan2pi(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, &mut o.t2 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_199(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atan2_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_set_q(&mut o.t2 as *mut _ as P, &p.q[i] as *const _ as P, 0); let e = mpfr_atan2u(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, &mut o.t2 as *mut _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_200(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atan_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_atanpi(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_201(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atan_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_atanu(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_202(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.atanh_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.h[i] as *const _ as P, 0); let e = mpfr_atanh(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_203(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cos_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_cos(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_204(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cos_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_cospi(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_205(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cos_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_cosu(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_206(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cosh_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_cosh(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_207(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cot_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_cot(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_208(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cot_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_tanpi(&mut o.t1 as *mut _ as P, &mut o.t3 as *mut _ as P, 0); let e = mpfr_ui_div(&mut o.r as *mut _ as P, 1, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_209(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.cot_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_tanu(&mut o.t1 as *mut _ as P, &mut o.t3 as *mut _ as P, 360, 0); let e = mpfr_ui_div(&mut o.r as *mut _ as P, 1, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_210(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.coth_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_coth(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_211(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.csc_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_csc(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_212(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.csc_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_sinpi(&mut o.t1 as *mut _ as P, &mut o.t3 as *mut _ as P, 0); let e = mpfr_ui_div(&mut o.r as *mut _ as P, 1, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_213(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.csc_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_sinu(&mut o.t1 as *mut _ as P, &mut o.t3 as *mut _ as P, 360, 0); let e = mpfr_ui_div(&mut o.r as *mut _ as P, 1, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_214(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.csch_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_csch(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_215(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.div_rational", p, |i| unsafe { let e = mpfr_div_q(&mut o.r as *mut _ as P, &p.y[i] as *const _ as P, &p.p[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_216(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.exp_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_exp(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_217(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.exp_x_minus_1_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_expm1(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_218(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sub", p, |i| unsafe { let e = mpfr_sub(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_219(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.total_cmp", p, |i| unsafe { black_box(mpfr_total_order_p(&p.x[i] as *const _ as P, &p.x2[i] as *const _ as P)); Any });
}
fn run_220(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.set", p, |i| unsafe { mpfr_set_prec(&mut o.tp as *mut _ as P, p.s as i64); mpfr_set(&mut o.tp as *mut _ as P, &p.x[i] as *const _ as P, 0); black_box(mpfr_prec_round(&mut o.tp as *mut _ as P, p.s as i64 / 2, 0)); Any });
}
fn run_221(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.to_decimal_string", p, |i| unsafe { black_box(mpfr_get_str(o.buf.as_mut_ptr() as P, &mut o.exp as *mut _ as P, 10, 0, &p.x[i] as *const _ as P, 0)); Any });
}
fn run_222(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.to_decimal_string_with_precision", p, |i| unsafe { black_box(mpfr_get_str(o.buf.as_mut_ptr() as P, &mut o.exp as *mut _ as P, 10, 0, &p.x[i] as *const _ as P, 0)); Any });
}
fn run_223(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.to_hex_string", p, |i| unsafe { black_box(mpfr_get_str(o.buf.as_mut_ptr() as P, &mut o.exp as *mut _ as P, 16, 0, &p.x[i] as *const _ as P, 0)); Any });
}
fn run_224(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.to_hex_string_upper", p, |i| unsafe { black_box(mpfr_get_str(o.buf.as_mut_ptr() as P, &mut o.exp as *mut _ as P, -16, 0, &p.x[i] as *const _ as P, 0)); Any });
}
fn run_225(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.to_f64", p, |i| unsafe { let e = mpfr_get_d(&p.x[i] as *const _ as P, 0); (e, Any) });
}
fn run_226(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.to_f32", p, |i| unsafe { let e = mpfr_get_flt(&p.x[i] as *const _ as P, 0); (e, Any) });
}
fn run_227(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.zero", p, |i| unsafe { black_box(mpfr_set_zero(&mut o.r as *mut _ as P, 1)); Any });
}
fn run_228(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.unsigned_pow_unsigned", p, |i| unsafe { let e = mpfr_ui_pow_ui(&mut o.r as *mut _ as P, 7, 1000, 0); (Fl(&o.r), ord(e)) });
}
fn run_229(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.unsigned_pow", p, |i| unsafe { let e = mpfr_ui_pow(&mut o.r as *mut _ as P, 7, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_230(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.two", p, |i| unsafe { black_box(mpfr_set_ui(&mut o.r as *mut _ as P, 2, 0)); Fl(&o.r) });
}
fn run_231(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sec", p, |i| unsafe { let e = mpfr_sec(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_232(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sec_pi", p, |i| unsafe { mpfr_cospi(&mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 0); let e = mpfr_ui_div(&mut o.r as *mut _ as P, 1, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_233(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sec_with_period", p, |i| unsafe { mpfr_cosu(&mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 360, 0); let e = mpfr_ui_div(&mut o.r as *mut _ as P, 1, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_234(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sech", p, |i| unsafe { let e = mpfr_sech(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_235(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sin", p, |i| unsafe { let e = mpfr_sin(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_236(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sin_cos", p, |i| unsafe { let e = mpfr_sin_cos(&mut o.r as *mut _ as P, &mut o.s as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), Fl(&o.s), two(e & 3), two(e >> 2)) });
}
fn run_237(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sin_cos_pi", p, |i| unsafe { let e1 = mpfr_sinpi(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); let e = mpfr_cospi(&mut o.s as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), Fl(&o.s), ord(e1), ord(e)) });
}
fn run_238(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sin_cos_with_period", p, |i| unsafe { let e1 = mpfr_sinu(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 360, 0); let e = mpfr_cosu(&mut o.s as *mut _ as P, &p.x[i] as *const _ as P, 360, 0); (Fl(&o.r), Fl(&o.s), ord(e1), ord(e)) });
}
fn run_239(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sin_pi", p, |i| unsafe { let e = mpfr_sinpi(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_240(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sin_with_period", p, |i| unsafe { let e = mpfr_sinu(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_241(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sinh", p, |i| unsafe { let e = mpfr_sinh(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_242(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sinh_cosh", p, |i| unsafe { let e = mpfr_sinh_cosh(&mut o.r as *mut _ as P, &mut o.s as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), Fl(&o.s), two(e & 3), two(e >> 2)) });
}
fn run_243(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sqrt", p, |i| unsafe { let e = mpfr_sqrt(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_244(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.square", p, |i| unsafe { let e = mpfr_sqr(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_245(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sub_mul", p, |i| unsafe { let e1 = mpfr_fms(&mut o.t0 as *mut _ as P, &p.y[i] as *const _ as P, &p.z[i] as *const _ as P, &p.x[i] as *const _ as P, 0); black_box(mpfr_neg(&mut o.r as *mut _ as P, &mut o.t0 as *mut _ as P, 0)); (Fl(&o.r), ord(-e1)) });
}
fn run_246(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.tan", p, |i| unsafe { let e = mpfr_tan(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_247(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.tan_pi", p, |i| unsafe { let e = mpfr_tanpi(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_248(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.tan_with_period", p, |i| unsafe { let e = mpfr_tanu(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_249(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.tanh", p, |i| unsafe { let e = mpfr_tanh(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_250(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.to_integer", p, |i| unsafe { let e = mpfr_get_z(&mut o.rz as *mut _ as P, &p.t[i] as *const _ as P, 0); (Int(&o.rz), ord(e)) });
}
fn run_251(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.to_natural", p, |i| unsafe { let e = mpfr_get_z(&mut o.rz as *mut _ as P, &p.t[i] as *const _ as P, 0); (Nat(&o.rz), ord(e)) });
}
fn run_252(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.shl", p, |i| unsafe { black_box(mpfr_mul_2ui(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 37, 0)); Fl(&o.r) });
}
fn run_253(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.shr", p, |i| unsafe { black_box(mpfr_div_2ui(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 37, 0)); Fl(&o.r) });
}
fn run_254(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.shl_i64", p, |i| unsafe { black_box(mpfr_mul_2si(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, -37, 0)); Fl(&o.r) });
}
fn run_255(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.shr_i64", p, |i| unsafe { black_box(mpfr_div_2si(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, -37, 0)); Fl(&o.r) });
}
fn run_256(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.shl_round", p, |i| unsafe { let e = mpfr_mul_2ui(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 37, 0); (Fl(&o.r), ord(e)) });
}
fn run_257(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.shr_round", p, |i| unsafe { let e = mpfr_div_2ui(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 37, 0); (Fl(&o.r), ord(e)) });
}
fn run_258(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sub_rational", p, |i| unsafe { let e = mpfr_sub_q(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.p[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_259(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.unsigned_pow_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_ui_pow(&mut o.r as *mut _ as P, 7, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_260(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sec_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_sec(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_261(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sec_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_cospi(&mut o.t1 as *mut _ as P, &mut o.t3 as *mut _ as P, 0); let e = mpfr_ui_div(&mut o.r as *mut _ as P, 1, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_262(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sec_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_cosu(&mut o.t1 as *mut _ as P, &mut o.t3 as *mut _ as P, 360, 0); let e = mpfr_ui_div(&mut o.r as *mut _ as P, 1, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_263(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sech_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_sech(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_264(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sin_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_sin(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_265(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sin_cos_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_sin_cos(&mut o.r as *mut _ as P, &mut o.s as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), Fl(&o.s), two(e & 3), two(e >> 2)) });
}
fn run_266(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sin_cos_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e1 = mpfr_sinpi(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); let e = mpfr_cospi(&mut o.s as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), Fl(&o.s), ord(e1), ord(e)) });
}
fn run_267(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sin_cos_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e1 = mpfr_sinu(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 360, 0); let e = mpfr_cosu(&mut o.s as *mut _ as P, &mut o.t3 as *mut _ as P, 360, 0); (Fl(&o.r), Fl(&o.s), ord(e1), ord(e)) });
}
fn run_268(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sin_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_sinpi(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_269(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sin_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_sinu(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_270(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sinh_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_sinh(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_271(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sinh_cosh_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_sinh_cosh(&mut o.r as *mut _ as P, &mut o.s as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), Fl(&o.s), two(e & 3), two(e >> 2)) });
}
fn run_272(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sqrt_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_sqrt(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_273(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.sub_mul_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.q[i] as *const _ as P, 0); let e1 = mpfr_fms(&mut o.t0 as *mut _ as P, &p.y[i] as *const _ as P, &mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 0); black_box(mpfr_neg(&mut o.r as *mut _ as P, &mut o.t0 as *mut _ as P, 0)); (Fl(&o.r), ord(-e1)) });
}
fn run_274(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.tan_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_tan(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_275(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.tan_pi_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_tanpi(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_276(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.tan_with_period_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_tanu(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 360, 0); (Fl(&o.r), ord(e)) });
}
fn run_277(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.tanh_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_tanh(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_278(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.rational_add_float", p, |i| unsafe { black_box(mpfr_add_q(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.p[i] as *const _ as P, 0)); Fl(&o.r) });
}
fn run_279(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.rational_sub_float", p, |i| unsafe { mpfr_sub_q(&mut o.t0 as *mut _ as P, &p.x[i] as *const _ as P, &p.p[i] as *const _ as P, 0); black_box(mpfr_neg(&mut o.r as *mut _ as P, &mut o.t0 as *mut _ as P, 0)); Fl(&o.r) });
}
fn run_280(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.partial_cmp_rational", p, |i| unsafe { let e = mpfr_cmp_q(&p.x[i] as *const _ as P, &p.px[i] as *const _ as P); ord(e) });
}
fn run_281(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.rational_div_float", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_div(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_282(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.rational_mul_float", p, |i| unsafe { black_box(mpfr_mul_q(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.p[i] as *const _ as P, 0)); Fl(&o.r) });
}
fn run_283(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.rational_pow_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_set_q(&mut o.t2 as *mut _ as P, &p.q[i] as *const _ as P, 0); let e = mpfr_pow(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, &mut o.t2 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_284(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.rational_pow", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_pow(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_285(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.pow_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_pow(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_286(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.power_of_10_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_exp10(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_287(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.power_of_10_x_minus_1_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_exp10m1(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_288(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.power_of_2_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_exp2(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_289(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.power_of_2_x_minus_1_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_exp2m1(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_290(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.reciprocal_sqrt_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_rec_sqrt(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_291(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.partial_cmp", p, |i| unsafe { let e = mpfr_cmp(&p.x[i] as *const _ as P, &p.x2[i] as *const _ as P); ord(e) });
}
fn run_292(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.partial_cmp_abs", p, |i| unsafe { let e = mpfr_cmpabs(&p.x[i] as *const _ as P, &p.x2[i] as *const _ as P); ord(e) });
}
fn run_293(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "ComparableFloat.partial_cmp", p, |i| unsafe { black_box(mpfr_total_order_p(&p.x[i] as *const _ as P, &p.x2[i] as *const _ as P)); Any });
}
fn run_294(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.partial_cmp_natural", p, |i| unsafe { let e = mpfr_cmp_z(&p.n[i] as *const _ as P, &p.a[i] as *const _ as P); ord(e) });
}
fn run_295(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.partial_cmp_integer", p, |i| unsafe { let e = mpfr_cmp_z(&p.n[i] as *const _ as P, &p.ia[i] as *const _ as P); ord(e) });
}
fn run_296(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.partial_cmp_u64", p, |i| unsafe { let e = mpfr_cmp_ui(&p.x[i] as *const _ as P, 3); ord(e) });
}
fn run_297(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.partial_cmp_i64", p, |i| unsafe { let e = mpfr_cmp_si(&p.x[i] as *const _ as P, -3); ord(e) });
}
fn run_298(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.partial_cmp_f64", p, |i| unsafe { let e = mpfr_cmp_d(&p.x[i] as *const _ as P, p.fd[i]); ord(e) });
}
fn run_299(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.partial_cmp_f32", p, |i| unsafe { black_box(mpfr_cmp_d(&p.x[i] as *const _ as P, p.ff[i] as f64)); Any });
}
fn run_300(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.pi", p, |i| unsafe { mpfr_free_cache(); let e = mpfr_const_pi(&mut o.r as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_301(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.pow", p, |i| unsafe { let e = mpfr_pow(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_302(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.pow_integer", p, |i| unsafe { let e = mpfr_pow_z(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.l[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_303(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.pow_u", p, |i| unsafe { let e = mpfr_pow_ui(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 1000, 0); (Fl(&o.r), ord(e)) });
}
fn run_304(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.pow_s", p, |i| unsafe { let e = mpfr_pow_si(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, -1000, 0); (Fl(&o.r), ord(e)) });
}
fn run_305(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.power_of_10_of_float", p, |i| unsafe { let e = mpfr_exp10(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_306(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.power_of_10_x_minus_1", p, |i| unsafe { let e = mpfr_exp10m1(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_307(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.power_of_2", p, |i| unsafe { let e = mpfr_set_ui_2exp(&mut o.r as *mut _ as P, 1, -5, 0); (Fl(&o.r), ord(e)) });
}
fn run_308(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.power_of_2_of_float", p, |i| unsafe { let e = mpfr_exp2(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_309(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.power_of_2_x_minus_1", p, |i| unsafe { let e = mpfr_exp2m1(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_310(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.powr", p, |i| unsafe { let e = mpfr_powr(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_311(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.reciprocal", p, |i| unsafe { let e = mpfr_ui_div(&mut o.r as *mut _ as P, 1, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_312(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.reciprocal_sqrt", p, |i| unsafe { let e = mpfr_rec_sqrt(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_313(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.round_to_integer_then", p, |i| unsafe { let e = mpfr_rint_roundeven(&mut o.r as *mut _ as P, &p.t[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_314(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.round_to_integer_ties_away_then", p, |i| unsafe { let e = mpfr_rint_round(&mut o.r as *mut _ as P, &p.t[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_315(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.round_to_integer", p, |i| unsafe { black_box(mpfr_rint(&mut o.r as *mut _ as P, &p.t[i] as *const _ as P, 0)); Any });
}
fn run_316(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.round_to_integer_ties_away", p, |i| unsafe { black_box(mpfr_round(&mut o.r as *mut _ as P, &p.t[i] as *const _ as P)); Any });
}
fn run_317(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.from_rational", p, |i| unsafe { let e = mpfr_set_q(&mut o.r as *mut _ as P, &p.p[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_318(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.ln_1_plus_x_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_log1p(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_319(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.ln_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_log(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_320(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_10_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_log10(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_321(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_10_1_plus_x_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_log10p1(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_322(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_1_plus_x_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_log1p(&mut o.t1 as *mut _ as P, &mut o.t3 as *mut _ as P, 0); mpfr_log_ui(&mut o.t2 as *mut _ as P, 7, 0); let e = mpfr_div(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, &mut o.t2 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_323(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_2_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_log2(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_324(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_2_1_plus_x_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_log2p1(&mut o.r as *mut _ as P, &mut o.t3 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_325(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_log(&mut o.t1 as *mut _ as P, &mut o.t3 as *mut _ as P, 0); mpfr_log_ui(&mut o.t2 as *mut _ as P, 7, 0); let e = mpfr_div(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, &mut o.t2 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_326(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_power_of_2_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_log2(&mut o.t1 as *mut _ as P, &mut o.t3 as *mut _ as P, 0); let e = mpfr_div_ui(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 3, 0); (Fl(&o.r), ord(e)) });
}
fn run_327(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_power_of_2_1_plus_x_rational", p, |i| unsafe { mpfr_set_q(&mut o.t3 as *mut _ as P, &p.p[i] as *const _ as P, 0); mpfr_log2p1(&mut o.t1 as *mut _ as P, &mut o.t3 as *mut _ as P, 0); let e = mpfr_div_ui(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 3, 0); (Fl(&o.r), ord(e)) });
}
fn run_328(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.max_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_max(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_329(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.min_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_min(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_330(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.mul_add_mul_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_fmma(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, &p.z[i] as *const _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_331(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.mul_rational", p, |i| unsafe { let e = mpfr_mul_q(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.p[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_332(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.mul_sub_mul_rational", p, |i| unsafe { mpfr_set_q(&mut o.t1 as *mut _ as P, &p.p[i] as *const _ as P, 0); let e = mpfr_fmms(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, &p.z[i] as *const _ as P, &mut o.t1 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_333(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.from_natural", p, |i| unsafe { let e = mpfr_set_z(&mut o.r as *mut _ as P, &p.a[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_334(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.from_integer", p, |i| unsafe { let e = mpfr_set_z(&mut o.r as *mut _ as P, &p.j[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_335(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.from_float_prec", p, |i| unsafe { let e = mpfr_set(&mut o.rh as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.rh), ord(e)) });
}
fn run_336(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.fmt", p, |i| unsafe { black_box(mpfr_get_str(o.buf.as_mut_ptr() as P, &mut o.exp as *mut _ as P, 10, 0, &p.x[i] as *const _ as P, 0)); Any });
}
fn run_337(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.from_decimal_string", p, |i| unsafe { black_box(mpfr_strtofr(&mut o.r as *mut _ as P, p.sx[i].as_ptr() as P, std::ptr::null_mut(), 10, 0)); Any });
}
fn run_338(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.from_str", p, |i| unsafe { black_box(mpfr_strtofr(&mut o.r as *mut _ as P, p.sx[i].as_ptr() as P, std::ptr::null_mut(), 10, 0)); Any });
}
fn run_339(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.fractional_part", p, |i| unsafe { let e = mpfr_frac(&mut o.r as *mut _ as P, &p.t[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_340(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.integer_and_fractional_parts", p, |i| unsafe { black_box(mpfr_modf(&mut o.r as *mut _ as P, &mut o.s as *mut _ as P, &p.t[i] as *const _ as P, 0)); Any });
}
fn run_341(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.from_hex_string", p, |i| unsafe { black_box(mpfr_strtofr(&mut o.r as *mut _ as P, p.hx[i].as_ptr() as P, std::ptr::null_mut(), 16, 0)); Any });
}
fn run_342(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.from_f64", p, |i| unsafe { black_box(mpfr_set_d(&mut o.r as *mut _ as P, p.fd[i], 0)); Any });
}
fn run_343(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.from_f32", p, |i| unsafe { black_box(mpfr_set_flt(&mut o.r as *mut _ as P, p.ff[i], 0)); Any });
}
fn run_344(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.nan", p, |i| unsafe { black_box(mpfr_set_nan(&mut o.r as *mut _ as P)); Any });
}
fn run_345(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.infinity", p, |i| unsafe { black_box(mpfr_set_inf(&mut o.r as *mut _ as P, 1)); Any });
}
fn run_346(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.negative_infinity", p, |i| unsafe { black_box(mpfr_set_inf(&mut o.r as *mut _ as P, -1)); Any });
}
fn run_347(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.negative_zero", p, |i| unsafe { black_box(mpfr_set_zero(&mut o.r as *mut _ as P, -1)); Any });
}
fn run_348(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.one", p, |i| unsafe { black_box(mpfr_set_ui(&mut o.r as *mut _ as P, 1, 0)); Fl(&o.r) });
}
fn run_349(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.is_nan", p, |i| unsafe { let e = mpfr_nan_p(&p.x[i] as *const _ as P); e != 0 });
}
fn run_350(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.is_infinite", p, |i| unsafe { let e = mpfr_inf_p(&p.x[i] as *const _ as P); e != 0 });
}
fn run_351(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.is_zero", p, |i| unsafe { let e = mpfr_zero_p(&p.x[i] as *const _ as P); e != 0 });
}
fn run_352(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.is_finite", p, |i| unsafe { let e = mpfr_number_p(&p.x[i] as *const _ as P); e != 0 });
}
fn run_353(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.is_sign_negative", p, |i| unsafe { let e = mpfr_signbit(&p.x[i] as *const _ as P); e != 0 });
}
fn run_354(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.get_prec", p, |i| unsafe { black_box(mpfr_get_prec(&p.x[i] as *const _ as P)); Any });
}
fn run_355(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.get_exponent", p, |i| unsafe { black_box(mpfr_get_exp(&p.x[i] as *const _ as P)); Any });
}
fn run_356(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.neg", p, |i| unsafe { black_box(mpfr_neg(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0)); Fl(&o.r) });
}
fn run_357(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.ln", p, |i| unsafe { let e = mpfr_log(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_358(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.ln_1_plus_x", p, |i| unsafe { let e = mpfr_log1p(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_359(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.ln_2", p, |i| unsafe { mpfr_free_cache(); let e = mpfr_const_log2(&mut o.r as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_360(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_10", p, |i| unsafe { let e = mpfr_log10(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_361(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_10_1_plus_x", p, |i| unsafe { let e = mpfr_log10p1(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_362(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_1_plus_x", p, |i| unsafe { mpfr_log1p(&mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 0); mpfr_log_ui(&mut o.t2 as *mut _ as P, 7, 0); let e = mpfr_div(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, &mut o.t2 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_363(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_2", p, |i| unsafe { let e = mpfr_log2(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_364(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_2_1_plus_x", p, |i| unsafe { let e = mpfr_log2p1(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_365(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base", p, |i| unsafe { mpfr_log(&mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 0); mpfr_log_ui(&mut o.t2 as *mut _ as P, 7, 0); let e = mpfr_div(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, &mut o.t2 as *mut _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_366(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_power_of_2", p, |i| unsafe { mpfr_log2(&mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 0); let e = mpfr_div_ui(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 3, 0); (Fl(&o.r), ord(e)) });
}
fn run_367(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.log_base_power_of_2_1_plus_x", p, |i| unsafe { mpfr_log2p1(&mut o.t1 as *mut _ as P, &p.x[i] as *const _ as P, 0); let e = mpfr_div_ui(&mut o.r as *mut _ as P, &mut o.t1 as *mut _ as P, 3, 0); (Fl(&o.r), ord(e)) });
}
fn run_368(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.max", p, |i| unsafe { let e = mpfr_max(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_369(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.min", p, |i| unsafe { let e = mpfr_min(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_370(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.mul", p, |i| unsafe { let e = mpfr_mul(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_371(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.mul_add_mul", p, |i| unsafe { let e = mpfr_fmma(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, &p.z[i] as *const _ as P, &p.w[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_372(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.mul_sub_mul", p, |i| unsafe { let e = mpfr_fmms(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, &p.y[i] as *const _ as P, &p.z[i] as *const _ as P, &p.w[i] as *const _ as P, 0); (Fl(&o.r), ord(e)) });
}
fn run_373(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.increment", p, |i| unsafe { mpfr_set(&mut o.r as *mut _ as P, &p.x[i] as *const _ as P, 0); black_box(mpfr_nextabove(&mut o.r as *mut _ as P)); Any });
}
fn run_374(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.is_normal", p, |i| unsafe { let e = mpfr_regular_p(&p.x[i] as *const _ as P); e != 0 });
}
fn run_375(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.one_half", p, |i| unsafe { black_box(mpfr_set_ui_2exp(&mut o.r as *mut _ as P, 1, -1, 0)); Fl(&o.r) });
}
fn run_376(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.negative_one", p, |i| unsafe { black_box(mpfr_set_si(&mut o.r as *mut _ as P, -1, 0)); Fl(&o.r) });
}
fn run_377(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.max_finite_value_with", p, |i| unsafe { mpfr_set_inf(&mut o.r as *mut _ as P, 1); black_box(mpfr_nextbelow(&mut o.r as *mut _ as P)); Any });
}
fn run_378(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.min_positive_value", p, |i| unsafe { mpfr_set_zero(&mut o.r as *mut _ as P, 1); black_box(mpfr_nextabove(&mut o.r as *mut _ as P)); Any });
}
fn run_379(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.get_min_prec", p, |i| unsafe { black_box(mpfr_min_prec(&p.x[i] as *const _ as P)); Any });
}
fn run_380(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.is_power_of_2", p, |i| unsafe { black_box(mpfr_min_prec(&p.x[i] as *const _ as P)); Any });
}
fn run_381(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Float.is_integer", p, |i| unsafe { let e = mpfr_integer_p(&p.t[i] as *const _ as P); e != 0 });
}
fn run_382(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Modulus.modulus", p, |i| unsafe { black_box(mpz_set(&mut o.rz as *mut _ as P, &p.m[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_383(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Modulus.reduce", p, |i| unsafe { black_box(mpz_mod(&mut o.rz as *mut _ as P, &p.c[i] as *const _ as P, &p.m[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_384(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Modulus.add", p, |i| unsafe { mpz_add(&mut o.sz as *mut _ as P, &p.u[i] as *const _ as P, &p.v[i] as *const _ as P); black_box(mpz_mod(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.m[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_385(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Modulus.sub", p, |i| unsafe { mpz_sub(&mut o.sz as *mut _ as P, &p.u[i] as *const _ as P, &p.v[i] as *const _ as P); black_box(mpz_mod(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.m[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_386(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Modulus.neg", p, |i| unsafe { black_box(mpz_sub(&mut o.rz as *mut _ as P, &p.m[i] as *const _ as P, &p.u[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_387(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Modulus.mul", p, |i| unsafe { mpz_mul(&mut o.sz as *mut _ as P, &p.u[i] as *const _ as P, &p.v[i] as *const _ as P); black_box(mpz_mod(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.m[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_388(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Modulus.square", p, |i| unsafe { mpz_mul(&mut o.sz as *mut _ as P, &p.u[i] as *const _ as P, &p.u[i] as *const _ as P); black_box(mpz_mod(&mut o.rz as *mut _ as P, &mut o.sz as *mut _ as P, &p.m[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_389(l: &Plan, p: &Pool, o: &mut Out) {
    time(l, "Modulus.inverse", p, |i| unsafe { black_box(mpz_invert(&mut o.rz as *mut _ as P, &p.u[i] as *const _ as P, &p.m[i] as *const _ as P)); Any });
}
fn run_390(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s > 16384 { return; } time(l, "Modulus.pow", p, |i| unsafe { black_box(mpz_powm(&mut o.rz as *mut _ as P, &p.u[i] as *const _ as P, &p.v[i] as *const _ as P, &p.m[i] as *const _ as P)); Nat(&o.rz) });
}
fn run_391(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_add.add", p, |i| unsafe { black_box(mpn_add_n(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.lb[i].as_ptr() as P, p.la[i].len() as i64)); Any });
}
fn run_392(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_add.add_in_place", p, |i| unsafe { black_box(mpn_add_n(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.lb[i].as_ptr() as P, p.la[i].len() as i64)); Any });
}
fn run_393(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_add.add_limb_in_place", p, |i| unsafe { black_box(mpn_add_1(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.la[i].len() as i64, 5)); Any });
}
fn run_394(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_cmp.cmp_same_length", p, |i| unsafe { let e = mpn_cmp(p.la[i].as_ptr() as P, p.lb[i].as_ptr() as P, p.la[i].len() as i64); ord(e) });
}
fn run_395(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_cmp.all_zero", p, |i| unsafe { let e = mpn_zero_p(p.lz[i].as_ptr() as P, p.la[i].len() as i64); e != 0 });
}
fn run_396(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_mul.mul_limb", p, |i| unsafe { black_box(mpn_mul_1(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.la[i].len() as i64, 0x9e3779b97f4a7c15u64 as i64)); Any });
}
fn run_397(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_mul.add_mul_limb_at", p, |i| unsafe { mpn_copyi(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.la[i].len() as i64); black_box(mpn_addmul_1(o.l0.as_mut_ptr() as P, p.lb[i].as_ptr() as P, p.la[i].len() as i64, 0x9e3779b97f4a7c15u64 as i64)); Any });
}
fn run_398(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_mul.sub_mul_limb_at", p, |i| unsafe { mpn_copyi(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.la[i].len() as i64); black_box(mpn_submul_1(o.l0.as_mut_ptr() as P, p.lb[i].as_ptr() as P, p.la[i].len() as i64, 0x9e3779b97f4a7c15u64 as i64)); Any });
}
fn run_399(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s > 65536 { return; } if p.s < 128 { return; } time(l, "limbs_mul.mul", p, |i| unsafe { black_box(mpn_mul_n(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.lb[i].as_ptr() as P, p.la[i].len() as i64)); Any });
}
fn run_400(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s > 65536 { return; } if p.s < 128 { return; } time(l, "limbs_mul.square", p, |i| unsafe { black_box(mpn_sqr(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.la[i].len() as i64)); Any });
}
fn run_401(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_product.mul", p, |i| unsafe { black_box(mpn_mul_n(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.lb[i].as_ptr() as P, p.la[i].len() as i64)); Any });
}
fn run_402(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_product.square", p, |i| unsafe { black_box(mpn_sqr(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.la[i].len() as i64)); Any });
}
fn run_403(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_div.div_mod_limb", p, |i| unsafe { black_box(mpn_divrem_1(o.l0.as_mut_ptr() as P, 0, p.la[i].as_ptr() as P, p.la[i].len() as i64, 1000000007)); Any });
}
fn run_404(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s > 65536 { return; } if p.s < 128 { return; } time(l, "limbs_div.div_mod", p, |i| unsafe { black_box(mpn_tdiv_qr(o.l0.as_mut_ptr() as P, o.l1.as_mut_ptr() as P, 0, p.lc[i].as_ptr() as P, p.lc[i].len() as i64, p.lb[i].as_ptr() as P, p.la[i].len() as i64)); Any });
}
fn run_405(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_quotient.div_mod", p, |i| unsafe { black_box(mpn_tdiv_qr(o.l0.as_mut_ptr() as P, o.l1.as_mut_ptr() as P, 0, p.lc[i].as_ptr() as P, p.lc[i].len() as i64, p.lb[i].as_ptr() as P, p.la[i].len() as i64)); Any });
}
fn run_406(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_shift.shl", p, |i| unsafe { black_box(mpn_lshift(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.la[i].len() as i64, 37)); Any });
}
fn run_407(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_shift.shr", p, |i| unsafe { black_box(mpn_rshift(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.la[i].len() as i64, 37)); Any });
}
fn run_408(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_logic.and", p, |i| unsafe { black_box(mpn_and_n(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.lb[i].as_ptr() as P, p.la[i].len() as i64)); Any });
}
fn run_409(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_logic.or", p, |i| unsafe { black_box(mpn_ior_n(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.lb[i].as_ptr() as P, p.la[i].len() as i64)); Any });
}
fn run_410(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_logic.xor", p, |i| unsafe { black_box(mpn_xor_n(o.l0.as_mut_ptr() as P, p.la[i].as_ptr() as P, p.lb[i].as_ptr() as P, p.la[i].len() as i64)); Any });
}
fn run_411(l: &Plan, p: &Pool, o: &mut Out) {
    if p.s < 128 { return; } time(l, "limbs_sqrt.floor_sqrt_rem", p, |i| unsafe { black_box(mpn_sqrtrem(o.l0.as_mut_ptr() as P, o.l1.as_mut_ptr() as P, p.lc[i].as_ptr() as P, p.lc[i].len() as i64)); Any });
}

fn run(l: &Plan, p: &Pool, o: &mut Out) {
    run_0(l, p, o);
    run_1(l, p, o);
    run_2(l, p, o);
    run_3(l, p, o);
    run_4(l, p, o);
    run_5(l, p, o);
    run_6(l, p, o);
    run_7(l, p, o);
    run_8(l, p, o);
    run_9(l, p, o);
    run_10(l, p, o);
    run_11(l, p, o);
    run_12(l, p, o);
    run_13(l, p, o);
    run_14(l, p, o);
    run_15(l, p, o);
    run_16(l, p, o);
    run_17(l, p, o);
    run_18(l, p, o);
    run_19(l, p, o);
    run_20(l, p, o);
    run_21(l, p, o);
    run_22(l, p, o);
    run_23(l, p, o);
    run_24(l, p, o);
    run_25(l, p, o);
    run_26(l, p, o);
    run_27(l, p, o);
    run_28(l, p, o);
    run_29(l, p, o);
    run_30(l, p, o);
    run_31(l, p, o);
    run_32(l, p, o);
    run_33(l, p, o);
    run_34(l, p, o);
    run_35(l, p, o);
    run_36(l, p, o);
    run_37(l, p, o);
    run_38(l, p, o);
    run_39(l, p, o);
    run_40(l, p, o);
    run_41(l, p, o);
    run_42(l, p, o);
    run_43(l, p, o);
    run_44(l, p, o);
    run_45(l, p, o);
    run_46(l, p, o);
    run_47(l, p, o);
    run_48(l, p, o);
    run_49(l, p, o);
    run_50(l, p, o);
    run_51(l, p, o);
    run_52(l, p, o);
    run_53(l, p, o);
    run_54(l, p, o);
    run_55(l, p, o);
    run_56(l, p, o);
    run_57(l, p, o);
    run_58(l, p, o);
    run_59(l, p, o);
    run_60(l, p, o);
    run_61(l, p, o);
    run_62(l, p, o);
    run_63(l, p, o);
    run_64(l, p, o);
    run_65(l, p, o);
    run_66(l, p, o);
    run_67(l, p, o);
    run_68(l, p, o);
    run_69(l, p, o);
    run_70(l, p, o);
    run_71(l, p, o);
    run_72(l, p, o);
    run_73(l, p, o);
    run_74(l, p, o);
    run_75(l, p, o);
    run_76(l, p, o);
    run_77(l, p, o);
    run_78(l, p, o);
    run_79(l, p, o);
    run_80(l, p, o);
    run_81(l, p, o);
    run_82(l, p, o);
    run_83(l, p, o);
    run_84(l, p, o);
    run_85(l, p, o);
    run_86(l, p, o);
    run_87(l, p, o);
    run_88(l, p, o);
    run_89(l, p, o);
    run_90(l, p, o);
    run_91(l, p, o);
    run_92(l, p, o);
    run_93(l, p, o);
    run_94(l, p, o);
    run_95(l, p, o);
    run_96(l, p, o);
    run_97(l, p, o);
    run_98(l, p, o);
    run_99(l, p, o);
    run_100(l, p, o);
    run_101(l, p, o);
    run_102(l, p, o);
    run_103(l, p, o);
    run_104(l, p, o);
    run_105(l, p, o);
    run_106(l, p, o);
    run_107(l, p, o);
    run_108(l, p, o);
    run_109(l, p, o);
    run_110(l, p, o);
    run_111(l, p, o);
    run_112(l, p, o);
    run_113(l, p, o);
    run_114(l, p, o);
    run_115(l, p, o);
    run_116(l, p, o);
    run_117(l, p, o);
    run_118(l, p, o);
    run_119(l, p, o);
    run_120(l, p, o);
    run_121(l, p, o);
    run_122(l, p, o);
    run_123(l, p, o);
    run_124(l, p, o);
    run_125(l, p, o);
    run_126(l, p, o);
    run_127(l, p, o);
    run_128(l, p, o);
    run_129(l, p, o);
    run_130(l, p, o);
    run_131(l, p, o);
    run_132(l, p, o);
    run_133(l, p, o);
    run_134(l, p, o);
    run_135(l, p, o);
    run_136(l, p, o);
    run_137(l, p, o);
    run_138(l, p, o);
    run_139(l, p, o);
    run_140(l, p, o);
    run_141(l, p, o);
    run_142(l, p, o);
    run_143(l, p, o);
    run_144(l, p, o);
    run_145(l, p, o);
    run_146(l, p, o);
    run_147(l, p, o);
    run_148(l, p, o);
    run_149(l, p, o);
    run_150(l, p, o);
    run_151(l, p, o);
    run_152(l, p, o);
    run_153(l, p, o);
    run_154(l, p, o);
    run_155(l, p, o);
    run_156(l, p, o);
    run_157(l, p, o);
    run_158(l, p, o);
    run_159(l, p, o);
    run_160(l, p, o);
    run_161(l, p, o);
    run_162(l, p, o);
    run_163(l, p, o);
    run_164(l, p, o);
    run_165(l, p, o);
    run_166(l, p, o);
    run_167(l, p, o);
    run_168(l, p, o);
    run_169(l, p, o);
    run_170(l, p, o);
    run_171(l, p, o);
    run_172(l, p, o);
    run_173(l, p, o);
    run_174(l, p, o);
    run_175(l, p, o);
    run_176(l, p, o);
    run_177(l, p, o);
    run_178(l, p, o);
    run_179(l, p, o);
    run_180(l, p, o);
    run_181(l, p, o);
    run_182(l, p, o);
    run_183(l, p, o);
    run_184(l, p, o);
    run_185(l, p, o);
    run_186(l, p, o);
    run_187(l, p, o);
    run_188(l, p, o);
    run_189(l, p, o);
    run_190(l, p, o);
    run_191(l, p, o);
    run_192(l, p, o);
    run_193(l, p, o);
    run_194(l, p, o);
    run_195(l, p, o);
    run_196(l, p, o);
    run_197(l, p, o);
    run_198(l, p, o);
    run_199(l, p, o);
    run_200(l, p, o);
    run_201(l, p, o);
    run_202(l, p, o);
    run_203(l, p, o);
    run_204(l, p, o);
    run_205(l, p, o);
    run_206(l, p, o);
    run_207(l, p, o);
    run_208(l, p, o);
    run_209(l, p, o);
    run_210(l, p, o);
    run_211(l, p, o);
    run_212(l, p, o);
    run_213(l, p, o);
    run_214(l, p, o);
    run_215(l, p, o);
    run_216(l, p, o);
    run_217(l, p, o);
    run_218(l, p, o);
    run_219(l, p, o);
    run_220(l, p, o);
    run_221(l, p, o);
    run_222(l, p, o);
    run_223(l, p, o);
    run_224(l, p, o);
    run_225(l, p, o);
    run_226(l, p, o);
    run_227(l, p, o);
    run_228(l, p, o);
    run_229(l, p, o);
    run_230(l, p, o);
    run_231(l, p, o);
    run_232(l, p, o);
    run_233(l, p, o);
    run_234(l, p, o);
    run_235(l, p, o);
    run_236(l, p, o);
    run_237(l, p, o);
    run_238(l, p, o);
    run_239(l, p, o);
    run_240(l, p, o);
    run_241(l, p, o);
    run_242(l, p, o);
    run_243(l, p, o);
    run_244(l, p, o);
    run_245(l, p, o);
    run_246(l, p, o);
    run_247(l, p, o);
    run_248(l, p, o);
    run_249(l, p, o);
    run_250(l, p, o);
    run_251(l, p, o);
    run_252(l, p, o);
    run_253(l, p, o);
    run_254(l, p, o);
    run_255(l, p, o);
    run_256(l, p, o);
    run_257(l, p, o);
    run_258(l, p, o);
    run_259(l, p, o);
    run_260(l, p, o);
    run_261(l, p, o);
    run_262(l, p, o);
    run_263(l, p, o);
    run_264(l, p, o);
    run_265(l, p, o);
    run_266(l, p, o);
    run_267(l, p, o);
    run_268(l, p, o);
    run_269(l, p, o);
    run_270(l, p, o);
    run_271(l, p, o);
    run_272(l, p, o);
    run_273(l, p, o);
    run_274(l, p, o);
    run_275(l, p, o);
    run_276(l, p, o);
    run_277(l, p, o);
    run_278(l, p, o);
    run_279(l, p, o);
    run_280(l, p, o);
    run_281(l, p, o);
    run_282(l, p, o);
    run_283(l, p, o);
    run_284(l, p, o);
    run_285(l, p, o);
    run_286(l, p, o);
    run_287(l, p, o);
    run_288(l, p, o);
    run_289(l, p, o);
    run_290(l, p, o);
    run_291(l, p, o);
    run_292(l, p, o);
    run_293(l, p, o);
    run_294(l, p, o);
    run_295(l, p, o);
    run_296(l, p, o);
    run_297(l, p, o);
    run_298(l, p, o);
    run_299(l, p, o);
    run_300(l, p, o);
    run_301(l, p, o);
    run_302(l, p, o);
    run_303(l, p, o);
    run_304(l, p, o);
    run_305(l, p, o);
    run_306(l, p, o);
    run_307(l, p, o);
    run_308(l, p, o);
    run_309(l, p, o);
    run_310(l, p, o);
    run_311(l, p, o);
    run_312(l, p, o);
    run_313(l, p, o);
    run_314(l, p, o);
    run_315(l, p, o);
    run_316(l, p, o);
    run_317(l, p, o);
    run_318(l, p, o);
    run_319(l, p, o);
    run_320(l, p, o);
    run_321(l, p, o);
    run_322(l, p, o);
    run_323(l, p, o);
    run_324(l, p, o);
    run_325(l, p, o);
    run_326(l, p, o);
    run_327(l, p, o);
    run_328(l, p, o);
    run_329(l, p, o);
    run_330(l, p, o);
    run_331(l, p, o);
    run_332(l, p, o);
    run_333(l, p, o);
    run_334(l, p, o);
    run_335(l, p, o);
    run_336(l, p, o);
    run_337(l, p, o);
    run_338(l, p, o);
    run_339(l, p, o);
    run_340(l, p, o);
    run_341(l, p, o);
    run_342(l, p, o);
    run_343(l, p, o);
    run_344(l, p, o);
    run_345(l, p, o);
    run_346(l, p, o);
    run_347(l, p, o);
    run_348(l, p, o);
    run_349(l, p, o);
    run_350(l, p, o);
    run_351(l, p, o);
    run_352(l, p, o);
    run_353(l, p, o);
    run_354(l, p, o);
    run_355(l, p, o);
    run_356(l, p, o);
    run_357(l, p, o);
    run_358(l, p, o);
    run_359(l, p, o);
    run_360(l, p, o);
    run_361(l, p, o);
    run_362(l, p, o);
    run_363(l, p, o);
    run_364(l, p, o);
    run_365(l, p, o);
    run_366(l, p, o);
    run_367(l, p, o);
    run_368(l, p, o);
    run_369(l, p, o);
    run_370(l, p, o);
    run_371(l, p, o);
    run_372(l, p, o);
    run_373(l, p, o);
    run_374(l, p, o);
    run_375(l, p, o);
    run_376(l, p, o);
    run_377(l, p, o);
    run_378(l, p, o);
    run_379(l, p, o);
    run_380(l, p, o);
    run_381(l, p, o);
    run_382(l, p, o);
    run_383(l, p, o);
    run_384(l, p, o);
    run_385(l, p, o);
    run_386(l, p, o);
    run_387(l, p, o);
    run_388(l, p, o);
    run_389(l, p, o);
    run_390(l, p, o);
    run_391(l, p, o);
    run_392(l, p, o);
    run_393(l, p, o);
    run_394(l, p, o);
    run_395(l, p, o);
    run_396(l, p, o);
    run_397(l, p, o);
    run_398(l, p, o);
    run_399(l, p, o);
    run_400(l, p, o);
    run_401(l, p, o);
    run_402(l, p, o);
    run_403(l, p, o);
    run_404(l, p, o);
    run_405(l, p, o);
    run_406(l, p, o);
    run_407(l, p, o);
    run_408(l, p, o);
    run_409(l, p, o);
    run_410(l, p, o);
    run_411(l, p, o);
}
