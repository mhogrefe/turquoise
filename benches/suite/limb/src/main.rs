// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the functions on limbs that have a counterpart in GMP's `mpn`.

// Written by benches/generate/gen.py.

use common::{Plan, Pool, main_with, time};

fn run_0(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_add.add", p, |i: usize| { let x: &[u64] = &p.la[i]; let y: &[u64] = &p.lb[i]; limbs_add::add(x, y) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_add.add_in_place", p, |i: usize| { let y: &[u64] = &p.lb[i]; { let mut r = p.la[i].clone(); limbs_add::add_in_place(&mut r, y); r } });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_add.add_limb_in_place", p, |i: usize| { { let mut r = p.la[i].clone(); if r.len() == 0 { panic!(); } limbs_add::add_limb_in_place(&mut r, 5) } });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_cmp.cmp_same_length", p, |i: usize| { let x: &[u64] = &p.la[i]; let y: &[u64] = &p.lb[i]; { if x.len() != y.len() { panic!(); } limbs_cmp::cmp_same_length(x, y) } });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_cmp.all_zero", p, |i: usize| { limbs_cmp::all_zero(&p.lz[i]) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_mul.mul_limb", p, |i: usize| { let x: &[u64] = &p.la[i]; limbs_mul::mul_limb(x, 0x9e3779b97f4a7c15) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_mul.add_mul_limb_at", p, |i: usize| { let y: &[u64] = &p.lb[i]; { let mut r = p.la[i].clone(); if r.len() < y.len() { panic!(); } limbs_mul::add_mul_limb_at(&mut r, 0, y, 0x9e3779b97f4a7c15) } });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_mul.sub_mul_limb_at", p, |i: usize| { let y: &[u64] = &p.lb[i]; { let mut r = p.la[i].clone(); if r.len() < y.len() { panic!(); } limbs_mul::sub_mul_limb_at(&mut r, 0, y, 0x9e3779b97f4a7c15) } });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    if p.s > 65536 {
        return;
    }
    time(o, "limbs_mul.mul", p, |i: usize| { let x: &[u64] = &p.la[i]; let y: &[u64] = &p.lb[i]; limbs_mul::mul(x, y) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    if p.s > 65536 {
        return;
    }
    time(o, "limbs_mul.square", p, |i: usize| { let x: &[u64] = &p.la[i]; limbs_mul::square(x) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_product.mul", p, |i: usize| { let x: &[u64] = &p.la[i]; let y: &[u64] = &p.lb[i]; limbs_product::mul(x, y) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_product.square", p, |i: usize| { let x: &[u64] = &p.la[i]; limbs_product::square(x) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_div.div_mod_limb", p, |i: usize| { let x: &[u64] = &p.la[i]; limbs_div::div_mod_limb(x, 1000000007) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    if p.s > 65536 {
        return;
    }
    time(o, "limbs_div.div_mod", p, |i: usize| { let y: &[u64] = &p.lb[i]; let z: &[u64] = &p.lc[i]; { if !guards::normal(y) || z.len() < y.len() { panic!(); } limbs_div::div_mod(z, y) } });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_quotient.div_mod", p, |i: usize| { let y: &[u64] = &p.lb[i]; let z: &[u64] = &p.lc[i]; { if !guards::normal(y) || z.len() < y.len() { panic!(); } limbs_quotient::div_mod(z, y) } });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_shift.shl", p, |i: usize| { let x: &[u64] = &p.la[i]; limbs_shift::shl(x, 37) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_shift.shr", p, |i: usize| { let x: &[u64] = &p.la[i]; limbs_shift::shr(x, 37) });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_logic.and", p, |i: usize| { let x: &[u64] = &p.la[i]; let y: &[u64] = &p.lb[i]; limbs_logic::and(x, y) });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_logic.or", p, |i: usize| { let x: &[u64] = &p.la[i]; let y: &[u64] = &p.lb[i]; limbs_logic::or(x, y) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_logic.xor", p, |i: usize| { let x: &[u64] = &p.la[i]; let y: &[u64] = &p.lb[i]; limbs_logic::xor(x, y) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    time(o, "limbs_sqrt.floor_sqrt_rem", p, |i: usize| { let z: &[u64] = &p.lc[i]; { if !guards::normal(z) { panic!(); } limbs_sqrt::floor_sqrt_rem(z) } });
}

fn run(o: Plan<'_>, p: &Pool) {
    if p.s < 128 {
        return;
    }
    run_0(o, p);
    run_1(o, p);
    run_2(o, p);
    run_3(o, p);
    run_4(o, p);
    run_5(o, p);
    run_6(o, p);
    run_7(o, p);
    run_8(o, p);
    run_9(o, p);
    run_10(o, p);
    run_11(o, p);
    run_12(o, p);
    run_13(o, p);
    run_14(o, p);
    run_15(o, p);
    run_16(o, p);
    run_17(o, p);
    run_18(o, p);
    run_19(o, p);
    run_20(o, p);
}

fn main() {
    main_with(true, run);
}
