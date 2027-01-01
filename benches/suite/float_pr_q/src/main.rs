// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `float_pr_q`.

// Written by benches/generate/gen.py.

#![allow(unused_imports)]

use base::arithmetic::*;
use base::bits::BitAccess;
use base::conversion::*;
use base::digits::Digits;
use base::rounding::*;
use base::strings::*;
use big_exponent_float::BigExponentFloat;
use big_exponent_float::cmp::ComparableBigExponentFloat;
use common::{Plan, Pool, main_with, time};
use core::hint::black_box;
use core::ops::*;
use core::str::FromStr;
use float::Float;
use float::cmp::ComparableFloat;
use integer::Integer;
use natural::Natural;
use rational::Rational;

fn run_0(o: Plan<'_>, p: &Pool) {
    time(o, "Float.rational_add_float", p, |i: usize| { (&p.p[i]).add(&p.x[i]) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    time(o, "Float.rational_sub_float", p, |i: usize| { (&p.p[i]).sub(&p.x[i]) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    time(o, "Float.partial_cmp_rational", p, |i: usize| { p.x[i].partial_cmp_rational(&p.px[i]) });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.rational_div_float", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::rational_div_float_prec_round_ref_ref(&p.p[i], &p.x[i], s, RoundingMode::Nearest) });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    time(o, "Float.rational_mul_float", p, |i: usize| { (&p.p[i]).mul(&p.x[i]) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.rational_pow_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::rational_pow_rational_prec_round_ref(&p.p[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.rational_pow", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::rational_pow_prec_round_ref_ref(&p.p[i], &p.x[i], s, RoundingMode::Nearest) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.pow_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].pow_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.power_of_10_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::power_of_10_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.power_of_10_x_minus_1_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::power_of_10_x_minus_1_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.power_of_2_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::power_of_2_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.power_of_2_x_minus_1_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::power_of_2_x_minus_1_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.reciprocal_sqrt_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::reciprocal_sqrt_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run(o: Plan<'_>, p: &Pool) {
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
}

fn main() {
    main_with(false, run);
}
