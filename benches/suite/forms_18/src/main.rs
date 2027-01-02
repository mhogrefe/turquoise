// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `forms_18`.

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
    time(o, "BigExponentFloat.atan2_pi_rational_prec_round:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan2_pi_rational_prec_round(p.p[i].clone(), p.q[i].clone(), s, RoundingMode::Nearest) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_pi_rational_prec:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan2_pi_rational_prec(p.p[i].clone(), p.q[i].clone(), s) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_prec_ref_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].atan2_with_period_prec_ref_ref(&p.ey[i], 360, s) });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan2_with_period_round_ref_ref:rr", p, |i: usize| { p.e[i].atan2_with_period_round_ref_ref(&p.ey[i], 360, RoundingMode::Nearest) });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_prec_round:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().atan2_with_period_prec_round(p.ey[i].clone(), 360, s, RoundingMode::Nearest) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_prec:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().atan2_with_period_prec(p.ey[i].clone(), 360, s) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan2_with_period_round:vv", p, |i: usize| { p.e[i].clone().atan2_with_period_round(p.ey[i].clone(), 360, RoundingMode::Nearest) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_prec_round_val_ref:vr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().atan2_with_period_prec_round_val_ref(&p.ey[i], 360, s, RoundingMode::Nearest) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_prec_val_ref:vr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().atan2_with_period_prec_val_ref(&p.ey[i], 360, s) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan2_with_period_round_val_ref:vr", p, |i: usize| { p.e[i].clone().atan2_with_period_round_val_ref(&p.ey[i], 360, RoundingMode::Nearest) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_prec_round_ref_val:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].atan2_with_period_prec_round_ref_val(p.ey[i].clone(), 360, s, RoundingMode::Nearest) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_prec_ref_val:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].atan2_with_period_prec_ref_val(p.ey[i].clone(), 360, s) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan2_with_period_round_ref_val:rv", p, |i: usize| { p.e[i].atan2_with_period_round_ref_val(p.ey[i].clone(), 360, RoundingMode::Nearest) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_prec_round_assign:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.atan2_with_period_prec_round_assign(p.ey[i].clone(), 360, s, RoundingMode::Nearest); (o, r) } });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_prec_assign:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.atan2_with_period_prec_assign(p.ey[i].clone(), 360, s); (o, r) } });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan2_with_period_round_assign:rv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.atan2_with_period_round_assign(p.ey[i].clone(), 360, RoundingMode::Nearest); (o, r) } });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_prec_round_assign_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.atan2_with_period_prec_round_assign_ref(&p.ey[i], 360, s, RoundingMode::Nearest); (o, r) } });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_prec_assign_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.atan2_with_period_prec_assign_ref(&p.ey[i], 360, s); (o, r) } });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan2_with_period_round_assign_ref:rr", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.atan2_with_period_round_assign_ref(&p.ey[i], 360, RoundingMode::Nearest); (o, r) } });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_rational_prec_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan2_with_period_rational_prec_ref(&p.p[i], &p.q[i], 360, s) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_rational_prec_round:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan2_with_period_rational_prec_round(p.p[i].clone(), p.q[i].clone(), 360, s, RoundingMode::Nearest) });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_rational_prec:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan2_with_period_rational_prec(p.p[i].clone(), p.q[i].clone(), 360, s) });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_pi_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].atan_pi_prec_ref(s) });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan_pi_round_ref:r", p, |i: usize| { p.e[i].atan_pi_round_ref(RoundingMode::Nearest) });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_pi_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().atan_pi_prec_round(s, RoundingMode::Nearest) });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_pi_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.atan_pi_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_pi_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().atan_pi_prec(s) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_pi_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.atan_pi_prec_assign(s); (o, r) } });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan_pi_round:v", p, |i: usize| { p.e[i].clone().atan_pi_round(RoundingMode::Nearest) });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan_pi_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.atan_pi_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan_pi:v", p, |i: usize| { p.e[i].clone().atan_pi() });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan_pi_ref:r", p, |i: usize| { p.e[i].atan_pi_ref() });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan_pi_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.atan_pi_assign(); (o, r) } });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_pi_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan_pi_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_pi_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan_pi_rational_prec_ref(&p.p[i], s) });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_pi_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan_pi_rational_prec(p.p[i].clone(), s) });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_with_period_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].atan_with_period_prec_ref(360, s) });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan_with_period_round_ref:r", p, |i: usize| { p.e[i].atan_with_period_round_ref(360, RoundingMode::Nearest) });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_with_period_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().atan_with_period_prec_round(360, s, RoundingMode::Nearest) });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_with_period_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.atan_with_period_prec_round_assign(360, s, RoundingMode::Nearest); (o, r) } });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_with_period_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().atan_with_period_prec(360, s) });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_with_period_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.atan_with_period_prec_assign(360, s); (o, r) } });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan_with_period_round:v", p, |i: usize| { p.e[i].clone().atan_with_period_round(360, RoundingMode::Nearest) });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan_with_period_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.atan_with_period_round_assign(360, RoundingMode::Nearest); (o, r) } });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan_with_period:v", p, |i: usize| { p.e[i].clone().atan_with_period(360) });
}

fn run_45(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan_with_period_ref:r", p, |i: usize| { p.e[i].atan_with_period_ref(360) });
}

fn run_46(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atan_with_period_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.atan_with_period_assign(360); (o, r) } });
}

fn run_47(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_with_period_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan_with_period_rational_prec_round(p.p[i].clone(), 360, s, RoundingMode::Nearest) });
}

fn run_48(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_with_period_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan_with_period_rational_prec_ref(&p.p[i], 360, s) });
}

fn run_49(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_with_period_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan_with_period_rational_prec(p.p[i].clone(), 360, s) });
}

fn run_50(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atanh_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ef[i].atanh_prec_ref(s) });
}

fn run_51(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atanh_round_ref:r", p, |i: usize| { p.ef[i].atanh_round_ref(RoundingMode::Nearest) });
}

fn run_52(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atanh_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ef[i].clone().atanh_prec_round(s, RoundingMode::Nearest) });
}

fn run_53(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atanh_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.ef[i].clone(); let o = r.atanh_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_54(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atanh_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ef[i].clone().atanh_prec(s) });
}

fn run_55(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atanh_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.ef[i].clone(); let o = r.atanh_prec_assign(s); (o, r) } });
}

fn run_56(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atanh_round:v", p, |i: usize| { p.ef[i].clone().atanh_round(RoundingMode::Nearest) });
}

fn run_57(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atanh_round_assign:r", p, |i: usize| { { let mut r = p.ef[i].clone(); let o = r.atanh_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_58(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atanh:v", p, |i: usize| { p.ef[i].clone().atanh() });
}

fn run_59(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atanh:r", p, |i: usize| { (&p.ef[i]).atanh() });
}

fn run_60(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.atanh_assign:r", p, |i: usize| { { let mut r = p.ef[i].clone(); let o = r.atanh_assign(); (o, r) } });
}

fn run_61(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atanh_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atanh_rational_prec_round(p.h[i].clone(), s, RoundingMode::Nearest) });
}

fn run_62(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atanh_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atanh_rational_prec_ref(&p.h[i], s) });
}

fn run_63(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atanh_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atanh_rational_prec(p.h[i].clone(), s) });
}

fn run_64(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.pi_prec:", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::pi_prec(s) });
}

fn run_65(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_2_prec:", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::ln_2_prec(s) });
}

fn run_66(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_natural:v", p, |i: usize| { BigExponentFloat::from_natural(p.a[i].clone()) });
}

fn run_67(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_integer:v", p, |i: usize| { BigExponentFloat::from_integer(p.j[i].clone()) });
}

fn run_68(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_float_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; BigExponentFloat::from_float_prec_round(p.e[i].clone(), hs, RoundingMode::Nearest) });
}

fn run_69(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].cos_prec_ref(s) });
}

fn run_70(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_round_ref:r", p, |i: usize| { p.e[i].cos_round_ref(RoundingMode::Nearest) });
}

fn run_71(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().cos_prec_round(s, RoundingMode::Nearest) });
}

fn run_72(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.cos_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_73(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().cos_prec(s) });
}

fn run_74(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.cos_prec_assign(s); (o, r) } });
}

fn run_75(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_round:v", p, |i: usize| { p.e[i].clone().cos_round(RoundingMode::Nearest) });
}

fn run_76(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.cos_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_77(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos:v", p, |i: usize| { p.e[i].clone().cos() });
}

fn run_78(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos:r", p, |i: usize| { (&p.e[i]).cos() });
}

fn run_79(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.cos_assign(); (o, r) } });
}

fn run_80(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cos_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_81(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cos_rational_prec_ref(&p.p[i], s) });
}

fn run_82(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cos_rational_prec(p.p[i].clone(), s) });
}

fn run_83(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_pi_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].cos_pi_prec_ref(s) });
}

fn run_84(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_pi_round_ref:r", p, |i: usize| { p.e[i].cos_pi_round_ref(RoundingMode::Nearest) });
}

fn run_85(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_pi_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().cos_pi_prec_round(s, RoundingMode::Nearest) });
}

fn run_86(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_pi_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.cos_pi_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_87(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_pi_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().cos_pi_prec(s) });
}

fn run_88(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_pi_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.cos_pi_prec_assign(s); (o, r) } });
}

fn run_89(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_pi_round:v", p, |i: usize| { p.e[i].clone().cos_pi_round(RoundingMode::Nearest) });
}

fn run_90(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_pi_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.cos_pi_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_91(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_pi:v", p, |i: usize| { p.e[i].clone().cos_pi() });
}

fn run_92(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_pi_ref:r", p, |i: usize| { p.e[i].cos_pi_ref() });
}

fn run_93(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_pi_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.cos_pi_assign(); (o, r) } });
}

fn run_94(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_pi_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cos_pi_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_95(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_pi_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cos_pi_rational_prec_ref(&p.p[i], s) });
}

fn run_96(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_pi_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cos_pi_rational_prec(p.p[i].clone(), s) });
}

fn run_97(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_with_period_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].cos_with_period_prec_ref(360, s) });
}

fn run_98(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_with_period_round_ref:r", p, |i: usize| { p.e[i].cos_with_period_round_ref(360, RoundingMode::Nearest) });
}

fn run_99(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_with_period_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().cos_with_period_prec_round(360, s, RoundingMode::Nearest) });
}

fn run_100(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_with_period_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.cos_with_period_prec_round_assign(360, s, RoundingMode::Nearest); (o, r) } });
}

fn run_101(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_with_period_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().cos_with_period_prec(360, s) });
}

fn run_102(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_with_period_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.cos_with_period_prec_assign(360, s); (o, r) } });
}

fn run_103(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_with_period_round:v", p, |i: usize| { p.e[i].clone().cos_with_period_round(360, RoundingMode::Nearest) });
}

fn run_104(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_with_period_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.cos_with_period_round_assign(360, RoundingMode::Nearest); (o, r) } });
}

fn run_105(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_with_period:v", p, |i: usize| { p.e[i].clone().cos_with_period(360) });
}

fn run_106(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_with_period_ref:r", p, |i: usize| { p.e[i].cos_with_period_ref(360) });
}

fn run_107(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cos_with_period_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.cos_with_period_assign(360); (o, r) } });
}

fn run_108(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_with_period_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cos_with_period_rational_prec_round(p.p[i].clone(), 360, s, RoundingMode::Nearest) });
}

fn run_109(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_with_period_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cos_with_period_rational_prec_ref(&p.p[i], 360, s) });
}

fn run_110(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_with_period_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cos_with_period_rational_prec(p.p[i].clone(), 360, s) });
}

fn run_111(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cosh_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].cosh_prec_ref(s) });
}

fn run_112(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cosh_round_ref:r", p, |i: usize| { p.e[i].cosh_round_ref(RoundingMode::Nearest) });
}

fn run_113(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cosh_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().cosh_prec_round(s, RoundingMode::Nearest) });
}

fn run_114(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cosh_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.cosh_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_115(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cosh_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().cosh_prec(s) });
}

fn run_116(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cosh_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.cosh_prec_assign(s); (o, r) } });
}

fn run_117(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cosh_round:v", p, |i: usize| { p.e[i].clone().cosh_round(RoundingMode::Nearest) });
}

fn run_118(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cosh_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.cosh_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_119(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cosh:v", p, |i: usize| { p.e[i].clone().cosh() });
}

fn run_120(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cosh:r", p, |i: usize| { (&p.e[i]).cosh() });
}

fn run_121(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cosh_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.cosh_assign(); (o, r) } });
}

fn run_122(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cosh_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cosh_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_123(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cosh_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cosh_rational_prec_ref(&p.p[i], s) });
}

fn run_124(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cosh_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cosh_rational_prec(p.p[i].clone(), s) });
}

fn run_125(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].cot_prec_ref(s) });
}

fn run_126(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cot_round_ref:r", p, |i: usize| { p.e[i].cot_round_ref(RoundingMode::Nearest) });
}

fn run_127(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().cot_prec_round(s, RoundingMode::Nearest) });
}

fn run_128(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.cot_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_129(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().cot_prec(s) });
}

fn run_130(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.cot_prec_assign(s); (o, r) } });
}

fn run_131(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cot_round:v", p, |i: usize| { p.e[i].clone().cot_round(RoundingMode::Nearest) });
}

fn run_132(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cot_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.cot_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_133(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cot:v", p, |i: usize| { p.e[i].clone().cot() });
}

fn run_134(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cot:r", p, |i: usize| { (&p.e[i]).cot() });
}

fn run_135(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cot_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.cot_assign(); (o, r) } });
}

fn run_136(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cot_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_137(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cot_rational_prec_ref(&p.p[i], s) });
}

fn run_138(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cot_rational_prec(p.p[i].clone(), s) });
}

fn run_139(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_pi_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].cot_pi_prec_ref(s) });
}

fn run_140(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cot_pi_round_ref:r", p, |i: usize| { p.e[i].cot_pi_round_ref(RoundingMode::Nearest) });
}

fn run_141(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_pi_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().cot_pi_prec_round(s, RoundingMode::Nearest) });
}

fn run_142(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_pi_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.cot_pi_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_143(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_pi_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().cot_pi_prec(s) });
}

fn run_144(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_pi_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.cot_pi_prec_assign(s); (o, r) } });
}

fn run_145(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cot_pi_round:v", p, |i: usize| { p.e[i].clone().cot_pi_round(RoundingMode::Nearest) });
}

fn run_146(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cot_pi_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.cot_pi_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_147(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cot_pi:v", p, |i: usize| { p.e[i].clone().cot_pi() });
}

fn run_148(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cot_pi_ref:r", p, |i: usize| { p.e[i].cot_pi_ref() });
}

fn run_149(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.cot_pi_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.cot_pi_assign(); (o, r) } });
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
