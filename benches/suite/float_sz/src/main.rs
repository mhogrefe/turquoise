// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `float_sz`.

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
    time(o, "Float.sub", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sub_prec_round_ref_ref(&p.y[i], s, RoundingMode::Nearest) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    time(o, "Float.total_cmp", p, |i: usize| { p.x[i].total_cmp(&p.x2[i]) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.set", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; { let mut r = p.x[i].clone(); let o = r.set_prec_round(hs, RoundingMode::Nearest); (o, r) } });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_decimal_string", p, |i: usize| { p.x[i].to_decimal_string() });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_decimal_string_with_precision", p, |i: usize| { p.x[i].to_decimal_string_with_precision() });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_shortest_string", p, |i: usize| { p.x[i].to_shortest_string() });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_shortest_string_with_precision", p, |i: usize| { p.x[i].to_shortest_string_with_precision() });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_hex_string", p, |i: usize| { p.x[i].to_hex_string() });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_hex_string_upper", p, |i: usize| { p.x[i].to_hex_string_upper() });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_f64", p, |i: usize| { p.x[i].to_f64_round(RoundingMode::Nearest) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_f32", p, |i: usize| { p.x[i].to_f32_round(RoundingMode::Nearest) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    time(o, "Float.zero", p, |i: usize| { Float::zero() });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    time(o, "Float.ulp", p, |i: usize| { p.x[i].ulp() });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.unsigned_pow_unsigned", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::unsigned_pow_unsigned_prec_round(7, 1000, s, RoundingMode::Nearest) });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.unsigned_pow", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::unsigned_pow_prec_round_ref(7, &p.x[i], s, RoundingMode::Nearest) });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.two", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::two_prec(s) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    time(o, "Float.significand", p, |i: usize| { p.x[i].significand_ref().is_some() });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_significand", p, |i: usize| { p.x[i].to_significand() });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sec", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sec_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sec_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sec_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sec_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sec_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sech", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sech_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sin", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sin_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sin_cos", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sin_cos_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sin_cos_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sin_cos_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sin_cos_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sin_cos_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sin_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sin_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sin_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sin_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sinh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sinh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sinh_cosh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sinh_cosh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sqrt", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sqrt_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.square", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].square_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.sub_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].sub_mul_prec_round_ref_ref_ref(&p.y[i], &p.z[i], s, RoundingMode::Nearest) });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.tan", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].tan_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.tan_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].tan_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.tan_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].tan_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.tanh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].tanh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_integer", p, |i: usize| { guards::to_integer(&p.t[i]) });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_natural", p, |i: usize| { guards::to_natural(&p.t[i]) });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    time(o, "Float.shl", p, |i: usize| { p.x[i].clone() << 37u64 });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    time(o, "Float.shr", p, |i: usize| { p.x[i].clone() >> 37u64 });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    time(o, "Float.shl_i64", p, |i: usize| { p.x[i].clone() << -37i64 });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    time(o, "Float.shr_i64", p, |i: usize| { p.x[i].clone() >> -37i64 });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    time(o, "Float.shl_round", p, |i: usize| { p.x[i].clone().shl_round(37u64, RoundingMode::Nearest) });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    time(o, "Float.shr_round", p, |i: usize| { p.x[i].clone().shr_round(37u64, RoundingMode::Nearest) });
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
}

fn main() {
    main_with(false, run);
}
