// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `float_ae`.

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
    time(o, "Float.acos", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].acos_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].acos_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].acos_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acosh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].acosh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acot", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].acot_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acot_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].acot_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acot_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].acot_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acoth", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].acoth_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acsc", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].acsc_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acsc_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].acsc_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acsc_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].acsc_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acsch", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].acsch_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.add", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].add_prec_round_ref_ref(&p.y[i], s, RoundingMode::Nearest) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.add_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].add_mul_prec_round_ref_ref_ref(&p.y[i], &p.z[i], s, RoundingMode::Nearest) });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.agm", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].agm_prec_round_ref_ref(&p.y[i], s, RoundingMode::Nearest) });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asec", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].asec_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asec_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].asec_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asec_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].asec_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asech", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].asech_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asin", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].asin_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asin_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].asin_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asin_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].asin_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asinh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].asinh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atan", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].atan_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atan2", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].atan2_prec_round_ref_ref(&p.y[i], s, RoundingMode::Nearest) });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atan2_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].atan2_pi_prec_round_ref_ref(&p.y[i], s, RoundingMode::Nearest) });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atan2_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].atan2_with_period_prec_round_ref_ref(&p.y[i], 360, s, RoundingMode::Nearest) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atan_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].atan_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atan_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].atan_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atanh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].atanh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    time(o, "Float.eq", p, |i: usize| { p.x[i].eq(&p.x2[i]) });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    time(o, "Float.eq_abs", p, |i: usize| { p.x[i].eq_abs(&p.x2[i]) });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    time(o, "Float.clone", p, |i: usize| { p.x[i].clone() });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    time(o, "ComparableFloat.eq", p, |i: usize| { ComparableFloat(p.x[i].clone()) == ComparableFloat(p.x2[i].clone()) });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    time(o, "ComparableFloat.cmp", p, |i: usize| { ComparableFloat(p.x[i].clone()).cmp(&ComparableFloat(p.x2[i].clone())) });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cos", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].cos_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cos_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].cos_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cos_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].cos_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cosh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].cosh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cot", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].cot_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cot_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].cot_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cot_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].cot_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.coth", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].coth_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.csc", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].csc_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.csc_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].csc_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_45(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.csc_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].csc_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_46(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.csch", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].csch_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_47(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.div", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].div_prec_round_ref_ref(&p.y[i], s, RoundingMode::Nearest) });
}

fn run_48(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.exp", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].exp_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_49(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.exp_x_minus_1", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].exp_x_minus_1_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_50(o: Plan<'_>, p: &Pool) {
    time(o, "Float.abs", p, |i: usize| { p.x[i].clone().abs() });
}

fn run_51(o: Plan<'_>, p: &Pool) {
    time(o, "Float.decrement", p, |i: usize| { { let mut r = p.x[i].clone(); if !r.is_normal() { panic!(); } let o = r.decrement(); (o, r) } });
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
    run_20(o, p);
    run_21(o, p);
    run_22(o, p);
    run_23(o, p);
    run_24(o, p);
    run_25(o, p);
    run_26(o, p);
    run_27(o, p);
    run_28(o, p);
    run_29(o, p);
    run_30(o, p);
    run_31(o, p);
    run_32(o, p);
    run_33(o, p);
    run_34(o, p);
    run_35(o, p);
    run_36(o, p);
    run_37(o, p);
    run_38(o, p);
    run_39(o, p);
    run_40(o, p);
    run_41(o, p);
    run_42(o, p);
    run_43(o, p);
    run_44(o, p);
    run_45(o, p);
    run_46(o, p);
    run_47(o, p);
    run_48(o, p);
    run_49(o, p);
    run_50(o, p);
    run_51(o, p);
}

fn main() {
    main_with(false, run);
}
