// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `float_ae_q`.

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
    time(o, "Float.acos_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acos_rational_prec_round_ref(&p.h[i], s, RoundingMode::Nearest) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acos_pi_rational_prec_round_ref(&p.h[i], s, RoundingMode::Nearest) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acos_with_period_rational_prec_round_ref(&p.h[i], 360, s, RoundingMode::Nearest) });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acosh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acosh_rational_prec_round_ref(&p.g[i], s, RoundingMode::Nearest) });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acot_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acot_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acot_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acot_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acot_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acot_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acoth_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acoth_rational_prec_round_ref(&p.g[i], s, RoundingMode::Nearest) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acsc_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acsc_rational_prec_round_ref(&p.g[i], s, RoundingMode::Nearest) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acsc_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acsc_pi_rational_prec_round_ref(&p.g[i], s, RoundingMode::Nearest) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acsc_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acsc_with_period_rational_prec_round_ref(&p.g[i], 360, s, RoundingMode::Nearest) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acsch_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acsch_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.add_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].add_mul_rational_prec_round_ref_ref_ref(&p.y[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.add_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].add_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.agm_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::agm_rational_prec_round_ref_ref(&p.p[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.agm_float_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].agm_float_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asec_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::asec_rational_prec_round_ref(&p.g[i], s, RoundingMode::Nearest) });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asec_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::asec_pi_rational_prec_round_ref(&p.g[i], s, RoundingMode::Nearest) });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asec_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::asec_with_period_rational_prec_round_ref(&p.g[i], 360, s, RoundingMode::Nearest) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asech_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::asech_rational_prec_round_ref(&p.h[i], s, RoundingMode::Nearest) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asin_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::asin_rational_prec_round_ref(&p.h[i], s, RoundingMode::Nearest) });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asin_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::asin_pi_rational_prec_round_ref(&p.h[i], s, RoundingMode::Nearest) });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asin_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::asin_with_period_rational_prec_round_ref(&p.h[i], 360, s, RoundingMode::Nearest) });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.asinh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::asinh_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atan_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::atan_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atan2_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::atan2_rational_prec_round_ref(&p.p[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atan2_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::atan2_pi_rational_prec_round_ref(&p.p[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atan2_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::atan2_with_period_rational_prec_round_ref(&p.p[i], &p.q[i], 360, s, RoundingMode::Nearest) });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atan_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::atan_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atan_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::atan_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.atanh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::atanh_rational_prec_round_ref(&p.h[i], s, RoundingMode::Nearest) });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cos_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::cos_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cos_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::cos_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cos_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::cos_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cosh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::cosh_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cot_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::cot_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cot_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::cot_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.cot_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::cot_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.coth_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::coth_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.csc_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::csc_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.csc_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::csc_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.csc_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::csc_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.csch_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::csch_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.div_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.y[i].div_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.exp_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::exp_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_45(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.exp_x_minus_1_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::exp_x_minus_1_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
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
}

fn main() {
    main_with(false, run);
}
