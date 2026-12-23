// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Checks `limbs_ntt::product` (products and squares) against `limbs_product::mul` and
//! `limbs_product::square` where Toom keeps them (`uses_ntt`, `uses_ntt_square`), everywhere modulo
//! `2^61 - 1`, and against schoolbook at a few sizes, on random limbs, limbs of all ones and
//! half zeros, at small, odd and large lengths and at unequal lengths, and `limbs_ntt::residues3`
//! against the direct cyclic convolution for each prime, then times the two. Best
//! of three, in nanoseconds a limb of the product.

#![targets("x86_64-linux")]

use std::time::Instant;

fn next(state: &mut u64) -> u64 {
    // xorshift64
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

fn limbs(state: &mut u64, n: usize, kind: usize) -> Vec<u64> {
    let mut xs: Vec<u64> = Vec::with_capacity(n);
    for i in 0..n {
        xs.push(if kind == 0 { next(state) } else if kind == 2 && i < n / 2 { 0 } else { u64::MAX });
    }
    xs
}

/// The value modulo the prime `2^61 - 1`, by Horner's rule from the top limb.
fn residue(xs: &[u64]) -> u64 {
    let p: u128 = (1u128 << 61) - 1;
    let mut r: u128 = 0;
    let mut i = xs.len();
    while i > 0 {
        i -= 1;
        // r * 2^64 + x, reduced: 2^64 = 8 (mod p)
        r = (r * 8 + (xs[i] as u128) % p) % p;
    }
    r as u64
}

/// The cyclic convolution of `xs` and `ys` over `len` points modulo `q`, directly.
fn cyclic(xs: &[u64], ys: &[u64], len: usize, q: u64) -> Vec<u64> {
    let mut out = vec![0u64; len];
    for (a, &x) in xs.iter().enumerate() {
        for (b, &y) in ys.iter().enumerate() {
            let j = (a + b) % len;
            let t = (x as u128 % q as u128) * (y as u128 % q as u128) % q as u128;
            out[j] = ((out[j] as u128 + t) % q as u128) as u64;
        }
    }
    out
}

/// The product by the transform, at the smallest length that leaves no wraparound (`2^k` or
/// `3·2^k`).
fn ntt(xs: &[u64], ys: &[u64]) -> Vec<u64> {
    if xs.len() + ys.len() <= 1048576 {
        limbs_ntt::product(xs, ys, false)
    } else {
        Vec::new()
    }
}

/// The square by the transform, with one forward transform for each prime.
fn ntt_square(xs: &[u64]) -> Vec<u64> {
    if xs.len() + xs.len() <= 1048576 {
        limbs_ntt::product(xs, xs, true)
    } else {
        Vec::new()
    }
}

/// The smallest `k` from 4 with `2^k` at least `total`, up to 20.
fn points(total: usize) -> u32 {
    let mut k = 4;
    while k < 20 && (1usize << k) < total {
        k += 1;
    }
    k
}

/// The product by transforms of `2^k` points truncated to the smallest multiple of 16 that covers
/// it.
fn ntt_t(xs: &[u64], ys: &[u64], k: u32) -> Vec<u64> {
    let total = xs.len() + ys.len();
    if total == 0 || total > 1048576 || k > 20 {
        return Vec::new();
    }
    let t = (total + 15) / 16 * 16;
    if (1usize << k) < t {
        return Vec::new();
    }
    limbs_ntt::mul_ntt_t(xs, ys, k, t, false)
}

/// The square by truncated transforms.
fn ntt_t_square(xs: &[u64], k: u32) -> Vec<u64> {
    let total = xs.len() + xs.len();
    if total == 0 || total > 1048576 || k > 20 {
        return Vec::new();
    }
    let t = (total + 15) / 16 * 16;
    if (1usize << k) < t {
        return Vec::new();
    }
    limbs_ntt::mul_ntt_t(xs, xs, k, t, true)
}

/// `limbs_ntt::residues` for prime 0 at `2^k` points, both operands loaded first.
fn res(k: u32, xs: &[u64], ys: &[u64]) -> Vec<f64> {
    if k > 20 || xs.len() > (1usize << k) || ys.len() > (1usize << k) {
        return Vec::new();
    }
    let (a, _, _) = limbs_ntt::loaded(xs, 1usize << k, 1usize << k);
    let (b, _, _) = limbs_ntt::loaded(ys, 1usize << k, 1usize << k);
    limbs_ntt::residues(0, k, xs, ys, a, b)
}

/// `limbs_ntt::residues3` for prime `i` at `3·2^k` points, both operands loaded first.
fn res3(i: usize, k: u32, xs: &[u64], ys: &[u64]) -> Vec<f64> {
    if k < 2 || k > 19 || xs.len() > (3usize << k) || ys.len() > (3usize << k) {
        return Vec::new();
    }
    let (a0, a1, a2) = limbs_ntt::loaded(xs, 3usize << k, 3usize << k);
    let (b0, b1, b2) = limbs_ntt::loaded(ys, 3usize << k, 3usize << k);
    if i == 0 {
        limbs_ntt::residues3(0, k, xs, ys, a0, b0)
    } else if i == 1 {
        limbs_ntt::residues3(1, k, xs, ys, a1, b1)
    } else {
        limbs_ntt::residues3(2, k, xs, ys, a2, b2)
    }
}

/// Residues held in doubles below p in size, as integers below p.
fn ints(v: &[f64], p: u64) -> Vec<u64> {
    let mut out = Vec::new();
    for &x in v {
        let r = x as i64;
        out.push(if r < 0 { (r + p as i64) as u64 } else { r as u64 });
    }
    out
}

fn main() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut checksum: u64 = 0;
    let mut wrong = 0;
    if std::env::var("PROF").is_ok() {
        let xs = limbs(&mut state, 4096, 0);
        let ys = limbs(&mut state, 4096, 0);
        let mut r = 0;
        while r < 20000 && xs.len() + ys.len() <= 8192 {
            let v = res(13, &xs, &ys);
            checksum = checksum.wrapping_add(v[0] as i64 as u64);
            r += 1;
        }
        println!("{}", checksum);
        return;
    }
    let mut checked = 0;
    let mut sizes: Vec<(usize, usize)> = Vec::new();
    for n in 0..70 {
        sizes.push((n, n));
        sizes.push((n, 3));
        sizes.push((1, n));
    }
    let mut n = 70;
    while n < 70000 {
        sizes.push((n, n));
        sizes.push((n, n / 3 + 1));
        n = n * 3 / 2 + 1;
    }
    sizes.push((262144, 262144));
    sizes.push((524287, 524289));
    for &(n, m) in sizes.iter() {
        for kind in 0..3 {
            let xs = limbs(&mut state, n, kind);
            let ys = limbs(&mut state, m, (kind + 1) % 3);
            let product = ntt(&xs, &ys);
            let p: u128 = (1u128 << 61) - 1;
            let expected = (residue(&xs) as u128 * residue(&ys) as u128 % p) as u64;
            // Where Toom keeps the product it is an independent check; elsewhere only the residue
            // modulo 2^61 - 1 is.
            let differs = residue(&product) != expected || product.len() != n + m
                || (!limbs_product::uses_ntt(core::cmp::max(n, m), core::cmp::min(n, m)) && product != limbs_product::mul(&xs, &ys));
            if differs {
                if wrong < 5 {
                    println!("wrong product at {} by {}, kind {}", n, m, kind);
                }
                wrong += 1;
            }
            checked += 1;
            let square = ntt_square(&xs);
            let expected = (residue(&xs) as u128 * residue(&xs) as u128 % p) as u64;
            if residue(&square) != expected || square.len() != 2 * n
                || (!limbs_product::uses_ntt_square(n) && square != limbs_product::square(&xs)) {
                if wrong < 5 {
                    println!("wrong square at {}, kind {}", n, kind);
                }
                wrong += 1;
            }
            checked += 1;
        }
    }
    // Exact checks against schoolbook above the dispatch threshold.
    for &(n, m) in [(4100usize, 4100usize), (6000, 5003), (8192, 8192), (12000, 4000)].iter() {
        for kind in 0..3 {
            let xs = limbs(&mut state, n, kind);
            let ys = limbs(&mut state, m, (kind + 1) % 3);
            if ntt(&xs, &ys) != limbs_mul::mul(&xs, &ys) {
                println!("wrong product against schoolbook at {} by {}, kind {}", n, m, kind);
                wrong += 1;
            }
            checked += 1;
        }
    }
    for &n in [4100usize, 6000, 8192].iter() {
        for kind in 0..3 {
            let xs = limbs(&mut state, n, kind);
            if ntt_square(&xs) != limbs_mul::square(&xs) {
                println!("wrong square against schoolbook at {}, kind {}", n, kind);
                wrong += 1;
            }
            checked += 1;
        }
    }
    // Convolutions of 3·2^k points against the direct sum, for each prime (from k = 2, as products use).
    let primes = [1108307720798209u64, 659706976665601, 910395627798529];
    for k in 2..7u32 {
        let len = 3usize << k;
        for &(n, m) in [(len, len), (len / 2 + 1, len), (1, len), (len - 1, 2)].iter() {
            for kind in 0..3 {
                let xs = limbs(&mut state, n, kind);
                let ys = limbs(&mut state, m, (kind + 1) % 3);
                for i in 0..3 {
                    let fits = xs.len() <= (3usize << k) && ys.len() <= (3usize << k);
                    if !fits || ints(&res3(i, k, &xs, &ys), primes[i]) != cyclic(&xs, &ys, len, primes[i]) {
                        if wrong < 5 {
                            println!("wrong residues3 at k {}, {} by {}, prime {}", k, n, m, i);
                        }
                        wrong += 1;
                    }
                    checked += 1;
                }
            }
        }
    }
    println!("{} wrong of {}", wrong, checked);
    println!("{:>7} {:>9} {:>9} {:>9} {:>9}", "n", "ntt", "toom", "ntt sq", "toom sq");
    let mut n = 1024;
    while n <= 262144 {
        let xs = limbs(&mut state, n, 0);
        let ys = limbs(&mut state, n, 0);
        let rounds = core::cmp::max(1, (1usize << 24) / (n * 64));
        let mut best = [f64::MAX, f64::MAX, f64::MAX, f64::MAX];
        for _ in 0..3 {
            for k in 0..4 {
                let start = Instant::now();
                for _ in 0..rounds {
                    let p = if k == 0 {
                        ntt(&xs, &ys)
                    } else if k == 1 {
                        limbs_product::mul(&xs, &ys)
                    } else if k == 2 {
                        ntt_square(&xs)
                    } else {
                        limbs_product::square(&xs)
                    };
                    checksum = checksum.wrapping_add(p[0]);
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best[k] {
                    best[k] = ns;
                }
            }
        }
        println!("{:>7} {:>9.2} {:>9.2} {:>9.2} {:>9.2}", n, best[0] / (2 * n) as f64, best[1] / (2 * n) as f64,
            best[2] / (2 * n) as f64, best[3] / (2 * n) as f64);
        n = if n < 4096 { n * 2 } else if n < 32768 { n + n / 4 } else { n * 2 };
    }
    // One prime's convolution alone, at 2^13 points (a 4096 by 4096 product).
    let xs = limbs(&mut state, 4096, 0);
    let ys = limbs(&mut state, 4096, 0);
    if xs.len() + ys.len() <= 8192 {
        let mut best = f64::MAX;
        for _ in 0..5 {
            let start = Instant::now();
            for _ in 0..50 {
                let r = res(13, &xs, &ys);
                checksum = checksum.wrapping_add(r[0] as i64 as u64);
            }
            let ns = start.elapsed().as_nanos() as f64 / 50.0;
            if ns < best {
                best = ns;
            }
        }
        println!("residues at 2^13: {:.0} ns, {:.2} ns a butterfly of its 3 transforms", best, best / (3.0 * 13.0 * 4096.0));
    }
    // One prime's convolution at 3·2^12 points against 2^14, the next power of two.
    let xs = limbs(&mut state, 6144, 0);
    let ys = limbs(&mut state, 6144, 0);
    let mut best = [f64::MAX, f64::MAX];
    for _ in 0..5 {
        if xs.len() > 12288 || ys.len() > 12288 {
            break;
        }
        for t in 0..2 {
            let start = Instant::now();
            for _ in 0..30 {
                let r = if t == 0 { res3(0, 12, &xs, &ys) } else { res(14, &xs, &ys) };
                checksum = checksum.wrapping_add(r[0] as i64 as u64);
            }
            let ns = start.elapsed().as_nanos() as f64 / 30.0;
            if ns < best[t] {
                best[t] = ns;
            }
        }
    }
    println!("residues3 at 3·2^12: {:.0} ns; residues at 2^14: {:.0} ns", best[0], best[1]);
    // Truncated transforms against the current dispatch.
    let mut twrong = 0;
    println!("{:>7} {:>9} {:>9} {:>9} {:>9}", "n", "product", "trunc", "square", "trunc sq");
    for &n in [1100usize, 1600, 2050, 2600, 3100, 3600, 4100, 5000, 6200, 7200, 8200, 10000, 12300, 14400, 16400,
        20000, 24600, 28800, 32800, 50000, 65600, 100000, 131200].iter() {
        let xs = limbs(&mut state, n, 0);
        let ys = limbs(&mut state, n, 0);
        let k = points(2 * n);
        if ntt_t(&xs, &ys, k) != ntt(&xs, &ys) || ntt_t_square(&xs, k) != ntt_square(&xs) {
            twrong += 1;
        }
        let rounds = core::cmp::max(1, (1usize << 24) / (n * 64));
        let mut best = [f64::MAX, f64::MAX, f64::MAX, f64::MAX];
        for _ in 0..3 {
            for c in 0..4 {
                let start = Instant::now();
                for _ in 0..rounds {
                    let p = if c == 0 {
                        ntt(&xs, &ys)
                    } else if c == 1 {
                        ntt_t(&xs, &ys, k)
                    } else if c == 2 {
                        ntt_square(&xs)
                    } else {
                        ntt_t_square(&xs, k)
                    };
                    checksum = checksum.wrapping_add(p[0]);
                }
                let ns = start.elapsed().as_nanos() as f64 / rounds as f64;
                if ns < best[c] {
                    best[c] = ns;
                }
            }
        }
        println!("{:>7} {:>9.2} {:>9.2} {:>9.2} {:>9.2}", n, best[0] / (2 * n) as f64, best[1] / (2 * n) as f64,
            best[2] / (2 * n) as f64, best[3] / (2 * n) as f64);
    }
    println!("truncated: {} wrong", twrong);
    println!("checksum {}", checksum);
}
