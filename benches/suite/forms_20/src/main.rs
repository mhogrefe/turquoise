// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `forms_20`.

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
    time(o, "BigExponentFloat.exp_round_ref:r", p, |i: usize| { p.e[i].exp_round_ref(RoundingMode::Nearest) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().exp_prec_round(s, RoundingMode::Nearest) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.exp_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().exp_prec(s) });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.exp_prec_assign(s); (o, r) } });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.exp_round:v", p, |i: usize| { p.e[i].clone().exp_round(RoundingMode::Nearest) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.exp_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.exp_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.exp:v", p, |i: usize| { p.e[i].clone().exp() });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.exp:r", p, |i: usize| { (&p.e[i]).exp() });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.exp_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.exp_assign(); (o, r) } });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::exp_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::exp_rational_prec_ref(&p.p[i], s) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::exp_rational_prec(p.p[i].clone(), s) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_x_minus_1_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].exp_x_minus_1_prec_ref(s) });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.exp_x_minus_1_round_ref:r", p, |i: usize| { p.e[i].exp_x_minus_1_round_ref(RoundingMode::Nearest) });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_x_minus_1_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().exp_x_minus_1_prec_round(s, RoundingMode::Nearest) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_x_minus_1_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.exp_x_minus_1_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_x_minus_1_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().exp_x_minus_1_prec(s) });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_x_minus_1_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.exp_x_minus_1_prec_assign(s); (o, r) } });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.exp_x_minus_1_round:v", p, |i: usize| { p.e[i].clone().exp_x_minus_1_round(RoundingMode::Nearest) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.exp_x_minus_1_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.exp_x_minus_1_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.exp_x_minus_1:v", p, |i: usize| { p.e[i].clone().exp_x_minus_1() });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.exp_x_minus_1:r", p, |i: usize| { (&p.e[i]).exp_x_minus_1() });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.exp_x_minus_1_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.exp_x_minus_1_assign(); (o, r) } });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_x_minus_1_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::exp_x_minus_1_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_x_minus_1_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::exp_x_minus_1_rational_prec_ref(&p.p[i], s) });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_x_minus_1_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::exp_x_minus_1_rational_prec(p.p[i].clone(), s) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.fractional_part_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].clone().fractional_part_prec_round(s, RoundingMode::Nearest) });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.fractional_part_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].fractional_part_prec_ref(s) });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.fractional_part_round_ref:r", p, |i: usize| { p.et[i].fractional_part_round_ref(RoundingMode::Nearest) });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.fractional_part_ref:r", p, |i: usize| { p.et[i].fractional_part_ref() });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.fractional_part_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].clone().fractional_part_prec(s) });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.fractional_part_round:v", p, |i: usize| { p.et[i].clone().fractional_part_round(RoundingMode::Nearest) });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.fractional_part:v", p, |i: usize| { p.et[i].clone().fractional_part() });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.integer_and_fractional_parts_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].integer_and_fractional_parts_prec_ref(s, s) });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.integer_and_fractional_parts_round_ref:r", p, |i: usize| { p.et[i].integer_and_fractional_parts_round_ref(RoundingMode::Nearest) });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.integer_and_fractional_parts_ref:r", p, |i: usize| { p.et[i].integer_and_fractional_parts_ref() });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.integer_and_fractional_parts_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].clone().integer_and_fractional_parts_prec_round(s, s, RoundingMode::Nearest) });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.integer_and_fractional_parts_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].clone().integer_and_fractional_parts_prec(s, s) });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.integer_and_fractional_parts_round:v", p, |i: usize| { p.et[i].clone().integer_and_fractional_parts_round(RoundingMode::Nearest) });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.integer_and_fractional_parts:v", p, |i: usize| { p.et[i].clone().integer_and_fractional_parts() });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_f64:v", p, |i: usize| { BigExponentFloat::from_f64(p.fd[i]) });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_f32:v", p, |i: usize| { BigExponentFloat::from_f32(p.ff[i]) });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.one:", p, |i: usize| { BigExponentFloat::one() });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].ln_prec_ref(s) });
}

fn run_45(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.ln_round_ref:r", p, |i: usize| { p.e[i].ln_round_ref(RoundingMode::Nearest) });
}

fn run_46(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().ln_prec_round(s, RoundingMode::Nearest) });
}

fn run_47(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.ln_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_48(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().ln_prec(s) });
}

fn run_49(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.ln_prec_assign(s); (o, r) } });
}

fn run_50(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.ln_round:v", p, |i: usize| { p.e[i].clone().ln_round(RoundingMode::Nearest) });
}

fn run_51(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.ln_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.ln_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_52(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.ln:v", p, |i: usize| { p.e[i].clone().ln() });
}

fn run_53(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.ln:r", p, |i: usize| { (&p.e[i]).ln() });
}

fn run_54(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.ln_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.ln_assign(); (o, r) } });
}

fn run_55(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_1_plus_x_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].ln_1_plus_x_prec_ref(s) });
}

fn run_56(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.ln_1_plus_x_round_ref:r", p, |i: usize| { p.e[i].ln_1_plus_x_round_ref(RoundingMode::Nearest) });
}

fn run_57(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_1_plus_x_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().ln_1_plus_x_prec_round(s, RoundingMode::Nearest) });
}

fn run_58(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_1_plus_x_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.ln_1_plus_x_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_59(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_1_plus_x_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().ln_1_plus_x_prec(s) });
}

fn run_60(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_1_plus_x_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.ln_1_plus_x_prec_assign(s); (o, r) } });
}

fn run_61(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.ln_1_plus_x_round:v", p, |i: usize| { p.e[i].clone().ln_1_plus_x_round(RoundingMode::Nearest) });
}

fn run_62(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.ln_1_plus_x_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.ln_1_plus_x_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_63(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.ln_1_plus_x:v", p, |i: usize| { p.e[i].clone().ln_1_plus_x() });
}

fn run_64(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.ln_1_plus_x:r", p, |i: usize| { (&p.e[i]).ln_1_plus_x() });
}

fn run_65(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.ln_1_plus_x_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.ln_1_plus_x_assign(); (o, r) } });
}

fn run_66(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_1_plus_x_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::ln_1_plus_x_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_67(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_1_plus_x_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::ln_1_plus_x_rational_prec_ref(&p.p[i], s) });
}

fn run_68(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_1_plus_x_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::ln_1_plus_x_rational_prec(p.p[i].clone(), s) });
}

fn run_69(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::ln_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_70(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::ln_rational_prec_ref(&p.p[i], s) });
}

fn run_71(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::ln_rational_prec(p.p[i].clone(), s) });
}

fn run_72(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_10_prec_ref(s) });
}

fn run_73(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_10_round_ref:r", p, |i: usize| { p.e[i].log_base_10_round_ref(RoundingMode::Nearest) });
}

fn run_74(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().log_base_10_prec_round(s, RoundingMode::Nearest) });
}

fn run_75(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.log_base_10_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_76(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().log_base_10_prec(s) });
}

fn run_77(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.log_base_10_prec_assign(s); (o, r) } });
}

fn run_78(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_10_round:v", p, |i: usize| { p.e[i].clone().log_base_10_round(RoundingMode::Nearest) });
}

fn run_79(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_10_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.log_base_10_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_80(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_10:v", p, |i: usize| { p.e[i].clone().log_base_10() });
}

fn run_81(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_10:r", p, |i: usize| { (&p.e[i]).log_base_10() });
}

fn run_82(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_10_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.log_base_10_assign(); (o, r) } });
}

fn run_83(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_10_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_84(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_10_rational_prec_ref(&p.p[i], s) });
}

fn run_85(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_10_rational_prec(p.p[i].clone(), s) });
}

fn run_86(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_1_plus_x_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_10_1_plus_x_prec_ref(s) });
}

fn run_87(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_10_1_plus_x_round_ref:r", p, |i: usize| { p.e[i].log_base_10_1_plus_x_round_ref(RoundingMode::Nearest) });
}

fn run_88(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_1_plus_x_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().log_base_10_1_plus_x_prec_round(s, RoundingMode::Nearest) });
}

fn run_89(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_1_plus_x_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.log_base_10_1_plus_x_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_90(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_1_plus_x_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().log_base_10_1_plus_x_prec(s) });
}

fn run_91(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_1_plus_x_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.log_base_10_1_plus_x_prec_assign(s); (o, r) } });
}

fn run_92(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_10_1_plus_x_round:v", p, |i: usize| { p.e[i].clone().log_base_10_1_plus_x_round(RoundingMode::Nearest) });
}

fn run_93(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_10_1_plus_x_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.log_base_10_1_plus_x_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_94(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_10_1_plus_x:v", p, |i: usize| { p.e[i].clone().log_base_10_1_plus_x() });
}

fn run_95(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_10_1_plus_x:r", p, |i: usize| { (&p.e[i]).log_base_10_1_plus_x() });
}

fn run_96(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_10_1_plus_x_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.log_base_10_1_plus_x_assign(); (o, r) } });
}

fn run_97(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_1_plus_x_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_10_1_plus_x_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_98(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_1_plus_x_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_10_1_plus_x_rational_prec_ref(&p.p[i], s) });
}

fn run_99(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_1_plus_x_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_10_1_plus_x_rational_prec(p.p[i].clone(), s) });
}

fn run_100(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_1_plus_x_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_1_plus_x_prec_ref(7, s) });
}

fn run_101(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_1_plus_x_round_ref:r", p, |i: usize| { p.e[i].log_base_1_plus_x_round_ref(7, RoundingMode::Nearest) });
}

fn run_102(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_1_plus_x_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().log_base_1_plus_x_prec_round(7, s, RoundingMode::Nearest) });
}

fn run_103(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_1_plus_x_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.log_base_1_plus_x_prec_round_assign(7, s, RoundingMode::Nearest); (o, r) } });
}

fn run_104(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_1_plus_x_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().log_base_1_plus_x_prec(7, s) });
}

fn run_105(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_1_plus_x_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.log_base_1_plus_x_prec_assign(7, s); (o, r) } });
}

fn run_106(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_1_plus_x_round:v", p, |i: usize| { p.e[i].clone().log_base_1_plus_x_round(7, RoundingMode::Nearest) });
}

fn run_107(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_1_plus_x_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.log_base_1_plus_x_round_assign(7, RoundingMode::Nearest); (o, r) } });
}

fn run_108(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_1_plus_x:v", p, |i: usize| { p.e[i].clone().log_base_1_plus_x(7) });
}

fn run_109(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_1_plus_x:r", p, |i: usize| { (&p.e[i]).log_base_1_plus_x(7) });
}

fn run_110(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_1_plus_x_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.log_base_1_plus_x_assign(7); (o, r) } });
}

fn run_111(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_1_plus_x_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_1_plus_x_rational_prec_round(p.p[i].clone(), 7, s, RoundingMode::Nearest) });
}

fn run_112(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_1_plus_x_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_1_plus_x_rational_prec_ref(&p.p[i], 7, s) });
}

fn run_113(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_1_plus_x_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_1_plus_x_rational_prec(p.p[i].clone(), 7, s) });
}

fn run_114(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_2_prec_ref(s) });
}

fn run_115(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_2_round_ref:r", p, |i: usize| { p.e[i].log_base_2_round_ref(RoundingMode::Nearest) });
}

fn run_116(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().log_base_2_prec_round(s, RoundingMode::Nearest) });
}

fn run_117(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.log_base_2_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_118(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().log_base_2_prec(s) });
}

fn run_119(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.log_base_2_prec_assign(s); (o, r) } });
}

fn run_120(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_2_round:v", p, |i: usize| { p.e[i].clone().log_base_2_round(RoundingMode::Nearest) });
}

fn run_121(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_2_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.log_base_2_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_122(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_2:v", p, |i: usize| { p.e[i].clone().log_base_2() });
}

fn run_123(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_2:r", p, |i: usize| { (&p.e[i]).log_base_2() });
}

fn run_124(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_2_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.log_base_2_assign(); (o, r) } });
}

fn run_125(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_2_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_126(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_2_rational_prec_ref(&p.p[i], s) });
}

fn run_127(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_2_rational_prec(p.p[i].clone(), s) });
}

fn run_128(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_1_plus_x_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_2_1_plus_x_prec_ref(s) });
}

fn run_129(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_2_1_plus_x_round_ref:r", p, |i: usize| { p.e[i].log_base_2_1_plus_x_round_ref(RoundingMode::Nearest) });
}

fn run_130(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_1_plus_x_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().log_base_2_1_plus_x_prec_round(s, RoundingMode::Nearest) });
}

fn run_131(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_1_plus_x_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.log_base_2_1_plus_x_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_132(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_1_plus_x_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().log_base_2_1_plus_x_prec(s) });
}

fn run_133(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_1_plus_x_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.log_base_2_1_plus_x_prec_assign(s); (o, r) } });
}

fn run_134(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_2_1_plus_x_round:v", p, |i: usize| { p.e[i].clone().log_base_2_1_plus_x_round(RoundingMode::Nearest) });
}

fn run_135(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_2_1_plus_x_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.log_base_2_1_plus_x_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_136(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_2_1_plus_x:v", p, |i: usize| { p.e[i].clone().log_base_2_1_plus_x() });
}

fn run_137(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_2_1_plus_x:r", p, |i: usize| { (&p.e[i]).log_base_2_1_plus_x() });
}

fn run_138(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_2_1_plus_x_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.log_base_2_1_plus_x_assign(); (o, r) } });
}

fn run_139(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_1_plus_x_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_2_1_plus_x_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_140(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_1_plus_x_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_2_1_plus_x_rational_prec_ref(&p.p[i], s) });
}

fn run_141(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_1_plus_x_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_2_1_plus_x_rational_prec(p.p[i].clone(), s) });
}

fn run_142(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_prec_ref(7, s) });
}

fn run_143(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_round_ref:r", p, |i: usize| { p.e[i].log_base_round_ref(7, RoundingMode::Nearest) });
}

fn run_144(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().log_base_prec_round(7, s, RoundingMode::Nearest) });
}

fn run_145(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.log_base_prec_round_assign(7, s, RoundingMode::Nearest); (o, r) } });
}

fn run_146(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().log_base_prec(7, s) });
}

fn run_147(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.log_base_prec_assign(7, s); (o, r) } });
}

fn run_148(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_round:v", p, |i: usize| { p.e[i].clone().log_base_round(7, RoundingMode::Nearest) });
}

fn run_149(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.log_base_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.log_base_round_assign(7, RoundingMode::Nearest); (o, r) } });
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
    run_52(o, p);
    run_53(o, p);
    run_54(o, p);
    run_55(o, p);
    run_56(o, p);
    run_57(o, p);
    run_58(o, p);
    run_59(o, p);
    run_60(o, p);
    run_61(o, p);
    run_62(o, p);
    run_63(o, p);
    run_64(o, p);
    run_65(o, p);
    run_66(o, p);
    run_67(o, p);
    run_68(o, p);
    run_69(o, p);
    run_70(o, p);
    run_71(o, p);
    run_72(o, p);
    run_73(o, p);
    run_74(o, p);
    run_75(o, p);
    run_76(o, p);
    run_77(o, p);
    run_78(o, p);
    run_79(o, p);
    run_80(o, p);
    run_81(o, p);
    run_82(o, p);
    run_83(o, p);
    run_84(o, p);
    run_85(o, p);
    run_86(o, p);
    run_87(o, p);
    run_88(o, p);
    run_89(o, p);
    run_90(o, p);
    run_91(o, p);
    run_92(o, p);
    run_93(o, p);
    run_94(o, p);
    run_95(o, p);
    run_96(o, p);
    run_97(o, p);
    run_98(o, p);
    run_99(o, p);
    run_100(o, p);
    run_101(o, p);
    run_102(o, p);
    run_103(o, p);
    run_104(o, p);
    run_105(o, p);
    run_106(o, p);
    run_107(o, p);
    run_108(o, p);
    run_109(o, p);
    run_110(o, p);
    run_111(o, p);
    run_112(o, p);
    run_113(o, p);
    run_114(o, p);
    run_115(o, p);
    run_116(o, p);
    run_117(o, p);
    run_118(o, p);
    run_119(o, p);
    run_120(o, p);
    run_121(o, p);
    run_122(o, p);
    run_123(o, p);
    run_124(o, p);
    run_125(o, p);
    run_126(o, p);
    run_127(o, p);
    run_128(o, p);
    run_129(o, p);
    run_130(o, p);
    run_131(o, p);
    run_132(o, p);
    run_133(o, p);
    run_134(o, p);
    run_135(o, p);
    run_136(o, p);
    run_137(o, p);
    run_138(o, p);
    run_139(o, p);
    run_140(o, p);
    run_141(o, p);
    run_142(o, p);
    run_143(o, p);
    run_144(o, p);
    run_145(o, p);
    run_146(o, p);
    run_147(o, p);
    run_148(o, p);
    run_149(o, p);
}

fn main() {
    main_with(false, run);
}
