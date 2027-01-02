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
