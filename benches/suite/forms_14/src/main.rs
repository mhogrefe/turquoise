// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `forms_14`.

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
    time(o, "Float.to_integer_ref:r", p, |i: usize| { p.t[i].to_integer_ref() });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_integer_round:v", p, |i: usize| { { let r = p.t[i].clone(); if !r.is_finite() { panic!(); } r.to_integer_round(RoundingMode::Nearest) } });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_integer:v", p, |i: usize| { p.t[i].clone().to_integer() });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_natural_ref:r", p, |i: usize| { p.t[i].to_natural_ref() });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_natural_round:v", p, |i: usize| { { let r = p.t[i].clone(); if !r.is_finite() || r.is_sign_negative() { panic!(); } r.to_natural_round(RoundingMode::Nearest) } });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_natural:v", p, |i: usize| { p.t[i].clone().to_natural() });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_then_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].clone().round_to_integer_then_prec_round(RoundingMode::Nearest, s, RoundingMode::Nearest) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_ties_away_then_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].clone().round_to_integer_ties_away_then_prec_round(s, RoundingMode::Nearest) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].clone().round_to_integer_prec_round(s, RoundingMode::Nearest) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].clone().round_to_integer_prec(s) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].round_to_integer_prec_ref(s) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    time(o, "Float.round_to_integer_round:v", p, |i: usize| { p.t[i].clone().round_to_integer_round(RoundingMode::Nearest) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    time(o, "Float.round_to_integer_round_ref:r", p, |i: usize| { p.t[i].round_to_integer_round_ref(RoundingMode::Nearest) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    time(o, "Float.round_to_integer:v", p, |i: usize| { p.t[i].clone().round_to_integer() });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    time(o, "Float.round_to_integer_ref:r", p, |i: usize| { p.t[i].round_to_integer_ref() });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_ties_away_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].clone().round_to_integer_ties_away_prec(s) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    time(o, "Float.round_to_integer_ties_away_ref:r", p, |i: usize| { p.t[i].round_to_integer_ties_away_ref() });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    time(o, "Float.round_to_integer_ties_away:v", p, |i: usize| { p.t[i].clone().round_to_integer_ties_away() });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_ref_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_prec_ref_ref(&p.ey[i], s) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_round_ref_ref:rr", p, |i: usize| { p.e[i].add_round_ref_ref(&p.ey[i], RoundingMode::Nearest) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_round:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_prec_round(p.ey[i].clone(), s, RoundingMode::Nearest) });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_round_val_ref:vr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_prec_round_val_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_round_ref_val:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_prec_round_ref_val(p.ey[i].clone(), s, RoundingMode::Nearest) });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_round_assign:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_prec_round_assign(p.ey[i].clone(), s, RoundingMode::Nearest); (o, r) } });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_round_assign_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_prec_round_assign_ref(&p.ey[i], s, RoundingMode::Nearest); (o, r) } });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_prec(p.ey[i].clone(), s) });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_val_ref:vr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_prec_val_ref(&p.ey[i], s) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_ref_val:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_prec_ref_val(p.ey[i].clone(), s) });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_assign:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_prec_assign(p.ey[i].clone(), s); (o, r) } });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_assign_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_prec_assign_ref(&p.ey[i], s); (o, r) } });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_round:vv", p, |i: usize| { p.e[i].clone().add_round(p.ey[i].clone(), RoundingMode::Nearest) });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_round_val_ref:vr", p, |i: usize| { p.e[i].clone().add_round_val_ref(&p.ey[i], RoundingMode::Nearest) });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_round_ref_val:rv", p, |i: usize| { p.e[i].add_round_ref_val(p.ey[i].clone(), RoundingMode::Nearest) });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_round_assign:rv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_round_assign(p.ey[i].clone(), RoundingMode::Nearest); (o, r) } });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_round_assign_ref:rr", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_round_assign_ref(&p.ey[i], RoundingMode::Nearest); (o, r) } });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add:vv", p, |i: usize| { p.e[i].clone().add(p.ey[i].clone()) });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add:vr", p, |i: usize| { p.e[i].clone().add(&p.ey[i]) });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add:rv", p, |i: usize| { (&p.e[i]).add(p.ey[i].clone()) });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add:rr", p, |i: usize| { (&p.e[i]).add(&p.ey[i]) });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_assign:rv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_assign(p.ey[i].clone()); (o, r) } });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_assign:rr", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_assign(&p.ey[i]); (o, r) } });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_ref_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_prec_ref_ref(&p.ey[i], s) });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_round_ref_ref:rr", p, |i: usize| { p.e[i].sub_round_ref_ref(&p.ey[i], RoundingMode::Nearest) });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_round:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().sub_prec_round(p.ey[i].clone(), s, RoundingMode::Nearest) });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_round_val_ref:vr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().sub_prec_round_val_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_45(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_round_ref_val:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_prec_round_ref_val(p.ey[i].clone(), s, RoundingMode::Nearest) });
}

fn run_46(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_round_assign:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.sub_prec_round_assign(p.ey[i].clone(), s, RoundingMode::Nearest); (o, r) } });
}

fn run_47(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_round_assign_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.sub_prec_round_assign_ref(&p.ey[i], s, RoundingMode::Nearest); (o, r) } });
}

fn run_48(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().sub_prec(p.ey[i].clone(), s) });
}

fn run_49(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_val_ref:vr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().sub_prec_val_ref(&p.ey[i], s) });
}

fn run_50(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_ref_val:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_prec_ref_val(p.ey[i].clone(), s) });
}

fn run_51(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_assign:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.sub_prec_assign(p.ey[i].clone(), s); (o, r) } });
}

fn run_52(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_assign_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.sub_prec_assign_ref(&p.ey[i], s); (o, r) } });
}

fn run_53(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_round:vv", p, |i: usize| { p.e[i].clone().sub_round(p.ey[i].clone(), RoundingMode::Nearest) });
}

fn run_54(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_round_val_ref:vr", p, |i: usize| { p.e[i].clone().sub_round_val_ref(&p.ey[i], RoundingMode::Nearest) });
}

fn run_55(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_round_ref_val:rv", p, |i: usize| { p.e[i].sub_round_ref_val(p.ey[i].clone(), RoundingMode::Nearest) });
}

fn run_56(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_round_assign:rv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.sub_round_assign(p.ey[i].clone(), RoundingMode::Nearest); (o, r) } });
}

fn run_57(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_round_assign_ref:rr", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.sub_round_assign_ref(&p.ey[i], RoundingMode::Nearest); (o, r) } });
}

fn run_58(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub:vv", p, |i: usize| { p.e[i].clone().sub(p.ey[i].clone()) });
}

fn run_59(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub:vr", p, |i: usize| { p.e[i].clone().sub(&p.ey[i]) });
}

fn run_60(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub:rv", p, |i: usize| { (&p.e[i]).sub(p.ey[i].clone()) });
}

fn run_61(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub:rr", p, |i: usize| { (&p.e[i]).sub(&p.ey[i]) });
}

fn run_62(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_assign:rv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.sub_assign(p.ey[i].clone()); (o, r) } });
}

fn run_63(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_natural:v", p, |i: usize| { BigExponentFloat::from_natural(p.a[i].clone()) });
}

fn run_64(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_integer:v", p, |i: usize| { BigExponentFloat::from_integer(p.j[i].clone()) });
}

fn run_65(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_decimal_string:r", p, |i: usize| { BigExponentFloat::from_decimal_string(&p.sx[i]) });
}

fn run_66(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_f64:v", p, |i: usize| { BigExponentFloat::from_f64(p.fd[i]) });
}

fn run_67(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_f32:v", p, |i: usize| { BigExponentFloat::from_f32(p.ff[i]) });
}

fn run_68(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_prec_ref_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_prec_ref_ref(&p.ey[i], s) });
}

fn run_69(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.mul_round_ref_ref:rr", p, |i: usize| { p.e[i].mul_round_ref_ref(&p.ey[i], RoundingMode::Nearest) });
}

fn run_70(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_prec_round:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().mul_prec_round(p.ey[i].clone(), s, RoundingMode::Nearest) });
}

fn run_71(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_prec_round_val_ref:vr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().mul_prec_round_val_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_72(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_prec_round_ref_val:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_prec_round_ref_val(p.ey[i].clone(), s, RoundingMode::Nearest) });
}

fn run_73(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_prec_round_assign:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.mul_prec_round_assign(p.ey[i].clone(), s, RoundingMode::Nearest); (o, r) } });
}

fn run_74(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_prec_round_assign_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.mul_prec_round_assign_ref(&p.ey[i], s, RoundingMode::Nearest); (o, r) } });
}

fn run_75(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_prec:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().mul_prec(p.ey[i].clone(), s) });
}

fn run_76(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_prec_val_ref:vr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().mul_prec_val_ref(&p.ey[i], s) });
}

fn run_77(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_prec_ref_val:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_prec_ref_val(p.ey[i].clone(), s) });
}

fn run_78(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_prec_assign:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.mul_prec_assign(p.ey[i].clone(), s); (o, r) } });
}

fn run_79(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_prec_assign_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.mul_prec_assign_ref(&p.ey[i], s); (o, r) } });
}

fn run_80(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.mul_round:vv", p, |i: usize| { p.e[i].clone().mul_round(p.ey[i].clone(), RoundingMode::Nearest) });
}

fn run_81(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.mul_round_val_ref:vr", p, |i: usize| { p.e[i].clone().mul_round_val_ref(&p.ey[i], RoundingMode::Nearest) });
}

fn run_82(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.mul_round_ref_val:rv", p, |i: usize| { p.e[i].mul_round_ref_val(p.ey[i].clone(), RoundingMode::Nearest) });
}

fn run_83(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.mul_round_assign:rv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.mul_round_assign(p.ey[i].clone(), RoundingMode::Nearest); (o, r) } });
}

fn run_84(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.mul_round_assign_ref:rr", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.mul_round_assign_ref(&p.ey[i], RoundingMode::Nearest); (o, r) } });
}

fn run_85(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.mul:vv", p, |i: usize| { p.e[i].clone().mul(p.ey[i].clone()) });
}

fn run_86(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.mul:vr", p, |i: usize| { p.e[i].clone().mul(&p.ey[i]) });
}

fn run_87(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.mul:rv", p, |i: usize| { (&p.e[i]).mul(p.ey[i].clone()) });
}

fn run_88(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.mul:rr", p, |i: usize| { (&p.e[i]).mul(&p.ey[i]) });
}

fn run_89(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.mul_assign:rv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.mul_assign(p.ey[i].clone()); (o, r) } });
}

fn run_90(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.mul_assign:rr", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.mul_assign(&p.ey[i]); (o, r) } });
}

fn run_91(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.square_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].square_prec_ref(s) });
}

fn run_92(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.square_round_ref:r", p, |i: usize| { p.e[i].square_round_ref(RoundingMode::Nearest) });
}

fn run_93(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.square_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().square_prec_round(s, RoundingMode::Nearest) });
}

fn run_94(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.square_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.square_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_95(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.square_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().square_prec(s) });
}

fn run_96(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.square_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.square_prec_assign(s); (o, r) } });
}

fn run_97(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.square_round:v", p, |i: usize| { p.e[i].clone().square_round(RoundingMode::Nearest) });
}

fn run_98(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.square_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.square_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_99(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.square:v", p, |i: usize| { p.e[i].clone().square() });
}

fn run_100(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.square:r", p, |i: usize| { (&p.e[i]).square() });
}

fn run_101(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.square_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.square_assign(); (o, r) } });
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
}

fn main() {
    main_with(false, run);
}
