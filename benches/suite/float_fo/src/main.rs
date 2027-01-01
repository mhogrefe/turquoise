// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `float_fo`.

// Written by benches/generate/gen.py.

#![allow(unused_imports)]

use base::arithmetic::*;
use base::bits::BitAccess;
use base::conversion::*;
use base::digits::Digits;
use base::rounding::*;
use base::strings::*;
use big_exponent_float::BigExponentFloat;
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
    time(o, "Float.from_natural", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::from_natural_prec_round(p.a[i].clone(), s, RoundingMode::Nearest) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.from_integer", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::from_integer_prec_round(p.j[i].clone(), s, RoundingMode::Nearest) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.from_float_prec", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; Float::from_float_prec_round_ref(&p.x[i], hs, RoundingMode::Nearest) });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    time(o, "Float.fmt", p, |i: usize| { format!("{}", p.x[i]) });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.from_decimal_string", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::from_decimal_string_prec_round(&p.sx[i], s, RoundingMode::Nearest) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    time(o, "Float.from_str", p, |i: usize| { Float::from_str(&p.sx[i]) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.fractional_part", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].fractional_part_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.integer_and_fractional_parts", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].integer_and_fractional_parts_prec_round_ref(s, s, RoundingMode::Nearest) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    time(o, "Float.from_hex_string", p, |i: usize| { Float::from_hex_string(&p.hx[i]) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.from_f64", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::from_f64_prec_round(p.fd[i], s, RoundingMode::Nearest) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.from_f32", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::from_f32_prec_round(p.ff[i], s, RoundingMode::Nearest) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    time(o, "Float.nan", p, |i: usize| { Float::nan() });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    time(o, "Float.infinity", p, |i: usize| { Float::infinity() });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    time(o, "Float.negative_infinity", p, |i: usize| { Float::negative_infinity() });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    time(o, "Float.negative_zero", p, |i: usize| { Float::negative_zero() });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.one", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::one_prec(s) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    time(o, "Float.is_nan", p, |i: usize| { p.x[i].is_nan() });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    time(o, "Float.is_infinite", p, |i: usize| { p.x[i].is_infinite() });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    time(o, "Float.is_zero", p, |i: usize| { p.x[i].is_zero() });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    time(o, "Float.is_finite", p, |i: usize| { p.x[i].is_finite() });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    time(o, "Float.is_sign_negative", p, |i: usize| { p.x[i].is_sign_negative() });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    time(o, "Float.get_prec", p, |i: usize| { p.x[i].get_prec() });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    time(o, "Float.get_exponent", p, |i: usize| { p.x[i].get_exponent() });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    time(o, "Float.into_big_exponent_float", p, |i: usize| { p.x[i].clone().into_big_exponent_float() });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    time(o, "Float.neg", p, |i: usize| { p.x[i].clone().neg() });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.ln", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].ln_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.ln_1_plus_x", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].ln_1_plus_x_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.ln_2", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::ln_2_prec_round(s, RoundingMode::Nearest) });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_10", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].log_base_10_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_10_1_plus_x", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].log_base_10_1_plus_x_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_1_plus_x", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].log_base_1_plus_x_prec_round_ref(7, s, RoundingMode::Nearest) });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_2", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].log_base_2_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_2_1_plus_x", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].log_base_2_1_plus_x_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].log_base_prec_round_ref(7, s, RoundingMode::Nearest) });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_power_of_2", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].log_base_power_of_2_prec_round_ref(3, s, RoundingMode::Nearest) });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_power_of_2_1_plus_x", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].log_base_power_of_2_1_plus_x_prec_round_ref(3, s, RoundingMode::Nearest) });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.max", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].max_prec_round_ref_ref(&p.y[i], s, RoundingMode::Nearest) });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.min", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].min_prec_round_ref_ref(&p.y[i], s, RoundingMode::Nearest) });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].mul_prec_round_ref_ref(&p.y[i], s, RoundingMode::Nearest) });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.mul_add_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].mul_add_mul_prec_round_ref_ref_ref_ref(&p.y[i], &p.z[i], &p.w[i], s, RoundingMode::Nearest) });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.mul_sub_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].mul_sub_mul_prec_round_ref_ref_ref_ref(&p.y[i], &p.z[i], &p.w[i], s, RoundingMode::Nearest) });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    time(o, "Float.increment", p, |i: usize| { { let mut r = p.x[i].clone(); if !r.is_normal() { panic!(); } let o = r.increment(); (o, r) } });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    time(o, "Float.is_normal", p, |i: usize| { p.x[i].is_normal() });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.one_half", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::one_half_prec(s) });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.negative_one", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::negative_one_prec(s) });
}

fn run_45(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.max_finite_value_with", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::max_finite_value_with_prec(s) });
}

fn run_46(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.min_positive_value", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::min_positive_value_prec(s) });
}

fn run_47(o: Plan<'_>, p: &Pool) {
    time(o, "Float.get_min_prec", p, |i: usize| { p.x[i].get_min_prec() });
}

fn run_48(o: Plan<'_>, p: &Pool) {
    time(o, "Float.into_significand", p, |i: usize| { p.x[i].clone().into_significand() });
}

fn run_49(o: Plan<'_>, p: &Pool) {
    time(o, "Float.is_power_of_2", p, |i: usize| { p.x[i].is_power_of_2() });
}

fn run_50(o: Plan<'_>, p: &Pool) {
    time(o, "Float.is_integer", p, |i: usize| { p.t[i].is_integer() });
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
}

fn main() {
    main_with(false, run);
}
