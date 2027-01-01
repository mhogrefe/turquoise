// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `float_sz_q`.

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
    let s = p.s;
    time(o, "Float.sub_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sub_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.unsigned_pow_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::unsigned_pow_rational_prec_round_ref(7, &p.p[i], s, RoundingMode::Nearest) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sec_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::sec_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sec_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::sec_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sec_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::sec_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sech_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::sech_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sin_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::sin_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sin_cos_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::sin_cos_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sin_cos_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::sin_cos_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sin_cos_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::sin_cos_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sin_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::sin_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sin_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::sin_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sinh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::sinh_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sinh_cosh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::sinh_cosh_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sqrt_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::sqrt_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sub_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sub_mul_rational_prec_round_ref_ref_ref(&p.y[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.tan_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::tan_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.tan_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::tan_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.tan_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::tan_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.tanh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::tanh_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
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
    run_13(o, p);
    run_14(o, p);
    run_15(o, p);
    run_16(o, p);
    run_17(o, p);
    run_18(o, p);
    run_19(o, p);
}

fn main() {
    main_with(false, run);
}
